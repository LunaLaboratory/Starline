// Module semgrepclean is a clean-room reimplementation of a small, well
// defined subset of the Semgrep pipeline: a tokenizer and parser for a
// Python-like language, a pattern language with metavariables and
// wildcards, a structural matching engine, a YAML-subset rule loader, a
// file/directory scan driver with include/exclude path filters, a small
// one-step taint propagation layer, and JSON / text reporters.
//
// Only the Go standard library is used. See README.md and SPEC.md.
module lunalabs.dev/oss5/semgrepclean

go 1.27
