package collector

import (
	"context"
	"errors"
	"testing"
	"time"

	"github.com/example/otel-clean/internal/otlp/model"
)

// rec is a minimal record used by the collector tests. It carries a signal
// and a name so a test can tell records apart.
type rec struct {
	signal model.Signal
	name   string
}

func (r rec) Signal() model.Signal { return r.signal }

// newRec builds a record of one signal. The signal values are the model
// constants: model.SignalTraces, model.SignalMetrics, model.SignalLogs.
func newRec(signal model.Signal, name string) rec {
	return rec{signal: signal, name: name}
}

// traceBatch builds a batch of trace records with the given names.
func traceBatch(names ...string) []Record {
	out := make([]Record, len(names))
	for i, n := range names {
		out[i] = newRec(model.SignalTraces, n)
	}
	return out
}

// recordNames lists the names of a batch, for order sensitive comparisons.
func recordNames(batch []Record) []string {
	out := make([]string, len(batch))
	for i, r := range batch {
		out[i] = r.(rec).name
	}
	return out
}

// A processor with both thresholds disabled releases every batch immediately,
// which is the pass-through shape.
func TestBatchProcessorPassThrough(t *testing.T) {
	bp := NewBatchProcessor(0, 0)
	out, err := bp.Process(context.Background(), traceBatch("a", "b", "c"))
	if err != nil {
		t.Fatalf("process: %v", err)
	}
	if len(out) != 3 {
		t.Fatalf("a pass-through must release the batch unchanged, got %v", recordNames(out))
	}
	if bp.Buffered() != 0 {
		t.Errorf("a pass-through buffers nothing, got %d", bp.Buffered())
	}
	if bp.Batches() != 1 {
		t.Errorf("batches: got %d, want 1", bp.Batches())
	}
}

// An empty batch is not work: it is not buffered, not counted and not
// released.
func TestBatchProcessorIgnoresEmptyInput(t *testing.T) {
	bp := NewBatchProcessor(2, 0)
	out, err := bp.Process(context.Background(), nil)
	if err != nil || out != nil {
		t.Fatalf("empty input: out=%v err=%v", out, err)
	}
	if bp.Buffered() != 0 || bp.Batches() != 0 {
		t.Errorf("an empty batch must not count: buffered=%d batches=%d",
			bp.Buffered(), bp.Batches())
	}
}

// MaxItems releases exactly MaxItems records and keeps the remainder, so a
// batch that overshoots the threshold is split and the tail stays buffered.
func TestBatchProcessorMaxItems(t *testing.T) {
	bp := NewBatchProcessor(2, 0)
	if out, err := bp.Process(context.Background(), traceBatch("a")); err != nil || len(out) != 0 {
		t.Fatalf("one record must stay buffered: out=%v err=%v", recordNames(out), err)
	}
	if bp.Buffered() != 1 {
		t.Fatalf("buffered: got %d, want 1", bp.Buffered())
	}
	// Three more records: the release takes exactly two and the rest stays.
	out, err := bp.Process(context.Background(), traceBatch("b", "c", "d"))
	if err != nil {
		t.Fatalf("process: %v", err)
	}
	if got := recordNames(out); len(got) != 2 || got[0] != "a" || got[1] != "b" {
		t.Fatalf("release: got %v, want [a b]", got)
	}
	if bp.Buffered() != 2 {
		t.Errorf("buffered: got %d, want 2", bp.Buffered())
	}
	if bp.Batches() != 1 {
		t.Errorf("batches: got %d, want 1", bp.Batches())
	}
	// The remainder is released by Flush.
	rest, err := bp.Flush(context.Background())
	if err != nil {
		t.Fatalf("flush: %v", err)
	}
	if got := recordNames(rest); len(got) != 2 || got[0] != "c" || got[1] != "d" {
		t.Errorf("flush: got %v, want [c d]", got)
	}
	if bp.Buffered() != 0 || bp.Batches() != 2 || bp.FlushedOnShutdown() != 2 {
		t.Errorf("counters: buffered=%d batches=%d flushed=%d",
			bp.Buffered(), bp.Batches(), bp.FlushedOnShutdown())
	}
}

