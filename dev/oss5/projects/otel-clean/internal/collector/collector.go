// Package collector implements the pipeline skeleton of an OpenTelemetry
// Collector style reprocessing chain: receivers produce telemetry, processors
// transform it, and exporters hand it to a destination.
//
// The design follows the collector's published architecture (a pipeline of
// receiver, processor chain, exporter connected by data flow) and the OTLP
// specification's advice about batching and shutdown. This is a skeleton:
// it models the interfaces and the data flow, not the components. No upstream
// code was read or copied.
//
// # Data flow
//
//	receiver -> [processor]* -> exporter
//
// Every stage moves *batches* of records. Working on batches (rather than one
// record at a time) is what makes a batch processor expressible: it buffers
// incoming records and releases them downstream once its threshold is hit, or
// during shutdown when its Flush method is called.
//
// # Shutdown
//
// Pipeline.Run always shuts down, whether it ended because the receiver ran
// dry, because the context was canceled, or because a stage failed. On the
// way out it drains what the processors still hold (flush) and shuts the
// stages down in reverse order. Shutdown uses a context derived with
// context.WithoutCancel, so a canceled Run can still flush cleanly.
package collector

import (
	"context"
	"errors"
	"fmt"
	"sync"

	"github.com/example/otel-clean/internal/otlp/model"
)

// Record is one unit of telemetry inside a pipeline. Any OTLP envelope
// message implements it: *model.TracesData, *model.MetricsData,
// *model.LogsData, and the per-resource messages *model.ResourceSpans,
// *model.ResourceMetrics, *model.ResourceLogs.
type Record interface {
	Signal() model.Signal
}

// Receiver starts producing batches of records on a channel and closes it
// when it is done. Shutdown releases whatever the receiver holds.
type Receiver interface {
	Start(ctx context.Context) (<-chan []Record, error)
	Shutdown(ctx context.Context) error
}

// Processor transforms one batch into the next. It may return a shorter
// batch (filtering), a longer or reordered one (mapping, fan-out), or an
// empty batch (dropping everything).
//
// Flush is called once, after the source is drained, and returns records the
// processor was still holding. It must not return an error merely because
// there is nothing to flush.
type Processor interface {
	Process(ctx context.Context, in []Record) ([]Record, error)
	Flush(ctx context.Context) ([]Record, error)
	Shutdown(ctx context.Context) error
}

// Exporter hands a batch to the destination.
type Exporter interface {
	Export(ctx context.Context, records []Record) error
	Shutdown(ctx context.Context) error
}

// Errors returned by Pipeline.Run.
var (
	// ErrNoReceiver is returned by NewPipeline when no receiver is given.
	ErrNoReceiver = fmt.Errorf("collector: pipeline has no receiver")
	// ErrNoExporter is returned by NewPipeline when no exporter is given.
	ErrNoExporter = fmt.Errorf("collector: pipeline has no exporter")
	// ErrCanceled wraps a context cancellation, so callers can tell it apart
	// from a component failure.
	ErrCanceled = fmt.Errorf("collector: pipeline canceled")
)

// Stats reports what a pipeline moved.
type Stats struct {
	// Received counts records taken from the receiver.
	Received int
	// Exported counts records that reached the exporter.
	Exported int
	// Batches counts calls to Export.
	Batches int
	// Flushed counts records released by a processor during shutdown.
	Flushed int
}

// Dropped is the number of records that entered the pipeline but never
// reached the exporter, i.e. Received minus Exported.
func (s Stats) Dropped() int { return s.Received - s.Exported }

// Pipeline connects one receiver, a chain of processors and one exporter.
type Pipeline struct {
	name       string
	receiver   Receiver
	processors []Processor
	exporter   Exporter

	mu    sync.Mutex
	stats Stats
}

// NewPipeline builds a pipeline. A pipeline without processors is valid
// (receiver straight to exporter).
func NewPipeline(name string, r Receiver, ps []Processor, e Exporter) (*Pipeline, error) {
	if r == nil {
		return nil, ErrNoReceiver
	}
	if e == nil {
		return nil, ErrNoExporter
	}
	out := &Pipeline{name: name, receiver: r, exporter: e}
	out.processors = append(out.processors, ps...)
	return out, nil
}

// MustPipeline is NewPipeline but panics on a nil receiver or exporter.
func MustPipeline(name string, r Receiver, ps []Processor, e Exporter) *Pipeline {
	p, err := NewPipeline(name, r, ps, e)
	if err != nil {
		panic(err)
	}
	return p
}

// Name returns the pipeline name used in error messages.
func (p *Pipeline) Name() string { return p.name }

// Stats returns a snapshot of the counters.
func (p *Pipeline) Stats() Stats {
	p.mu.Lock()
	defer p.mu.Unlock()
	return p.stats
}

func (p *Pipeline) add(f func(*Stats)) {
	p.mu.Lock()
	defer p.mu.Unlock()
	f(&p.stats)
}

