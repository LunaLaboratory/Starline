// Package tsdb implements the head of a time-series database: samples arrive in
// time order per series, are XOR encoded into chunks, and are indexed so that
// a query can find the series behind a matcher.
//
// There is no disk layout beyond the write-ahead-log records: the head keeps
// everything in memory, and the WAL exists so that a restart can replay what
// was appended (see Replay).
package tsdb

import (
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"math"
	"sync"

	"lunalabs.projects/software/oss5/prometheusclean/internal/chunk"
	"lunalabs.projects/software/oss5/prometheusclean/internal/index"
	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
	"lunalabs.projects/software/oss5/prometheusclean/internal/wal"
)

// MaxSamplesPerChunk bounds how many samples one chunk holds before the series
// rolls over into a new chunk.
const MaxSamplesPerChunk = 120

// Errors.
var (
	// ErrOutOfOrder is returned when a sample arrives for a timestamp before
	// the newest sample of the same series.
	ErrOutOfOrder = errors.New("tsdb: sample out of order")
)

// Sample is one input sample for AppendSamples.
type Sample struct {
	Metric    labels.Labels
	Value     float64
	Timestamp int64 // milliseconds, 0 means "use the batch timestamp"
}

// Series is one labelled series in the head.
type Series interface {
	// Labels returns the label set.
	Labels() labels.Labels
	// Iterator walks the samples in append order.
	Iterator() Iterator
	// Last returns the newest sample.
	Last() (int64, float64)
	// Len returns the number of samples.
	Len() int
}

// Iterator walks samples of a series.
type Iterator interface {
	// Next returns the next sample. The bool is false at the end.
	Next() (int64, float64, bool)
}

// Head is the in-memory database.
type Head struct {
	mu     sync.Mutex
	idx    *index.Index
	series map[uint64]*series
	minT   int64
	maxT   int64
	wal    *wal.Writer
	closed bool
}

// New returns an empty head.
func New() *Head {
	return &Head{
		idx:    index.New(),
		series: map[uint64]*series{},
	}
}

// SetWAL attaches a WAL: every append is written to it before it is applied.
func (h *Head) SetWAL(w *wal.Writer) *Head {
	h.wal = w
	return h
}

// Len returns the number of series in the head.
func (h *Head) Len() int {
	h.mu.Lock()
	defer h.mu.Unlock()
	return h.idx.Len()
}

// MinTime returns the oldest sample timestamp in the head.
func (h *Head) MinTime() int64 {
	h.mu.Lock()
	defer h.mu.Unlock()
	return h.minT
}

// MaxTime returns the newest sample timestamp in the head.
func (h *Head) MaxTime() int64 {
	h.mu.Lock()
	defer h.mu.Unlock()
	return h.maxT
}

// Append adds one sample to the series of the given label set.
func (h *Head) Append(ls labels.Labels, t int64, v float64) error {
	h.mu.Lock()
	defer h.mu.Unlock()
	id := h.idx.Add(ls)
	s, ok := h.series[id]
	if !ok {
		s = &series{ls: ls, enc: chunk.NewEncoder(), lastT: -1 << 62}
		h.series[id] = s
		if err := h.log(wal.RecordSeries, encodeSeries(id, ls)); err != nil {
			return err
		}
	}
	if s.total > 0 && t < s.lastT {
		return ErrOutOfOrder
	}
	if err := s.enc.Append(t, v); err != nil {
		return fmt.Errorf("tsdb: encode: %w", err)
	}
	if err := h.log(wal.RecordSample, encodeSample(id, t, v)); err != nil {
		return err
	}
	s.num++
	s.total++
	s.lastT, s.lastV = t, v
	if s.num >= MaxSamplesPerChunk {
		s.chunks = append(s.chunks, s.enc.Bytes())
		s.enc = chunk.NewEncoder()
		s.num = 0
	}
	if h.minT == 0 || t < h.minT {
		h.minT = t
	}
	if t > h.maxT {
		h.maxT = t
	}
	return nil
}

// AppendSamples appends a whole scrape body, using ts as the timestamp when a
// sample does not carry one of its own.
func (h *Head) AppendSamples(samples []Sample, ts int64) error {
	for _, s := range samples {
		t := s.Timestamp
		if t == 0 {
			t = ts
		}
		if err := h.Append(s.Metric, t, s.Value); err != nil {
			return fmt.Errorf("%s: %w", s.Metric, err)
		}
	}
	return nil
}

