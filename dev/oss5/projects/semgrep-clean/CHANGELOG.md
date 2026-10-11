# CHANGELOG

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
This project is pre-1.0, so the version is a date and there is no stability
promise.

## [0.1.0] - 2026-10-12

First complete build of the tool: build green, tests green, documented.

### Fixed

- **Build failure** in `internal/pattern`. `Attr` carries its attribute name as
  a pattern node (so that `$X.$Y` can bind it), and the matcher compared it
  against the plain string of the tree, which does not compile. The name is now
  matched by a helper that compares an `Ident` and binds a `MetaVar` as a
  synthetic identifier. Reported as
  `invalid operation: n.Attr != p.Attr (mismatched types string and Node)`.
- **A site that binds nothing carried a nil binding set**, so
  `Site.Bindings` could not be read unconditionally. `Find` now starts every
  match from an empty, non-nil set.
- **Sibling matches on one line were dropped.** The containment filter decided
  "inside" by comparing line spans, so `f(1) + f(2)` reported one finding
  where two calls exist on the same line. Containment is now decided on the
  tree: a match found while walking the subtree of a reported match is skipped,
  and two matches that merely share a span are both kept. This also fixes
  `f(f(1))`, which reports only the outer call as before.

### Changed

- **Binding order for an attribute metavariable.** `$X.$Y` binds the receiver
  before the name, so the order the bindings come out in is the order the
  pattern spells them, the same rule the argument list already followed.
- **Path globs are matched against the path relative to the scanned target**,
  not against the absolute path of the file. `--exclude 'b/**'` now does what
  it says, and a report of a directory is relative to that directory.
- **`metavariables` in the JSON is always a list**, never null.
- **Exit codes are format independent.** `0` nothing to report, `1` at least
  one finding, `2` nothing was found and something failed. The previous rule
  returned 2 only in text mode.

### Added

- `internal/ruleyaml`: the YAML subset the rule file needs -- block mappings,
  block sequences, `- key: value` items, flow sequences, quoted and plain
  scalars, `|` / `|-` / `|+` literal block scalars, comments. Anchors, aliases,
  tags, flow mappings and the folded `>` scalar are refused with a position.
- `internal/rule`: the rule model, the loader and the validator. Unknown
  fields, a missing field, an unknown severity, a non-`python` language and a
  duplicate `id` are all refused, and every message names the file, the line
  and the rule.
- `internal/scan`: the target walk, `.py` selection, the `--include` / 
  `--exclude` and per-rule `paths` filters, `--max-file-size`, and the parse
  error report.
- `internal/report`: the JSON and text reporters, with a deterministic sort by
  path, then start line, then end line, then rule id.
- `cmd/semgrepclean`: the CLI.
- `examples/`: a runnable rule file and target, plus a rule file that the
  loader refuses on purpose, to show the error messages.
- `testdata/`: the rule file, source, broken source and invalid rule file the
  tests scan.
- `README.md`, `SPEC.md`, `STATUS.md`, `CHANGELOG.md`.
- `LICENSE`: the Apache-2.0 text, with a preamble that states plainly that the
  upstream project this tool was inspired by is LGPL-2.1 and that nothing here
  was derived from it.

### Tests

New: the YAML subset, the rule loader and its validation, the glob matcher, the
scan driver, the reporters, the CLI, and the `pyast` package (the printer, the
structural equality and the walker had no tests at all).

Corrected in `internal/pattern`: four table cases expected behaviour that
contradicted the documented matcher rules. A metavariable matches exactly one
expression, a literal included, so `subprocess.call($CMD)` matches
`subprocess.call("ls")` and `"ls " + $D` matches `"ls " + "x"`; the sites are
now expected with the binding they actually produce. A `return` that holds a
match is a site, which `TestFindInsideEveryStatementForm` missed. The
corrections are listed here because a changed expectation is a behaviour claim
and deserves a line, not because the tests were wrong to exist.