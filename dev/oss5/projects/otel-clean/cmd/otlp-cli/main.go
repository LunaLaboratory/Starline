// Command otlp-cli reads one OTLP/JSON payload from standard input, pushes it
// through a collector pipeline and writes the result to standard output.
//
// See package github.com/example/otel-clean/internal/cli for the program it
// runs, and README.md for examples.
package main

import (
	"flag"
	"fmt"
	"os"

	"github.com/example/otel-clean/internal/cli"
)

func main() {
	var opts cli.Options
	flag.StringVar(&opts.Signal, "signal", "auto",
		"payload envelope: auto, traces, metrics or logs")
	flag.IntVar(&opts.BatchSize, "batch-size", cli.DefaultBatchSize,
		"record count that makes the batch processor emit (0 = pass-through)")
	flag.DurationVar(&opts.BatchTimeout, "batch-timeout", 0,
		"maximum age of a buffered record before it is emitted (0 = disabled)")
	flag.IntVar(&opts.Chunk, "chunk", 0,
		"records per batch fed into the pipeline (0 = default)")
	flag.StringVar(&opts.Indent, "indent", "",
		"pretty print with this unit (empty = compact)")
	flag.BoolVar(&opts.Stats, "stats", false, "print a pipeline summary to stderr")
	flag.Parse()

	if err := cli.Run(opts, os.Stdin, os.Stdout, os.Stderr); err != nil {
		fmt.Fprintf(os.Stderr, "otlp-cli: %v\n", err)
		os.Exit(1)
	}
}