// Select returns every series matching the matchers.
func (h *Head) Select(matchers ...*labels.Matcher) []Series {
	h.mu.Lock()
	defer h.mu.Unlock()
	ids := h.idx.Select(matchers...)
	out := make([]Series, 0, len(ids))
	for _, id := range ids {
		out = append(out, h.series[id])
	}
	return out
}

// Get returns a series by id.
func (h *Head) Get(id uint64) (Series, bool) {
	h.mu.Lock()
	defer h.mu.Unlock()
	s, ok := h.series[id]
	if !ok {
		return nil, false
	}
	return s, true
}

// Delete drops a series from the head.
func (h *Head) Delete(id uint64) {
	h.mu.Lock()
	defer h.mu.Unlock()
	if _, ok := h.series[id]; !ok {
		return
	}
	if err := h.log(wal.RecordDelete, encodeSample(id, 0, 0)); err != nil {
		return
	}
	delete(h.series, id)
	h.idx.Delete(id)
}

// Close flushes the last partial chunks of every series and closes the WAL if
// one is attached.
func (h *Head) Close() error {
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.closed {
		return nil
	}
	h.closed = true
	for _, s := range h.series {
		if s.enc != nil && s.num > 0 {
			s.chunks = append(s.chunks, s.enc.Bytes())
			s.enc = chunk.NewEncoder()
			s.num = 0
		}
	}
	if h.wal != nil {
		return h.wal.Close()
	}
	return nil
}

// --- series implementation ------------------------------------------------

type series struct {
	ls     labels.Labels
	chunks [][]byte // encoded chunks in append order
	enc    *chunk.Encoder
	num    int // samples in the current chunk
	total  int
	lastT  int64
	lastV  float64
}

func (s *series) Labels() labels.Labels { return s.ls }

func (s *series) Len() int { return s.total }

func (s *series) Last() (int64, float64) { return s.lastT, s.lastV }

func (s *series) Iterator() Iterator { return &seriesIterator{s: s, part: -1} }

type seriesIterator struct {
	s    *series
	part int
	cur  *chunk.Decoder
}

func (it *seriesIterator) Next() (int64, float64, bool) {
	for {
		if it.cur != nil {
			t, v, ok, err := it.cur.Next()
			if err != nil {
				return 0, 0, false
			}
			if ok {
				return t, v, true
			}
			it.cur = nil
		}
		it.part++
		if it.part < len(it.s.chunks) {
			it.cur = chunk.NewDecoder(it.s.chunks[it.part])
			continue
		}
		if it.part == len(it.s.chunks) && it.s.enc != nil && it.s.num > 0 {
			it.cur = chunk.NewDecoder(it.s.enc.Bytes())
			continue
		}
		return 0, 0, false
	}
}

// --- WAL encoding ---------------------------------------------------------

// encodeSeries writes id + the label set as a WAL payload.
func encodeSeries(id uint64, ls labels.Labels) []byte {
	b := make([]byte, 8)
	binary.BigEndian.PutUint64(b, id)
	b = append(b, byte(len(ls)))
	for _, l := range ls {
		b = appendUvarint(b, uint64(len(l.Name)))
		b = append(b, l.Name...)
		b = appendUvarint(b, uint64(len(l.Value)))
		b = append(b, l.Value...)
	}
	return b
}

// encodeSample writes id + timestamp + value as a WAL payload.
func encodeSample(id uint64, t int64, v float64) []byte {
	b := make([]byte, 24)
	binary.BigEndian.PutUint64(b[0:8], id)
	binary.BigEndian.PutUint64(b[8:16], uint64(t))
	binary.BigEndian.PutUint64(b[16:24], math.Float64bits(v))
	return b
}

func (h *Head) log(rt wal.RecordType, payload []byte) error {
	if h.wal == nil {
		return nil
	}
	return h.wal.Log(rt, payload)
}

