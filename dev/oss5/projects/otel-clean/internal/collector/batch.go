package collector

import (
	"context"
	"fmt"
	"sync"
	"time"
)

// BatchProcessor buffers records and releases them downstream in batches.
//
// A batch is released as soon as one of two thresholds is met:
//
//   - MaxItems: the buffer holds at least that many records.
//   - MaxTime:  at least that much time has passed since the oldest record
//     still in the buffer was added.
//
// Both thresholds are optional. With MaxItems == 0 and MaxTime == 0 the
// processor is a pass-through that releases every batch immediately. Whatever
// is still buffered when the pipeline drains is released by Flush, and then
// the buffers are emptied.
//
// The time threshold is evaluated when new input arrives (or on Flush), not
// by a background timer, so a processor left idle with a full buffer keeps it
// until the next batch or the drain. This matches the shape of a pipeline that
// receives batches from a receiver rather than reading a ticker.
type BatchProcessor struct {
	// MaxItems is the record count that releases a batch. Zero disables it.
	MaxItems int
	// MaxTime is the age that releases a batch. Zero disables it.
	MaxTime time.Duration

	// now is the clock. Tests replace it with a fake clock so the time
	// threshold can be checked without sleeping.
	now func() time.Time

	mu       sync.Mutex
	buf      []Record
	firstAt  time.Time
	batches  int
	flushed  int
	shutdown bool
}

// NewBatchProcessor returns a buffering processor. A non-positive MaxItems or
// MaxTime disables that threshold.
func NewBatchProcessor(maxItems int, maxTime time.Duration) *BatchProcessor {
	return &BatchProcessor{MaxItems: maxItems, MaxTime: maxTime, now: time.Now}
}

// setNow installs a clock; nil restores time.Now. It is used by tests.
func (p *BatchProcessor) setNow(f func() time.Time) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if f == nil {
		p.now = time.Now
		return
	}
	p.now = f
}

// Process implements Processor.
func (p *BatchProcessor) Process(ctx context.Context, in []Record) ([]Record, error) {
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.shutdown {
		return nil, fmt.Errorf("collector: batch processor is shut down")
	}
	if len(in) == 0 {
		return nil, nil
	}
	if p.MaxItems == 0 && p.MaxTime == 0 {
		p.batches++
		return in, nil
	}
	p.buf = append(p.buf, in...)
	if p.firstAt.IsZero() {
		p.firstAt = p.now()
	}
	return p.releaseLocked(), nil
}

// Flush implements Processor: it releases everything still buffered.
func (p *BatchProcessor) Flush(ctx context.Context) ([]Record, error) {
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	if len(p.buf) == 0 {
		return nil, nil
	}
	out := p.buf
	p.buf = nil
	p.firstAt = time.Time{}
	p.batches++
	p.flushed += len(out)
	return out, nil
}

// Shutdown implements Processor. A processor that was never flushed loses
// whatever it still holds, exactly as a collector processor does when it is
// shut down with data in flight.
func (p *BatchProcessor) Shutdown(ctx context.Context) error {
	p.mu.Lock()
	defer p.mu.Unlock()
	p.shutdown = true
	return nil
}

// Buffered reports how many records are currently held.
func (p *BatchProcessor) Buffered() int {
	p.mu.Lock()
	defer p.mu.Unlock()
	return len(p.buf)
}

// Batches reports how many batches the processor released, including the
// final flush.
func (p *BatchProcessor) Batches() int {
	p.mu.Lock()
	defer p.mu.Unlock()
	return p.batches
}

// FlushedOnShutdown reports how many records Flush released.
func (p *BatchProcessor) FlushedOnShutdown() int {
	p.mu.Lock()
	defer p.mu.Unlock()
	return p.flushed
}

// releaseLocked returns a batch when a threshold is met. The caller holds the
// mutex. MaxItems releases exactly MaxItems records so a stay buffer keeps
// whatever the sender sent after the threshold was reached.
func (p *BatchProcessor) releaseLocked() []Record {
	fire := false
	if p.MaxItems > 0 && len(p.buf) >= p.MaxItems {
		fire = true
	}
	if !fire && p.MaxTime > 0 && !p.firstAt.IsZero() &&
		p.now().Sub(p.firstAt) >= p.MaxTime {
		fire = true
	}
	if !fire {
		return nil
	}
	n := len(p.buf)
	if p.MaxItems > 0 {
		n = min(n, p.MaxItems)
	}
	out := make([]Record, n)
	copy(out, p.buf[:n])
	rest := p.buf[n:]
	p.buf = append(p.buf[:0], rest...)
	if len(p.buf) == 0 {
		p.firstAt = time.Time{}
	} else {
		p.firstAt = p.now()
	}
	p.batches++
	return out
}
