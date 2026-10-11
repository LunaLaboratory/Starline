# STATUS

State of this repository on 2026-10-12.

**Stage: prototype.** It builds, every test passes, and it does the job it was
scoped to do. It has not been run against a real codebase, it has never seen a
file with more than a few hundred lines, and it has no benchmark.

## Verified

| What | How |
| --- | --- |
| `go build ./...` | passes, no output |
| `go test ./...` | passes: 9 packages, 113 test functions, 163 passing cases |
| `go vet ./...` | clean |
| `gofmt -l .` | prints nothing |
| `go test ./... -cover` | 74% - 97% per package, 85% overall |
| CLI end to end | run by hand over `testdata/` and `examples/`, both output formats, exit codes 0/1/2 |

The tests cover the token stream, the parser (expressions, statements, spans,
errors, spans of multi-line nodes), the canonical printer, structural
equality, the walker, the pattern matcher (a table of 40 cases plus the
wildcard, metavariable, binding and containment rules), the YAML subset, the
rule loader and its validation, the glob matcher, the scan driver, the
reporters and the CLI.

## Not verified

- **Real code.** Every source the tests parse is a handful of lines written
  for the test. A real Python file of any size is the obvious next thing to
  run this over.
- **Performance.** Nothing is aimed at speed. The matcher copies a binding map
  on every metavariable, and the wildcard search is exponential in the number
  of wildcards in one pattern (two is fine, four is not). No benchmark exists.
- **Fuzzing.** No random source has ever been fed to the lexer or the parser.
- **Deep nesting.** The parser is recursive descent, so a pathologically
  nested expression will exhaust the stack rather than report an error.
- **Unicode.** Identifiers accept any byte above 0x7f, and string escapes
  decode `\u`/`\U`. There is no test with a non-ASCII identifier, and the
  columns are byte columns, not rune columns.
- **Concurrency.** The scanner is single goroutine by design; that is a choice,
  not a verified invariant.
- **Cross platform.** Written and run on Windows only. The glob matcher and
  the path handling normalise to `/`, and `filepath` does the rest, but nothing
  has been run on Linux or macOS.

## Known defects

None open at the time of writing. Three were fixed while completing the tool
and are recorded in `CHANGELOG.md`:

1. a build failure in the matcher, on the attribute name,
2. a nil binding set on a site that binds nothing,
3. sibling matches on one line being dropped as "contained".

## If you pick this up

Start with `SPEC.md` section 8 (the non-goals) and `README.md` (the limits). The
highest value first steps, in order: run it over a real Python tree and fix
whatever fails to parse, then a pathological nesting test, then a benchmark.
