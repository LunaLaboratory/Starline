package tsdb

import (
	"bytes"
	"math"
	"testing"

	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
	"lunalabs.projects/software/oss5/prometheusclean/internal/wal"
)

func mustLabels(t *testing.T, pairs ...string) labels.Labels {
	t.Helper()
	var ls []labels.Label
	for i := 0; i+1 < len(pairs); i += 2 {
		ls = append(ls, labels.Label{Name: pairs[i], Value: pairs[i+1]})
	}
	out, err := labels.New(ls...)
	if err != nil {
		t.Fatalf("labels.New: %v", err)
	}
	return out
}

const (
	step = 15000 // a 15 second scrape interval
	base = 1_700_000_000_000
)

// seriesOf is a counter that grows by 3 every step.
func seriesOf(i int) (int64, float64) { return base + int64(i)*step, float64(i) * 3 }

func TestAppendAndSelect(t *testing.T) {
	h := New()
	ls := mustLabels(t, "__name__", "http_requests_total", "job", "api", "code", "200")
	for i := 0; i < 100; i++ {
		ts, v := seriesOf(i)
		if err := h.Append(ls, ts, v); err != nil {
			t.Fatal(err)
		}
	}
	// A second series, different code.
	ls500 := mustLabels(t, "__name__", "http_requests_total", "job", "api", "code", "500")
	for i := 0; i < 10; i++ {
		ts, v := seriesOf(i)
		if err := h.Append(ls500, ts, v*100); err != nil {
			t.Fatal(err)
		}
	}
	if h.Len() != 2 {
		t.Fatalf("head holds %d series, want 2", h.Len())
	}
	if h.MinTime() != base || h.MaxTime() != base+99*step {
		t.Fatalf("time range [%d,%d]", h.MinTime(), h.MaxTime())
	}
	m, _ := labels.NewMatcher(labels.MatchEqual, "code", "200")
	got := h.Select(m)
	if len(got) != 1 {
		t.Fatalf("selected %d series, want 1", len(got))
	}
	if got[0].Len() != 100 {
		t.Fatalf("series has %d samples, want 100", got[0].Len())
	}
	// Walk the iterator: the values must come back in order and exactly.
	it := got[0].Iterator()
	i := 0
	for {
		t2, v, ok := it.Next()
		if !ok {
			break
		}
		wt, wv := seriesOf(i)
		if t2 != wt || v != wv {
			t.Fatalf("sample %d = (%d,%v), want (%d,%v)", i, t2, v, wt, wv)
		}
		i++
	}
	if i != 100 {
		t.Fatalf("iterator returned %d samples, want 100", i)
	}
	lt, lv := got[0].Last()
	if lt != base+99*step || lv != 99*3 {
		t.Fatalf("Last = (%d,%v)", lt, lv)
	}
}

func TestAppendOutOfOrder(t *testing.T) {
	h := New()
	ls := mustLabels(t, "__name__", "up", "job", "api")
	if err := h.Append(ls, base, 1); err != nil {
		t.Fatal(err)
	}
	if err := h.Append(ls, base-step, 0); err == nil {
		t.Fatal("expected an out-of-order error")
	}
	if err := h.Append(ls, base, 1); err != nil {
		t.Fatalf("same timestamp must be allowed: %v", err)
	}
}

func TestChunkRollOver(t *testing.T) {
	h := New()
	ls := mustLabels(t, "__name__", "counter", "job", "api")
	n := MaxSamplesPerChunk*3 + 7
	for i := 0; i < n; i++ {
		ts, v := seriesOf(i)
		if err := h.Append(ls, ts, v); err != nil {
			t.Fatal(err)
		}
	}
	if h.Len() != 1 {
		t.Fatalf("head holds %d series, want 1", h.Len())
	}
	series := h.Select()[0]
	if series.Len() != n {
		t.Fatalf("series has %d samples, want %d", series.Len(), n)
	}
	it := series.Iterator()
	i := 0
	for {
		ts, v, ok := it.Next()
		if !ok {
			break
		}
		wt, wv := seriesOf(i)
		if ts != wt || v != wv {
			t.Fatalf("sample %d = (%d,%v), want (%d,%v)", i, ts, v, wt, wv)
		}
		i++
	}
	if i != n {
		t.Fatalf("iterator returned %d samples, want %d", i, n)
	}
	if err := h.Close(); err != nil {
		t.Fatal(err)
	}
}

func TestAppendSamplesAndDelete(t *testing.T) {
	h := New()
	samples := []Sample{
		{Metric: mustLabels(t, "__name__", "up", "job", "a"), Value: 1},
		{Metric: mustLabels(t, "__name__", "up", "job", "b"), Value: 0},
		{Metric: mustLabels(t, "__name__", "up", "job", "a"), Value: 1, Timestamp: base + step},
	}
	if err := h.AppendSamples(samples, base); err != nil {
		t.Fatal(err)
	}
	if h.Len() != 2 {
		t.Fatalf("head holds %d series, want 2", h.Len())
	}
	got := h.Select()
	for _, s := range got {
		lt, lv := s.Last()
		switch job, _ := s.Labels().Get("job"); job {
		case "a":
			if lt != base+step || lv != 1 {
				t.Errorf("%s Last = (%d,%v), want (%d,1)", s.Labels(), lt, lv, base+step)
			}
		case "b":
			if lt != base || lv != 0 {
				t.Errorf("%s Last = (%d,%v), want (%d,0)", s.Labels(), lt, lv, base)
			}
		}
	}
	m, _ := labels.NewMatcher(labels.MatchEqual, "job", "a")
	ids := h.Select(m)
	if len(ids) != 1 {
		t.Fatalf("selected %d series, want 1", len(ids))
	}
	h.Delete(1)
	if h.Len() != 1 {
		t.Fatalf("after delete the head holds %d series, want 1", h.Len())
	}
	if _, ok := h.Get(1); ok {
		t.Fatal("deleted series still present")
	}
	if len(h.Select(m)) != 0 {
		t.Fatal("deleted series still selected")
	}
}

