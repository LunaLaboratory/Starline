package collector

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"
)

// staticProcessor passes every batch through unchanged and counts its calls.
// It is the stand-in for a real processor such as the batch processor.
type staticProcessor struct {
	processed int
	flushes   int
	shutdowns int

	// err, when set, fails every Process call.
	err error
	// flushOut is what Flush releases.
	flushOut []Record
}

func (p *staticProcessor) Process(ctx context.Context, in []Record) ([]Record, error) {
	if p.err != nil {
		return nil, p.err
	}
	p.processed += len(in)
	return in, nil
}

func (p *staticProcessor) Flush(ctx context.Context) ([]Record, error) {
	p.flushes++
	return p.flushOut, nil
}

func (p *staticProcessor) Shutdown(ctx context.Context) error {
	p.shutdowns++
	return nil
}

// dropProcessor removes every record whose name carries the prefix, which is
// how attribute filtering or tail sampling shows up in a pipeline.
type dropProcessor struct {
	prefix  string
	dropped int
}

func (p *dropProcessor) Process(ctx context.Context, in []Record) ([]Record, error) {
	out := make([]Record, 0, len(in))
	for _, r := range in {
		if strings.HasPrefix(r.(rec).name, p.prefix) {
			p.dropped++
			continue
		}
		out = append(out, r)
	}
	return out, nil
}

func (p *dropProcessor) Flush(ctx context.Context) ([]Record, error) { return nil, nil }

func (p *dropProcessor) Shutdown(ctx context.Context) error { return nil }

func TestNewPipelineValidation(t *testing.T) {
	recv := NewMemoryReceiver(traceBatch("a"))
	exp := NewMemoryExporter()
	if _, err := NewPipeline("p", nil, nil, exp); !errors.Is(err, ErrNoReceiver) {
		t.Errorf("a nil receiver must report ErrNoReceiver, got %v", err)
	}
	if _, err := NewPipeline("p", recv, nil, nil); !errors.Is(err, ErrNoExporter) {
		t.Errorf("a nil exporter must report ErrNoExporter, got %v", err)
	}
	// A nil processor slice is a processor-less pipeline, which is valid.
	p, err := NewPipeline("p", recv, nil, exp)
	if err != nil {
		t.Fatalf("a pipeline without processors: %v", err)
	}
	if p.Name() != "p" {
		t.Errorf("name: got %q, want p", p.Name())
	}
}

func TestMustPipelinePanics(t *testing.T) {
	defer func() {
		if recover() == nil {
			t.Error("MustPipeline must panic on a nil component")
		}
	}()
	MustPipeline("p", nil, nil, nil)
}

func TestPipelineMovesRecords(t *testing.T) {
	recv := NewMemoryReceiver(traceBatch("a", "b"), traceBatch("c"))
	exp := NewMemoryExporter()
	proc := &staticProcessor{}
	p := MustPipeline("pipe", recv, []Processor{proc}, exp)
	if err := p.Run(context.Background()); err != nil {
		t.Fatalf("run: %v", err)
	}
	st := p.Stats()
	if st.Received != 3 || st.Exported != 3 || st.Batches != 2 || st.Flushed != 0 {
		t.Errorf("stats: %+v", st)
	}
	if st.Dropped() != 0 {
		t.Errorf("dropped: got %d, want 0", st.Dropped())
	}
	if proc.processed != 3 {
		t.Errorf("the processor saw %d records, want 3", proc.processed)
	}
	got := recordNames(exp.Records())
	if len(got) != 3 || got[0] != "a" || got[1] != "b" || got[2] != "c" {
		t.Errorf("exported: got %v, want [a b c]", got)
	}
	// Every stage is shut down on the way out.
	if err := exp.Export(context.Background(), traceBatch("x")); err == nil {
		t.Error("the exporter must be shut down after Run")
	}
	if _, err := recv.Start(context.Background()); err == nil {
		t.Error("the receiver must be shut down after Run")
	}
}

// A processor that never reaches its threshold holds everything until the
// pipeline drains, so the drain, not the main loop, feeds the exporter.
func TestPipelineFlushesProcessorOnShutdown(t *testing.T) {
	bp := NewBatchProcessor(10, 0)
	recv := NewMemoryReceiver(traceBatch("a", "b", "c"))
	exp := NewMemoryExporter()
	p := MustPipeline("pipe", recv, []Processor{bp}, exp)
	if err := p.Run(context.Background()); err != nil {
		t.Fatalf("run: %v", err)
	}
	st := p.Stats()
	if st.Received != 3 || st.Exported != 3 || st.Flushed != 3 || st.Batches != 1 {
		t.Errorf("stats: %+v", st)
	}
	if names := recordNames(exp.Records()); len(names) != 3 {
		t.Errorf("the flushed records must reach the exporter: got %v", names)
	}
	if bp.Buffered() != 0 {
		t.Errorf("the processor must be empty after the flush, got %d", bp.Buffered())
	}
}

