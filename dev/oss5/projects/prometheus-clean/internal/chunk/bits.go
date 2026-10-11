// Package chunk implements a compact column codec for float64 sample series.
//
// Two independent streams are packed into one byte buffer, LSB first inside
// each byte:
//
//   - the values are written with a Gorilla style XOR scheme (see xor.go);
//   - the timestamps are written as delta-of-delta + unsigned varint
//     (see timestamps in Encoder.Append / Decoder.Next).
//
// The format is our own; it is only *inspired by* the published description of
// the Gorilla/TSDB chunk format (Prometheus docs, storage format). No upstream
// code is reused.
package chunk

// bitWriter packs values into a byte slice, least significant bit first inside
// every byte.
type bitWriter struct {
	buf []byte
	cur uint64
	nb  int
}

// maskBits returns a mask with the n lowest bits set.
func maskBits(n int) uint64 {
	if n >= 64 {
		return ^uint64(0)
	}
	return (1 << uint(n)) - 1
}

// writeBits writes the n least significant bits of v, lowest bit first.
func (w *bitWriter) writeBits(v uint64, n int) {
	if n == 0 {
		return
	}
	if n > 64 {
		panic("chunk: writeBits with n > 64")
	}
	if w.nb+n > 64 {
		// Not everything fits into the accumulator. The stream is LSB first,
		// so the low bits have to go out first and the rest afterwards.
		if n < 64 {
			v &= maskBits(n)
		}
		low := 64 - w.nb
		w.writeBits(v&maskBits(low), low)
		w.writeBits(v>>uint(low), n-low)
		return
	}
	w.cur |= (v & maskBits(n)) << uint(w.nb)
	w.nb += n
	for w.nb >= 8 {
		w.buf = append(w.buf, byte(w.cur&0xff))
		w.cur >>= 8
		w.nb -= 8
	}
}

// bit returns the bit at position i (0 based, LSB first inside each byte).
func (w *bitWriter) bit(i int) byte {
	if i < 0 || i >= w.nbits() {
		panic("chunk: bit index out of range")
	}
	byteIdx, bitIdx := i/8, uint(i%8)
	return (w.buf[byteIdx] >> bitIdx) & 1
}

// nbits reports how many bits have been written so far.
func (w *bitWriter) nbits() int { return len(w.buf)*8 + w.nb }

// finish appends the partially filled trailing byte, if any.
func (w *bitWriter) finish() []byte {
	if w.nb == 0 {
		return w.buf
	}
	return append(w.buf, byte(w.cur&0xff))
}

// readBit reads one bit at the given absolute bit position.
func readBit(b []byte, i int) (byte, bool) {
	byteIdx, bitIdx := i/8, uint(i%8)
	if byteIdx >= len(b) {
		return 0, false
	}
	return (b[byteIdx] >> bitIdx) & 1, true
}

// readBits reads n bits, lowest bit first, starting at bit position i. It
// returns the new position and false when the buffer is exhausted.
func readBits(b []byte, i, n int) (uint64, int, bool) {
	if n == 0 {
		return 0, i, true
	}
	if n > 64 {
		panic("chunk: readBits with n > 64")
	}
	var v uint64
	for k := 0; k < n; k++ {
		bit, ok := readBit(b, i)
		if !ok {
			return 0, i, false
		}
		v |= uint64(bit) << uint(k)
		i++
	}
	return v, i, true
}
