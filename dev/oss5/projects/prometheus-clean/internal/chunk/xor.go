package chunk

import (
	"errors"
	"math"
)

// ErrCorrupt is returned when a chunk buffer cannot be decoded.
var ErrCorrupt = errors.New("chunk: corrupt buffer")

// Encoder appends (timestamp, value) samples to a chunk. The first Append
// writes the timestamp as an unsigned varint, every later one writes the
// delta-of-delta as a zigzag varint. Values use the XOR scheme described in
// SPEC.md.
type Encoder struct {
	w bitWriter

	num int

	// value state
	prevBits uint64
	lz, tz   int
	havePrev bool // a previous value exists
	blockOK  bool // the (lz, tz) window can be reused

	// timestamp state
	prevT     int64
	prevDelta int64
	haveT     bool
	haveDelta bool // a previous timestamp delta exists
}

// NewEncoder returns an empty encoder.
func NewEncoder() *Encoder { return &Encoder{} }

// NumSamples returns the number of appended samples.
func (e *Encoder) NumSamples() int { return e.num }

// Append adds one sample. Timestamps must not move backwards.
func (e *Encoder) Append(t int64, v float64) error {
	if e.num > 0 && t < e.prevT {
		return errors.New("chunk: timestamp went backwards")
	}
	if !e.haveT {
		for _, c := range uvarint(uint64(t)) {
			e.w.writeBits(uint64(c), 8)
		}
		e.prevT, e.haveT = t, true
	} else {
		d := t - e.prevT
		if e.haveDelta {
			d -= e.prevDelta
		}
		writeZigzagVarint(&e.w, d)
		e.prevDelta = t - e.prevT
		e.haveDelta = true
		e.prevT = t
	}
	e.appendValue(v)
	e.num++
	return nil
}

// Bytes returns the encoded chunk. The layout is: the number of samples as an
// unsigned varint, then the payload. The number lets the decoder stop cleanly
// even though the payload ends in a partially filled byte.
//
// The encoder must not be used afterwards.
func (e *Encoder) Bytes() []byte {
	out := uvarint(uint64(e.num))
	out = append(out, e.w.finish()...)
	return out
}

func (e *Encoder) appendValue(v float64) {
	bits := math.Float64bits(v)
	if !e.havePrev {
		for i := 0; i < 8; i++ {
			e.w.writeBits(bits>>uint(8*i), 8)
		}
		e.prevBits, e.havePrev = bits, true
		e.blockOK = false
		return
	}
	x := e.prevBits ^ bits
	e.prevBits = bits
	if x == 0 {
		e.w.writeBits(0, 1) // control bit 0: identical value
		return
	}
	lz := leadingZeros(x)
	tz := trailingZeros(x)
	if e.blockOK && lz >= e.lz && tz >= e.tz {
		// Control bits "1 0" (the first bit goes into the lowest position of
		// the stream): reuse the previous window.
		e.w.writeBits(0b01, 2)
		e.w.writeBits(x>>uint(e.tz), 64-e.lz-e.tz) // significant bits only
		return
	}
	// Control bits "1 1": a new window follows.
	e.w.writeBits(0b11, 2)
	e.w.writeBits(uint64(lz), 6)
	e.w.writeBits(uint64(64-lz-tz), 7)
	e.w.writeBits(x>>uint(tz), 64-lz-tz)
	e.lz, e.tz, e.blockOK = lz, tz, true
}

// Decoder reads samples back from a chunk produced by Encoder.
type Decoder struct {
	b          []byte
	pos        int // bit position
	num        int
	count      int // number of samples promised by the header
	headerRead bool

	prevBits uint64
	lz, tz   int
	blockOK  bool

	prevT     int64
	prevDelta int64
	haveT     bool
	haveDelta bool
}

// NewDecoder returns a decoder over the chunk bytes.
func NewDecoder(b []byte) *Decoder { return &Decoder{b: b} }

// Next returns the next sample. The bool result is false once every sample of
// the chunk has been read; a malformed buffer returns ErrCorrupt.
func (d *Decoder) Next() (int64, float64, bool, error) {
	if !d.headerRead {
		count, pos, ok := readUvarintBits(d.b, d.pos)
		if !ok {
			return 0, 0, false, ErrCorrupt
		}
		d.pos, d.count, d.headerRead = pos, int(count), true
	}
	if d.num >= d.count {
		return 0, 0, false, nil
	}
	var t int64
	if !d.haveT {
		v, pos, ok := readUvarintBits(d.b, d.pos)
		if !ok {
			return 0, 0, false, ErrCorrupt
		}
		d.pos = pos
		t = int64(v)
		d.prevT, d.haveT = t, true
	} else {
		v, pos, ok := readUvarintBits(d.b, d.pos)
		if !ok {
			return 0, 0, false, ErrCorrupt
		}
		d.pos = pos
		dod := zigzag(v)
		curT := dod + d.prevT
		if d.haveDelta {
			curT += d.prevDelta
		}
		d.prevDelta = curT - d.prevT
		d.haveDelta = true
		d.prevT = curT
		t = curT
	}

	v, err := d.nextValue()
	if err != nil {
		return 0, 0, false, err
	}
	d.num++
	return t, v, true, nil
}

