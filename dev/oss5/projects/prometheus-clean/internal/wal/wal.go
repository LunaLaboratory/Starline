// Package wal implements a deliberately small write-ahead log.
//
// The file is a sequence of fixed size pages. Every page starts with an eight
// byte header: a four byte magic and the page sequence number. The rest of a
// page holds records; a record never straddles a page boundary, so the
// leftover bytes of a page are padding.
//
// A record is
//
//	type    1 byte
//	length  unsigned varint (base 128, least significant group first)
//	payload length bytes
//	crc32   4 bytes, IEEE, over type, length and payload
//
// Recovery: a partially written page or a halfway written record at the end of
// the file is discarded, not reported as an error. That is the "cut the tail
// off" behaviour a WAL needs after a crash.
package wal

import (
	"encoding/binary"
	"errors"
	"hash/crc32"
	"io"
)

// PageSize is the page size in bytes. It must be a multiple of 8.
const PageSize = 32 * 1024

// pageHeaderSize is magic (4) + sequence (4).
const pageHeaderSize = 8

// maxRecordHeaderSize is the type byte plus the largest varint we accept for
// a length, i.e. 1 + 5 bytes.
const maxRecordHeaderSize = 6

// MaxPayloadSize is the largest payload a single record can carry.
const MaxPayloadSize = PageSize - pageHeaderSize - maxRecordHeaderSize - 4

// magic is the page magic: "PCW1".
var magic = [4]byte{'P', 'C', 'W', '1'}

// RecordType is the first byte of a record.
type RecordType byte

// The record types used by this module. A zero type byte means padding.
const (
	// RecordSample carries one sample of one series.
	RecordSample RecordType = 1
	// RecordSeries carries the label set of a series.
	RecordSeries RecordType = 2
	// RecordCheckpoint marks a completed segment.
	RecordCheckpoint RecordType = 3
	// RecordDelete carries a deletion request.
	RecordDelete RecordType = 4
)

// String renders the record type.
func (rt RecordType) String() string {
	switch rt {
	case RecordSample:
		return "sample"
	case RecordSeries:
		return "series"
	case RecordCheckpoint:
		return "checkpoint"
	case RecordDelete:
		return "delete"
	default:
		return "unknown"
	}
}

func (rt RecordType) valid() bool {
	switch rt {
	case RecordSample, RecordSeries, RecordCheckpoint, RecordDelete:
		return true
	default:
		return false
	}
}

// Errors.
var (
	// ErrBadRecordType is returned for a record type that is not defined.
	ErrBadRecordType = errors.New("wal: bad record type")
	// ErrPayloadTooLarge is returned when a payload does not fit into a page.
	ErrPayloadTooLarge = errors.New("wal: payload too large for a page")
	// ErrBadPage is returned when a page header is not what it should be.
	ErrBadPage = errors.New("wal: bad page header")
	// ErrBadPageSequence is returned when the page sequence jumps.
	ErrBadPageSequence = errors.New("wal: bad page sequence")
	// ErrBadRecord is returned when a record inside a page is malformed.
	ErrBadRecord = errors.New("wal: bad record")
	// ErrCRCMismatch is returned when a record checksum does not match.
	ErrCRCMismatch = errors.New("wal: crc mismatch")
)

// Writer appends records to a WAL.
type Writer struct {
	w       io.Writer
	page    []byte
	off     int // bytes used in page (including the header)
	pageSeq uint32
	closed  bool
	err     error
}

// NewWriter starts a new WAL on w.
func NewWriter(w io.Writer) *Writer {
	return &Writer{w: w, page: make([]byte, PageSize), off: pageHeaderSize}
}

// Log appends one record. A record that does not fit in the remaining space of
// the current page is written at the start of the next page.
func (w *Writer) Log(rt RecordType, payload []byte) error {
	if w.err != nil {
		return w.err
	}
	if w.closed {
		return errors.New("wal: write on closed writer")
	}
	if !rt.valid() {
		return ErrBadRecordType
	}
	if len(payload) > MaxPayloadSize {
		return ErrPayloadTooLarge
	}
	need := maxRecordHeaderSize + len(payload) + 4
	if w.off+need > PageSize {
		if err := w.flushPage(); err != nil {
			return err
		}
	}
	if err := putRecord(w.page[w.off:], rt, payload); err != nil {
		return err
	}
	// Recompute the real size, maxRecordHeaderSize was only an upper bound.
	size := recordSize(len(payload))
	w.off += size
	if w.err != nil {
		return w.err
	}
	return nil
}

// flushPage pads the rest of the current page, stamps the header and writes it.
func (w *Writer) flushPage() error {
	for i := w.off; i < PageSize; i++ {
		w.page[i] = 0
	}
	copy(w.page[0:4], magic[:])
	binary.BigEndian.PutUint32(w.page[4:8], w.pageSeq)
	w.pageSeq++
	if _, err := w.w.Write(w.page); err != nil {
		w.err = err
		return err
	}
	w.off = pageHeaderSize
	return nil
}

// Close flushes the partially filled last page.
func (w *Writer) Close() error {
	if w.err != nil {
		return w.err
	}
	if w.closed {
		return nil
	}
	if w.off > pageHeaderSize {
		if err := w.flushPage(); err != nil {
			return err
		}
	}
	w.closed = true
	return nil
}