func TestWALRoundTrip(t *testing.T) {
	var buf bytes.Buffer
	h := New().SetWAL(wal.NewWriter(&buf))
	ls := mustLabels(t, "__name__", "http_requests_total", "job", "api", "code", "200")
	for i := 0; i < 50; i++ {
		ts, v := seriesOf(i)
		if err := h.Append(ls, ts, v); err != nil {
			t.Fatal(err)
		}
	}
	if err := h.Close(); err != nil {
		t.Fatal(err)
	}
	// Replay into a fresh head.
	r := New()
	if err := r.Replay(bytes.NewReader(buf.Bytes())); err != nil {
		t.Fatal(err)
	}
	if r.Len() != 1 {
		t.Fatalf("replayed head holds %d series, want 1", r.Len())
	}
	m, _ := labels.NewMatcher(labels.MatchEqual, "code", "200")
	got := r.Select(m)
	if len(got) != 1 || got[0].Len() != 50 {
		t.Fatalf("replayed series = %v", got)
	}
	it := got[0].Iterator()
	i := 0
	for {
		ts, v, ok := it.Next()
		if !ok {
			break
		}
		wt, wv := seriesOf(i)
		if ts != wt || v != wv {
			t.Fatalf("replayed sample %d = (%d,%v), want (%d,%v)", i, ts, v, wt, wv)
		}
		i++
	}
}

func TestWALTruncatedTailReplays(t *testing.T) {
	var buf bytes.Buffer
	h := New().SetWAL(wal.NewWriter(&buf))
	ls := mustLabels(t, "__name__", "up", "job", "api")
	// Enough records to spill over several pages of the WAL.
	n := 3000
	for i := 0; i < n; i++ {
		ts, v := seriesOf(i)
		if err := h.Append(ls, ts, v); err != nil {
			t.Fatal(err)
		}
	}
	if err := h.Close(); err != nil {
		t.Fatal(err)
	}
	whole := buf.Bytes()
	// Cut the WAL in the middle of the second page.
	cut := whole[:wal.PageSize+40]
	r := New()
	if err := r.Replay(bytes.NewReader(cut)); err != nil {
		t.Fatalf("replay of a truncated WAL must not fail: %v", err)
	}
	got := r.Select()
	if len(got) != 1 {
		t.Fatalf("replayed %d series, want 1", len(got))
	}
	if got[0].Len() == 0 || got[0].Len() >= n {
		t.Fatalf("replayed %d samples, want a positive number below %d", got[0].Len(), n)
	}
	// Everything that survived must be a contiguous prefix.
	it := got[0].Iterator()
	i := 0
	for {
		ts, v, ok := it.Next()
		if !ok {
			break
		}
		wt, wv := seriesOf(i)
		if ts != wt || v != wv {
			t.Fatalf("replayed sample %d = (%d,%v), want (%d,%v)", i, ts, v, wt, wv)
		}
		i++
	}
	if i != got[0].Len() {
		t.Fatalf("iterated %d samples, want %d", i, got[0].Len())
	}
}

func TestSelectByRegexpAndName(t *testing.T) {
	h := New()
	add := func(name, job string, n int) {
		ls := mustLabels(t, "__name__", name, "job", job)
		for i := 0; i < n; i++ {
			ts, v := seriesOf(i)
			if err := h.Append(ls, ts, v); err != nil {
				t.Fatal(err)
			}
		}
	}
	add("http_requests_total", "api", 5)
	add("http_requests_total", "web", 5)
	add("up", "api", 2)
	if h.Len() != 3 {
		t.Fatalf("head holds %d series, want 3", h.Len())
	}
	m, _ := labels.NewMatcher(labels.MatchRegexp, "job", "a.*")
	if got := h.Select(m); len(got) != 2 {
		t.Fatalf("regexp selected %d series, want 2", len(got))
	}
	m2, _ := labels.NewMatcher(labels.MatchRegexp, "__name__", "http.*")
	if got := h.Select(m2); len(got) != 2 {
		t.Fatalf("name regexp selected %d series, want 2", len(got))
	}
}

func TestSpecialValuesInHead(t *testing.T) {
	h := New()
	ls := mustLabels(t, "__name__", "nan_series")
	values := []float64{0, math.Inf(1), math.Inf(-1), math.NaN(), math.MaxFloat64}
	for i, v := range values {
		if err := h.Append(ls, base+int64(i)*step, v); err != nil {
			t.Fatal(err)
		}
	}
	got := h.Select()
	it := got[0].Iterator()
	for i, want := range values {
		_, v, ok := it.Next()
		if !ok {
			t.Fatal("iterator ended early")
		}
		if math.IsNaN(want) {
			if !math.IsNaN(v) {
				t.Errorf("sample %d = %v, want NaN", i, v)
			}
			continue
		}
		if v != want {
			t.Errorf("sample %d = %v, want %v", i, v, want)
		}
	}
}
