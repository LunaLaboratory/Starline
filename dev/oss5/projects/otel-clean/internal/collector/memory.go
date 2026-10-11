package collector

import (
	"context"
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

// MemoryReceiver replays a fixed set of batches. It is the test double used
// in place of a real receiver (an OTLP/HTTP endpoint, a file reader, and so
// on), and it is what the CLI uses to feed a payload into a pipeline.
//
// Batches are sent in order. When Interval is non-zero the receiver waits that
// long before each batch, which is how a caller makes a run long enough to be
// canceled mid-flight.
type MemoryReceiver struct {
	// Batches are the records to replay. They are sent unchanged, so the
	// caller keeps ownership of the slices.
	Batches [][]Record
	// Interval, when positive, is the delay before each batch.
	Interval time.Duration

	sent   atomic.Int64
	mu     sync.Mutex
	closed bool
}

// NewMemoryReceiver returns a receiver that replays batches.
func NewMemoryReceiver(batches ...[]Record) *MemoryReceiver {
	out := &MemoryReceiver{}
	for _, b := range batches {
		if b == nil {
			continue
		}
		out.Batches = append(out.Batches, b)
	}
	return out
}

// Start implements Receiver. It returns a channel that receives one batch at a
// time and is closed when the replay is over or ctx is canceled.
func (r *MemoryReceiver) Start(ctx context.Context) (<-chan []Record, error) {
	r.mu.Lock()
	if r.closed {
		r.mu.Unlock()
		return nil, fmt.Errorf("collector: memory receiver is closed")
	}
	r.mu.Unlock()

	out := make(chan []Record)
	go func() {
		defer close(out)
		for _, batch := range r.Batches {
			if r.Interval > 0 {
				t := time.NewTimer(r.Interval)
				select {
				case <-ctx.Done():
					t.Stop()
					return
				case <-t.C:
				}
			}
			select {
			case out <- batch:
				r.sent.Add(int64(len(batch)))
			case <-ctx.Done():
				return
			}
		}
	}()
	return out, nil
}

// Sent reports how many records the receiver handed over.
func (r *MemoryReceiver) Sent() int { return int(r.sent.Load()) }

// Shutdown implements Receiver. It is idempotent.
func (r *MemoryReceiver) Shutdown(ctx context.Context) error {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.closed = true
	return nil
}

// MemoryExporter collects everything it is given. It is the test double used
// in place of a real exporter (an OTLP/HTTP sender, a file writer, and so on),
// and what the CLI uses to print a payload back out.
//
// The zero value is ready to use. It is safe for concurrent use.
type MemoryExporter struct {
	// Hook, when set, is called before a batch is stored. Returning an error
	// fails the export, which is how export failure is tested.
	Hook func(records []Record) error

	mu      sync.Mutex
	batches [][]Record
	closed  bool
}

// NewMemoryExporter returns an empty exporter.
func NewMemoryExporter() *MemoryExporter { return &MemoryExporter{} }

// Export implements Exporter.
func (e *MemoryExporter) Export(ctx context.Context, records []Record) error {
	if err := ctx.Err(); err != nil {
		return err
	}
	e.mu.Lock()
	defer e.mu.Unlock()
	if e.closed {
		return fmt.Errorf("collector: memory exporter is closed")
	}
	if e.Hook != nil {
		return e.Hook(records)
	}
	e.batches = append(e.batches, append([]Record(nil), records...))
	return nil
}

// Batches returns a copy of the exported batches, in export order.
func (e *MemoryExporter) Batches() [][]Record {
	e.mu.Lock()
	defer e.mu.Unlock()
	out := make([][]Record, 0, len(e.batches))
	for _, b := range e.batches {
		out = append(out, append([]Record(nil), b...))
	}
	return out
}

// Records returns everything that was exported, flattened.
func (e *MemoryExporter) Records() []Record {
	e.mu.Lock()
	defer e.mu.Unlock()
	var out []Record
	for _, b := range e.batches {
		out = append(out, b...)
	}
	return out
}

// Reset forgets everything exported so far.
func (e *MemoryExporter) Reset() {
	e.mu.Lock()
	defer e.mu.Unlock()
	e.batches = nil
}

// Shutdown implements Exporter. It is idempotent.
func (e *MemoryExporter) Shutdown(ctx context.Context) error {
	e.mu.Lock()
	defer e.mu.Unlock()
	e.closed = true
	return nil
}