// What a processor flushes during the drain is pushed through the rest of
// the chain before it is exported.
func TestPipelineDrainFeedsRestOfChain(t *testing.T) {
	recv := NewMemoryReceiver(traceBatch("drop-a", "drop-b"))
	exp := NewMemoryExporter()
	holder := &staticProcessor{flushOut: traceBatch("drop-x", "keep-y")}
	p := MustPipeline("pipe", recv, []Processor{holder, &dropProcessor{prefix: "drop"}}, exp)
	if err := p.Run(context.Background()); err != nil {
		t.Fatalf("run: %v", err)
	}
	st := p.Stats()
	if st.Received != 2 || st.Exported != 1 || st.Flushed != 2 || st.Batches != 1 {
		t.Errorf("stats: %+v", st)
	}
	if got := recordNames(exp.Records()); len(got) != 1 || got[0] != "keep-y" {
		t.Errorf("exported: got %v, want [keep-y]", got)
	}
	if holder.flushes != 1 || holder.shutdowns != 1 {
		t.Errorf("the holder was not used as expected: %+v", holder)
	}
}

func TestPipelineFiltersRecords(t *testing.T) {
	recv := NewMemoryReceiver(traceBatch("keep-a", "drop-b", "keep-c"))
	exp := NewMemoryExporter()
	f := &dropProcessor{prefix: "drop"}
	p := MustPipeline("pipe", recv, []Processor{f}, exp)
	if err := p.Run(context.Background()); err != nil {
		t.Fatalf("run: %v", err)
	}
	st := p.Stats()
	if st.Exported != 2 || st.Dropped() != 1 {
		t.Errorf("stats: %+v (dropped=%d)", st, st.Dropped())
	}
	got := recordNames(exp.Records())
	if len(got) != 2 || got[0] != "keep-a" || got[1] != "keep-c" {
		t.Errorf("exported: got %v, want [keep-a keep-c]", got)
	}
	if f.dropped != 1 {
		t.Errorf("the filter dropped %d records, want 1", f.dropped)
	}
}

// A batch the chain reduces to nothing is never handed to the exporter.
func TestPipelineDroppedBatchIsNotExported(t *testing.T) {
	recv := NewMemoryReceiver(traceBatch("drop-a", "drop-b"))
	exp := NewMemoryExporter()
	p := MustPipeline("pipe", recv, []Processor{&dropProcessor{prefix: "drop"}}, exp)
	if err := p.Run(context.Background()); err != nil {
		t.Fatalf("run: %v", err)
	}
	st := p.Stats()
	if st.Received != 2 || st.Exported != 0 || st.Batches != 0 {
		t.Errorf("stats: %+v", st)
	}
	if len(exp.Records()) != 0 {
		t.Errorf("nothing must be exported, got %v", recordNames(exp.Records()))
	}
}

// Two processors chain: the filter runs first and the batch processor packs
// what survives.
func TestPipelineChainsProcessors(t *testing.T) {
	recv := NewMemoryReceiver(traceBatch("drop-a", "keep-b", "drop-c", "keep-d"))
	exp := NewMemoryExporter()
	bp := NewBatchProcessor(2, 0)
	p := MustPipeline("pipe", recv,
		[]Processor{&dropProcessor{prefix: "drop"}, bp}, exp)
	if err := p.Run(context.Background()); err != nil {
		t.Fatalf("run: %v", err)
	}
	got := recordNames(exp.Records())
	if len(got) != 2 || got[0] != "keep-b" || got[1] != "keep-d" {
		t.Fatalf("exported: got %v, want [keep-b keep-d]", got)
	}
	st := p.Stats()
	if st.Received != 4 || st.Exported != 2 || st.Batches != 1 {
		t.Errorf("stats: %+v", st)
	}
}

func TestPipelineProcessorErrorStopsRun(t *testing.T) {
	recv := NewMemoryReceiver(traceBatch("a"))
	exp := NewMemoryExporter()
	bad := &staticProcessor{err: errors.New("processor boom")}
	p := MustPipeline("pipe", recv, []Processor{bad}, exp)
	err := p.Run(context.Background())
	if err == nil || !strings.Contains(err.Error(), "processor boom") {
		t.Fatalf("run: %v", err)
	}
	// The failing stage is still shut down with the rest.
	if bad.shutdowns != 1 {
		t.Errorf("the processor must be shut down, got %d calls", bad.shutdowns)
	}
	if st := p.Stats(); st.Exported != 0 {
		t.Errorf("a failed stage must not export: %+v", st)
	}
}

func TestPipelineExportError(t *testing.T) {
	recv := NewMemoryReceiver(traceBatch("a"))
	exp := &MemoryExporter{Hook: func([]Record) error { return errors.New("export boom") }}
	p := MustPipeline("pipe", recv, nil, exp)
	err := p.Run(context.Background())
	if err == nil || !strings.Contains(err.Error(), "export boom") {
		t.Fatalf("run: %v", err)
	}
	if st := p.Stats(); st.Exported != 0 {
		t.Errorf("a failed export must not count: %+v", st)
	}
}

// A canceled run reports ErrCanceled and still shuts every stage down.
func TestPipelineCanceled(t *testing.T) {
	ctx, cancel := context.WithCancel(context.Background())
	recv := NewMemoryReceiver(traceBatch("a"), traceBatch("b"))
	recv.Interval = 50 * time.Millisecond
	exp := NewMemoryExporter()
	p := MustPipeline("pipe", recv, nil, exp)
	cancel()
	err := p.Run(ctx)
	if !errors.Is(err, ErrCanceled) {
		t.Fatalf("run: %v", err)
	}
	// Graceful shutdown still happened.
	if err := exp.Export(context.Background(), traceBatch("x")); err == nil {
		t.Error("the exporter must be shut down even after a canceled run")
	}
	if len(exp.Records()) != 0 {
		t.Errorf("nothing must be exported, got %v", recordNames(exp.Records()))
	}
}