func (d *Decoder) nextValue() (float64, error) {
	if d.num == 0 {
		bits, pos, ok := readBits(d.b, d.pos, 64)
		if !ok {
			return 0, ErrCorrupt
		}
		d.pos = pos
		d.prevBits = bits
		return math.Float64frombits(bits), nil
	}
	ctrl, pos, ok := readBits(d.b, d.pos, 1)
	if !ok {
		return 0, ErrCorrupt
	}
	d.pos = pos
	if ctrl == 0 {
		return math.Float64frombits(d.prevBits), nil
	}
	b2, pos, ok := readBits(d.b, d.pos, 1)
	if !ok {
		return 0, ErrCorrupt
	}
	d.pos = pos
	if b2 == 0 {
		if !d.blockOK {
			return 0, ErrCorrupt // reuse bit without a window
		}
		x, pos, ok := readBits(d.b, d.pos, 64-d.lz-d.tz)
		if !ok {
			return 0, ErrCorrupt
		}
		d.pos = pos
		x <<= uint(d.tz)
		d.prevBits ^= x
		return math.Float64frombits(d.prevBits), nil
	}
	lz, pos, ok := readBits(d.b, d.pos, 6)
	if !ok {
		return 0, ErrCorrupt
	}
	length, pos, ok := readBits(d.b, pos, 7)
	if !ok {
		return 0, ErrCorrupt
	}
	if lz+length > 64 || length == 0 {
		return 0, ErrCorrupt
	}
	x, pos, ok := readBits(d.b, pos, int(length))
	if !ok {
		return 0, ErrCorrupt
	}
	d.pos = pos
	d.lz, d.tz, d.blockOK = int(lz), int(64-lz-length), true
	x <<= uint(d.tz)
	d.prevBits ^= x
	return math.Float64frombits(d.prevBits), nil
}

// Decode decodes every sample of a chunk. It is a convenience wrapper around
// NewDecoder and returns the samples in write order.
func Decode(b []byte) (ts []int64, vs []float64, err error) {
	d := NewDecoder(b)
	for {
		t, v, ok, err := d.Next()
		if err != nil {
			return nil, nil, err
		}
		if !ok {
			return ts, vs, nil
		}
		ts = append(ts, t)
		vs = append(vs, v)
	}
}

// Encode encodes a full series at once. It is a convenience wrapper around
// Encoder.
func Encode(ts []int64, vs []float64) ([]byte, error) {
	if len(ts) != len(vs) {
		return nil, errors.New("chunk: length mismatch")
	}
	e := NewEncoder()
	for i := range ts {
		if err := e.Append(ts[i], vs[i]); err != nil {
			return nil, err
		}
	}
	return e.Bytes(), nil
}

// EncodeSize returns the encoded size in bytes.
func EncodeSize(ts []int64, vs []float64) (int, error) {
	b, err := Encode(ts, vs)
	if err != nil {
		return 0, err
	}
	return len(b), nil
}

// --- small helpers -------------------------------------------------------

func leadingZeros(x uint64) int {
	if x == 0 {
		return 64
	}
	n := 0
	for x&(1<<63) == 0 {
		n++
		x <<= 1
	}
	return n
}

func trailingZeros(x uint64) int {
	if x == 0 {
		return 64
	}
	n := 0
	for x&1 == 0 {
		n++
		x >>= 1
	}
	return n
}

func dod(t, prevT, prevDelta int64) int64 { return t - 2*prevT + prevDelta }

func writeTimestamps(w *bitWriter, t, prevT, prevDelta int64, haveDelta bool) {
	var d int64
	if haveDelta {
		d = t - prevT - prevDelta
	} else {
		d = t - prevT
	}
	writeZigzagVarint(w, d)
}

func writeZigzagVarint(w *bitWriter, v int64) {
	u := zigzagInv(v)
	for _, c := range uvarint(u) {
		w.writeBits(uint64(c), 8)
	}
}

// readUvarintBits reads a base-128 varint that is packed LSB first inside the
// bytes and returns the position after it.
func readUvarintBits(b []byte, pos int) (uint64, int, bool) {
	var u uint64
	var shift uint
	for i := 0; i < 10; i++ {
		x, next, ok := readBits(b, pos, 8)
		if !ok {
			return 0, pos, false
		}
		u |= (x & 0x7f) << shift
		shift += 7
		if x&0x80 == 0 {
			return u, next, true
		}
		pos = next
	}
	return 0, pos, false
}

// uvarint encodes v as base-128 varint, most significant group last.
func uvarint(v uint64) []byte {
	var out [10]byte
	n := 0
	for v >= 0x80 {
		out[n] = byte(v) | 0x80
		v >>= 7
		n++
	}
	out[n] = byte(v)
	return out[:n+1]
}

// zigzag maps a signed integer onto an unsigned one so that small magnitudes
// stay small.
func zigzag(u uint64) int64 {
	if u&1 == 1 {
		return ^int64(u >> 1)
	}
	return int64(u >> 1)
}

func zigzagInv(v int64) uint64 {
	if v < 0 {
		return uint64(^(v << 1)) | 1
	}
	return uint64(v << 1)
}
