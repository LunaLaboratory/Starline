// Module prometheusclean is a clean-room reimplementation of a small subset of
// the Prometheus time-series engine: sorted label sets, label matchers, an
// inverted in-memory index, a Gorilla-style XOR chunk codec (delta-of-delta
// timestamps), a write-ahead-log lite with truncated-tail recovery, a mini
// PromQL parser and evaluator, and a scrape loop against a text-format target.
//
// Only the Go standard library is used. See README.md and SPEC.md.
module lunalabs.dev/oss5/prometheusclean

go 1.27