// Replay reads a WAL and re-applies every record it can. A truncated tail is
// expected: everything before it is applied, and the damaged part is dropped.
func (h *Head) Replay(r io.Reader) error {
	h.mu.Lock()
	defer h.mu.Unlock()
	rd := wal.NewReader(r)
	lsByID := map[uint64]labels.Labels{}
	count := 0
	for {
		rt, payload, err := rd.Next()
		if err != nil {
			if err == io.EOF {
				h.closed = false
				return nil
			}
			return err
		}
		count++
		switch rt {
		case wal.RecordSeries:
			id, ls, err := decodeSeries(payload)
			if err != nil {
				return fmt.Errorf("tsdb: replay %w", err)
			}
			lsByID[id] = ls
			// The WAL was written with the ids that Add handed out, so Add
			// returns the very same id again.
			h.idx.Add(ls)
			if _, ok := h.series[id]; !ok {
				h.series[id] = &series{ls: ls, enc: chunk.NewEncoder(), lastT: -1 << 62}
			}
		case wal.RecordSample:
			id, t, v, err := decodeSample(payload)
			if err != nil {
				return fmt.Errorf("tsdb: replay %w", err)
			}
			ls, ok := lsByID[id]
			if !ok {
				continue // sample for a series we never saw
			}
			s, ok := h.series[id]
			if !ok {
				s = &series{ls: ls, enc: chunk.NewEncoder(), lastT: -1 << 62}
				h.series[id] = s
			}
			if s.total > 0 && t < s.lastT {
				continue // tolerate: replay must not fail
			}
			if err := s.enc.Append(t, v); err != nil {
				return fmt.Errorf("tsdb: replay %w", err)
			}
			s.num++
			s.total++
			s.lastT, s.lastV = t, v
			if s.num >= MaxSamplesPerChunk {
				s.chunks = append(s.chunks, s.enc.Bytes())
				s.enc = chunk.NewEncoder()
				s.num = 0
			}
			if h.minT == 0 || t < h.minT {
				h.minT = t
			}
			if t > h.maxT {
				h.maxT = t
			}
		case wal.RecordDelete:
			id, _, _, err := decodeSample(payload)
			if err != nil {
				return fmt.Errorf("tsdb: replay %w", err)
			}
			if s, ok := h.series[id]; ok {
				_ = s
				delete(h.series, id)
				h.idx.Delete(id)
			}
		case wal.RecordCheckpoint:
			// accepted and ignored
		default:
			return fmt.Errorf("tsdb: unknown record type %d", rt)
		}
	}
}

func appendUvarint(b []byte, v uint64) []byte {
	for v >= 0x80 {
		b = append(b, byte(v)|0x80)
		v >>= 7
	}
	return append(b, byte(v))
}

func readUvarint(b []byte, pos int) (uint64, int, error) {
	var v uint64
	var shift uint
	for i := 0; i < len(b); i++ {
		c := b[pos]
		pos++
		v |= uint64(c&0x7f) << shift
		shift += 7
		if c&0x80 == 0 {
			return v, pos, nil
		}
	}
	return 0, 0, errors.New("tsdb: short varint")
}

func decodeSeries(b []byte) (uint64, labels.Labels, error) {
	if len(b) < 9 {
		return 0, nil, errors.New("short series record")
	}
	id := binary.BigEndian.Uint64(b[0:8])
	n := int(b[8])
	pos := 9
	var ls labels.Labels
	for i := 0; i < n; i++ {
		ln, p, err := readUvarint(b, pos)
		if err != nil {
			return 0, nil, err
		}
		pos = p
		if pos+int(ln) > len(b) {
			return 0, nil, errors.New("bad series record")
		}
		name := string(b[pos : pos+int(ln)])
		pos += int(ln)
		lv, p, err := readUvarint(b, pos)
		if err != nil {
			return 0, nil, err
		}
		pos = p
		if pos+int(lv) > len(b) {
			return 0, nil, errors.New("bad series record")
		}
		value := string(b[pos : pos+int(lv)])
		pos += int(lv)
		ls = append(ls, labels.Label{Name: name, Value: value})
	}
	out, err := labels.New(ls...)
	if err != nil {
		return 0, nil, err
	}
	return id, out, nil
}

func decodeSample(b []byte) (uint64, int64, float64, error) {
	if len(b) < 24 {
		return 0, 0, 0, errors.New("short sample record")
	}
	id := binary.BigEndian.Uint64(b[0:8])
	t := int64(binary.BigEndian.Uint64(b[8:16]))
	v := math.Float64frombits(binary.BigEndian.Uint64(b[16:24]))
	return id, t, v, nil
}
