// Package cli implements the otlp-cli command: it reads one OTLP/JSON
// payload from standard input, pushes it through a collector pipeline, and
// writes the result to standard output.
//
// The command is the demonstration harness for the other packages: nothing in
// it is OTLP specific beyond picking the envelope and the records.
package cli

import (
	"context"
	"fmt"
	"io"
	"strconv"
	"strings"
	"time"

	"github.com/example/otel-clean/internal/collector"
	"github.com/example/otel-clean/internal/otlp/model"
	"github.com/example/otel-clean/internal/otlpjson"
)

// Options configures Run.
type Options struct {
	// Signal selects the payload envelope: "auto" (the default) detects it
	// from the top level key; "traces", "metrics" and "logs" force one.
	Signal string
	// BatchSize is the record count that makes the batch processor emit. Zero
	// makes it a pass-through that only flushes on shutdown.
	BatchSize int
	// BatchTimeout is the maximum age of a buffered record. Zero disables it.
	BatchTimeout time.Duration
	// Chunk is how many records the memory receiver sends per batch. It is
	// independent of BatchSize: a receiver that sends small batches and a
	// processor that packs large ones is the normal collector shape.
	Chunk int
	// Indent, when non-empty, pretty prints the output with that unit.
	Indent string
	// Stats writes a one line summary of what the pipeline moved.
	Stats bool
}

// Defaults applied to a zero Options value.
const (
	// DefaultBatchSize is the record count that makes the batch processor emit.
	DefaultBatchSize = 16
	// DefaultChunk is how many records the memory receiver sends per batch.
	DefaultChunk = 8
)

// Run reads one payload from in, pushes it through a pipeline and writes the
// result to out. Diagnostics go to errOut so out stays a clean JSON stream.
func Run(opts Options, in io.Reader, out, errOut io.Writer) error {
	if opts.BatchSize < 0 {
		return fmt.Errorf("cli: -batch-size must not be negative")
	}
	if opts.Chunk < 0 {
		return fmt.Errorf("cli: -chunk must not be negative")
	}
	data, err := io.ReadAll(in)
	if err != nil {
		return fmt.Errorf("cli: cannot read stdin: %w", err)
	}
	records, err := decodeRecords(data, opts.Signal)
	if err != nil {
		return err
	}

	chunk := opts.Chunk
	if chunk == 0 {
		chunk = DefaultChunk
	}
	receiver := collector.NewMemoryReceiver(chunkRecords(records, chunk)...)
	batch := collector.NewBatchProcessor(opts.BatchSize, opts.BatchTimeout)
	exporter := collector.NewMemoryExporter()
	pipe := collector.MustPipeline("otlp-cli", receiver,
		[]collector.Processor{batch}, exporter)

	runErr := pipe.Run(context.Background())

	writeOpts := otlpjson.WriteOptions{Indent: opts.Indent}
	any := make([]any, 0, len(exporter.Records()))
	for _, r := range exporter.Records() {
		any = append(any, r)
	}
	if _, err := writeOpts.WriteRecords(out, any); err != nil {
		return err
	}
	if opts.Stats {
		printStats(errOut, pipe.Stats(), len(records))
	}
	if runErr != nil {
		return fmt.Errorf("cli: pipeline: %w", runErr)
	}
	return nil
}

// decodeRecords turns a payload into pipeline records: one record per
// resource group, which is the granularity an OTLP receiver would forward.
func decodeRecords(data []byte, signal string) ([]collector.Record, error) {
	switch normalizeSignal(signal) {
	case "auto":
		s, err := otlpjson.SignalOf(data)
		if err != nil {
			return nil, err
		}
		return recordsFor(s, data)
	case "traces":
		return recordsFor(model.SignalTraces, data)
	case "metrics":
		return recordsFor(model.SignalMetrics, data)
	case "logs":
		return recordsFor(model.SignalLogs, data)
	default:
		return nil, fmt.Errorf("cli: unknown signal %q: want auto, traces, metrics or logs",
			signal)
	}
}

func recordsFor(s model.Signal, data []byte) ([]collector.Record, error) {
	switch s {
	case model.SignalTraces:
		td, err := otlpjson.DecodeTraces(data)
		if err != nil {
			return nil, err
		}
		out := make([]collector.Record, 0, len(td.ResourceSpans))
		for _, rs := range td.ResourceSpans {
			out = append(out, rs)
		}
		return out, nil
	case model.SignalMetrics:
		md, err := otlpjson.DecodeMetrics(data)
		if err != nil {
			return nil, err
		}
		out := make([]collector.Record, 0, len(md.ResourceMetrics))
		for _, rm := range md.ResourceMetrics {
			out = append(out, rm)
		}
		return out, nil
	case model.SignalLogs:
		ld, err := otlpjson.DecodeLogs(data)
		if err != nil {
			return nil, err
		}
		out := make([]collector.Record, 0, len(ld.ResourceLogs))
		for _, rl := range ld.ResourceLogs {
			out = append(out, rl)
		}
		return out, nil
	default:
		return nil, fmt.Errorf("cli: payload carries no telemetry signal")
	}
}

func chunkRecords(records []collector.Record, size int) [][]collector.Record {
	if size <= 0 || len(records) == 0 {
		return nil
	}
	var out [][]collector.Record
	for i := 0; i < len(records); i += size {
		end := i + size
		if end > len(records) {
			end = len(records)
		}
		out = append(out, records[i:end])
	}
	return out
}

func normalizeSignal(s string) string {
	switch strings.ToLower(strings.TrimSpace(s)) {
	case "", "auto":
		return "auto"
	case "trace", "traces":
		return "traces"
	case "metric", "metrics":
		return "metrics"
	case "log", "logs":
		return "logs"
	default:
		return strings.ToLower(strings.TrimSpace(s))
	}
}

func printStats(w io.Writer, st collector.Stats, in int) {
	fmt.Fprintf(w,
		"otlp-cli: records=%d received=%d exported=%d dropped=%d batches=%d flushed=%d\n",
		in, st.Received, st.Exported, st.Dropped(), st.Batches, st.Flushed)
}

// BatchSizeFlag parses a -batch-size value.
func BatchSizeFlag(v string) (int, error) {
	n, err := strconv.Atoi(v)
	if err != nil || n < 0 {
		return 0, fmt.Errorf("cli: -batch-size %q is not a non-negative integer", v)
	}
	return n, nil
}