// Run drives the pipeline until the receiver channel closes or ctx is
// canceled, then drains and shuts everything down.
//
// It returns nil when the pipeline ran to completion and every component
// failed to report a problem. It returns an error wrapping ErrCanceled when
// ctx ended the run, and the joined component errors in every case.
func (p *Pipeline) Run(ctx context.Context) error {
	if p.receiver == nil || p.exporter == nil {
		return errors.Join(ErrNoReceiver, ErrNoExporter)
	}
	ch, err := p.receiver.Start(ctx)
	if err != nil {
		return fmt.Errorf("%s: receiver start: %w", p.name, err)
	}

	var runErr error
	canceled := false
loop:
	for {
		select {
		case <-ctx.Done():
			canceled = true
			runErr = fmt.Errorf("%s: %w: %v", p.name, ErrCanceled, ctx.Err())
			break loop
		case batch, ok := <-ch:
			if !ok {
				break loop
			}
			if len(batch) == 0 {
				continue
			}
			p.add(func(s *Stats) { s.Received += len(batch) })
			out, err := p.forward(ctx, batch, p.processors)
			if err != nil {
				runErr = fmt.Errorf("%s: %w", p.name, err)
				break loop
			}
			if err := p.export(ctx, out); err != nil {
				runErr = err
				break loop
			}
		}
	}

	if canceled {
		// The receiver may still be blocked on a send; shutting it down
		// releases the channel and unblocks the goroutine.
		if err := p.receiver.Shutdown(context.WithoutCancel(ctx)); err != nil {
			runErr = errors.Join(runErr, fmt.Errorf("%s: receiver shutdown: %w", p.name, err))
		}
		for _, b := range drainChannel(ch) {
			p.add(func(s *Stats) { s.Received += len(b) })
		}
	}

	var errs []error
	if runErr != nil {
		errs = append(errs, runErr)
	}
	shutdownCtx := context.WithoutCancel(ctx)
	if err := p.drain(shutdownCtx); err != nil {
		errs = append(errs, err)
	}
	if err := p.shutdown(shutdownCtx); err != nil {
		errs = append(errs, err)
	}
	return errors.Join(errs...)
}

// forward pushes a batch through a chain of processors.
func (p *Pipeline) forward(ctx context.Context, in []Record, chain []Processor) ([]Record, error) {
	out := in
	for _, pr := range chain {
		var err error
		out, err = pr.Process(ctx, out)
		if err != nil {
			return nil, fmt.Errorf("processor %T: %w", pr, err)
		}
	}
	return out, nil
}

// export hands a batch to the exporter, counting it when the exporter
// accepted it.
func (p *Pipeline) export(ctx context.Context, out []Record) error {
	if len(out) == 0 {
		return nil
	}
	if err := p.exporter.Export(ctx, out); err != nil {
		return fmt.Errorf("exporter %T: %w", p.exporter, err)
	}
	p.add(func(s *Stats) {
		s.Exported += len(out)
		s.Batches++
	})
	return nil
}

// drain asks each processor, in order, for whatever it still holds and sends
// the result through the rest of the chain and into the exporter.
func (p *Pipeline) drain(ctx context.Context) error {
	var errs []error
	for i, pr := range p.processors {
		out, err := pr.Flush(ctx)
		if err != nil {
			errs = append(errs, fmt.Errorf("%s: processor %T flush: %w", p.name, pr, err))
			continue
		}
		if len(out) == 0 {
			continue
		}
		p.add(func(s *Stats) { s.Flushed += len(out) })
		out, err = p.forward(ctx, out, p.processors[i+1:])
		if err != nil {
			errs = append(errs, err)
			continue
		}
		if err := p.export(ctx, out); err != nil {
			errs = append(errs, err)
		}
	}
	return errors.Join(errs...)
}

// shutdown stops the stages, exporters last? no: reverse order, receivers and
// exporters last so that draining can still write to the exporter.
func (p *Pipeline) shutdown(ctx context.Context) error {
	var errs []error
	for i := len(p.processors) - 1; i >= 0; i-- {
		if err := p.processors[i].Shutdown(ctx); err != nil {
			errs = append(errs, fmt.Errorf("%s: processor %T shutdown: %w", p.name, p.processors[i], err))
		}
	}
	if err := p.exporter.Shutdown(ctx); err != nil {
		errs = append(errs, fmt.Errorf("%s: exporter %T shutdown: %w", p.name, p.exporter, err))
	}
	if err := p.receiver.Shutdown(ctx); err != nil {
		errs = append(errs, fmt.Errorf("%s: receiver shutdown: %v", p.name, err))
	}
	return errors.Join(errs...)
}

// drainChannel empties a receiver channel without blocking.
func drainChannel(ch <-chan []Record) [][]Record {
	var out [][]Record
	for {
		select {
		case b, ok := <-ch:
			if !ok {
				return out
			}
			out = append(out, b)
		default:
			return out
		}
	}
}