// Reader reads records back from a WAL.
type Reader struct {
	r       io.Reader
	page    []byte
	off     int
	pageSeq uint32
	tail    bool // the current page was only partially written
	done    bool
	started bool
}

// NewReader returns a reader over the WAL stored in r.
func NewReader(r io.Reader) *Reader { return &Reader{r: r} }

// Next returns the next record. It returns io.EOF at the end of the log and a
// descriptive error when the log is damaged in the middle. Damage at the end
// (a half written page or record) ends the log cleanly.
func (r *Reader) Next() (RecordType, []byte, error) {
	if r.done {
		return 0, nil, io.EOF
	}
	for {
		if !r.started || r.off >= len(r.page) {
			if err := r.readPage(); err != nil {
				r.done = true
				if err == io.EOF || err == io.ErrUnexpectedEOF {
					return 0, nil, io.EOF
				}
				return 0, nil, err
			}
			continue
		}
		rt, payload, n, err := getRecord(r.page[r.off:], r.tail)
		if err != nil {
			if err == errPageEnd {
				r.off = len(r.page)
				continue
			}
			// Damage at the end of a partially written page is a truncation,
			// damage inside a full page is corruption.
			if r.tail && isTruncation(err) {
				r.done = true
				return 0, nil, io.EOF
			}
			r.done = true
			return 0, nil, err
		}
		r.off += n
		return rt, payload, nil
	}
}

// readPage loads the next page into the buffer.
func (r *Reader) readPage() error {
	buf := make([]byte, PageSize)
	n, err := io.ReadFull(r.r, buf)
	if n == 0 && err != nil {
		return io.EOF
	}
	buf = buf[:n]
	r.tail = n < PageSize // short page: it is the last (partially written) one
	if len(buf) < pageHeaderSize {
		return io.ErrUnexpectedEOF // nothing usable
	}
	if [4]byte(buf[0:4]) != magic {
		if r.tail {
			return io.ErrUnexpectedEOF
		}
		return ErrBadPage
	}
	seq := binary.BigEndian.Uint32(buf[4:8])
	if seq != r.pageSeq {
		if r.tail {
			return io.ErrUnexpectedEOF
		}
		return ErrBadPageSequence
	}
	r.pageSeq = seq + 1
	r.page = buf
	r.off = pageHeaderSize
	r.started = true
	return nil
}

// errPageEnd marks padding at the end of a page.
var errPageEnd = errors.New("wal: end of page")

func isTruncation(err error) bool {
	return errors.Is(err, io.ErrUnexpectedEOF) || errors.Is(err, io.EOF) ||
		errors.Is(err, ErrBadRecord) || errors.Is(err, ErrCRCMismatch)
}

// putRecord writes a single record into b. b must be large enough.
func putRecord(b []byte, rt RecordType, payload []byte) error {
	if !rt.valid() {
		return ErrBadRecordType
	}
	b[0] = byte(rt)
	n := putUvarint(b[1:], uint64(len(payload)))
	copy(b[1+n:], payload)
	sum := crc32.ChecksumIEEE(b[:1+n+len(payload)])
	binary.BigEndian.PutUint32(b[1+n+len(payload):], sum)
	return nil
}

// recordSize is the exact size of a record for a payload of length n.
func recordSize(n int) int {
	return 1 + uvarintLen(uint64(n)) + n + 4
}

func getRecord(b []byte, tail bool) (RecordType, []byte, int, error) {
	if len(b) == 0 {
		if tail {
			return 0, nil, 0, io.ErrUnexpectedEOF
		}
		return 0, nil, 0, errPageEnd
	}
	rt := RecordType(b[0])
	if rt == 0 {
		// Padding: the rest of the page is zero bytes.
		if tail {
			return 0, nil, 0, io.ErrUnexpectedEOF
		}
		return 0, nil, 0, errPageEnd
	}
	if !rt.valid() {
		return 0, nil, 0, ErrBadRecord
	}
	length, n, err := uvarint(b[1:])
	if err != nil {
		return 0, nil, 0, err
	}
	if length > uint64(MaxPayloadSize) {
		return 0, nil, 0, ErrBadRecord
	}
	total := recordSize(int(length))
	if total > len(b) {
		if tail {
			return 0, nil, 0, io.ErrUnexpectedEOF
		}
		return 0, nil, 0, errPageEnd
	}
	end := 1 + n + int(length)
	want := binary.BigEndian.Uint32(b[end : end+4])
	got := crc32.ChecksumIEEE(b[:end])
	if want != got {
		return 0, nil, 0, ErrCRCMismatch
	}
	out := make([]byte, int(length))
	copy(out, b[1+n:end])
	return rt, out, total, nil
}

// putUvarint writes v in base 128, least significant group first.
func putUvarint(b []byte, v uint64) int {
	n := 0
	for v >= 0x80 {
		b[n] = byte(v) | 0x80
		v >>= 7
		n++
	}
	b[n] = byte(v)
	return n + 1
}

func uvarintLen(v uint64) int {
	n := 1
	for v >= 0x80 {
		v >>= 7
		n++
	}
	return n
}

func uvarint(b []byte) (uint64, int, error) {
	var v uint64
	var shift uint
	for i := 0; i < len(b) && i < 10; i++ {
		c := b[i]
		v |= uint64(c&0x7f) << shift
		shift += 7
		if c&0x80 == 0 {
			return v, i + 1, nil
		}
	}
	return 0, 0, io.ErrUnexpectedEOF
}