// The time threshold is evaluated against the age of the oldest buffered
// record when new input arrives; a fake clock keeps the test instant.
func TestBatchProcessorMaxTime(t *testing.T) {
	now := time.Unix(1700000000, 0)
	bp := NewBatchProcessor(0, time.Second)
	bp.setNow(func() time.Time { return now })

	if out, err := bp.Process(context.Background(), traceBatch("a")); err != nil || len(out) != 0 {
		t.Fatalf("a fresh record must stay buffered: out=%v err=%v", recordNames(out), err)
	}
	// Half a second later the threshold is not met yet.
	now = now.Add(500 * time.Millisecond)
	if out, err := bp.Process(context.Background(), traceBatch("b")); err != nil || len(out) != 0 {
		t.Fatalf("the age threshold is not met yet: out=%v err=%v", recordNames(out), err)
	}
	// Past the threshold the whole buffer goes at once, because MaxItems is
	// disabled and the release takes everything.
	now = now.Add(600 * time.Millisecond)
	out, err := bp.Process(context.Background(), traceBatch("c"))
	if err != nil {
		t.Fatalf("process: %v", err)
	}
	if got := recordNames(out); len(got) != 3 || got[0] != "a" || got[2] != "c" {
		t.Fatalf("the aged buffer must be released: got %v", got)
	}
	if bp.Buffered() != 0 {
		t.Errorf("buffered: got %d, want 0", bp.Buffered())
	}
	// A nil clock restores time.Now.
	bp.setNow(nil)
	if bp.now == nil {
		t.Error("setNow(nil) must restore the real clock")
	}
}

func TestBatchProcessorFlush(t *testing.T) {
	bp := NewBatchProcessor(4, 0)
	// Flushing an empty buffer is not an error and counts nothing.
	if out, err := bp.Flush(context.Background()); err != nil || len(out) != 0 {
		t.Fatalf("an empty flush: out=%v err=%v", out, err)
	}
	if bp.Batches() != 0 || bp.FlushedOnShutdown() != 0 {
		t.Errorf("an empty flush must not count: batches=%d flushed=%d",
			bp.Batches(), bp.FlushedOnShutdown())
	}
	if _, err := bp.Process(context.Background(), traceBatch("a", "b")); err != nil {
		t.Fatalf("process: %v", err)
	}
	out, err := bp.Flush(context.Background())
	if err != nil {
		t.Fatalf("flush: %v", err)
	}
	if got := recordNames(out); len(got) != 2 || got[0] != "a" || got[1] != "b" {
		t.Fatalf("flush: got %v, want [a b]", got)
	}
	if bp.FlushedOnShutdown() != 2 || bp.Buffered() != 0 {
		t.Errorf("counters: flushed=%d buffered=%d", bp.FlushedOnShutdown(), bp.Buffered())
	}
	// A second flush has nothing left to give.
	if out, err := bp.Flush(context.Background()); err != nil || len(out) != 0 {
		t.Errorf("a second flush: out=%v err=%v", out, err)
	}
}

func TestBatchProcessorShutdown(t *testing.T) {
	bp := NewBatchProcessor(8, 0)
	if _, err := bp.Process(context.Background(), traceBatch("a")); err != nil {
		t.Fatalf("process: %v", err)
	}
	if err := bp.Shutdown(context.Background()); err != nil {
		t.Fatalf("shutdown: %v", err)
	}
	// Shutdown is idempotent.
	if err := bp.Shutdown(context.Background()); err != nil {
		t.Errorf("a second shutdown: %v", err)
	}
	// A shut down processor refuses work; the buffered records are lost,
	// exactly as in-flight data is lost when a collector stops.
	if _, err := bp.Process(context.Background(), traceBatch("b")); err == nil {
		t.Error("a shut down processor must reject records")
	}
	if bp.Buffered() != 1 {
		t.Errorf("shutdown must not touch the buffer, got %d", bp.Buffered())
	}
}

func TestBatchProcessorRespectsContext(t *testing.T) {
	bp := NewBatchProcessor(0, 0)
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	if _, err := bp.Process(ctx, traceBatch("a")); !errors.Is(err, context.Canceled) {
		t.Errorf("process with a canceled context: got %v", err)
	}
	if _, err := bp.Flush(ctx); !errors.Is(err, context.Canceled) {
		t.Errorf("flush with a canceled context: got %v", err)
	}
}
