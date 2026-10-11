# semgrepclean

A small structural scanner for a Python-like source subset, with a pattern
language, a rule file loader and a JSON / text report. Standalone Go, standard
library only, no network access, no external binaries.

It is a clean-room reimplementation of the parts of the Semgrep pipeline that
are worth owning: a grammar, a matcher, a rule loader and a reporter. It is
not Semgrep, it does not aim to be compatible with it, and it is far smaller.

## Licensing

The upstream project this tool was inspired by, [semgrep/semgrep](https://github.com/semgrep/semgrep),
is licensed under **LGPL-2.1**. Nothing in this repository was derived from it.
The only inputs were public documentation -- the published rule schema, the
published output schema and the documented behaviour -- and no upstream source
code, text or binary is used, linked or embedded. Everything here, including
the tests, the grammar, the matcher, the YAML subset parser and the
documentation, is original work.

This repository is therefore licensed **Apache-2.0** (see `LICENSE`), which is
a permissive license: the copyleft of the upstream project does not reach code
that never derived from it, so this code can be embedded in a product without
a source-disclosure obligation. See `SPEC.md` section 9 for the full statement.

## Build

```sh
go build ./...      # must pass with no output
go test ./...       # must pass
go build -o bin/semgrepclean ./cmd/semgrepclean
```

Requires Go 1.27 or newer. There is no code generation, no CGO and no build
tag; `go vet ./...` is clean.

## Use

```sh
# Scan one file, human readable output.
semgrepclean --text --rules rules.yaml src/app.py

# Scan a directory, JSON output (the default).
semgrepclean --rules rules.yaml src/

# Several rule files, and command line path filters.
semgrepclean --rules a.yaml --rules b.yaml --include '**/*.py' --exclude '**/test_*.py' src/
```

Flags:

| Flag | Meaning |
| --- | --- |
| `--rules FILE` | a rule file; repeatable, at least one is required |
| `--include GLOB` | only scan paths that match; repeatable |
| `--exclude GLOB` | skip paths that match; repeatable, wins over `--include` |
| `--text` | text output instead of JSON |
| `--max-file-size N` | skip files larger than N bytes |
| `--version` | print the version |
| `--help` | print the usage |

The targets default to `.`. A directory is walked recursively and only `.py`
files are read; an explicitly named file is read whatever its name. The
report of a directory target is relative to that directory.

Exit codes: **0** nothing to report, **1** at least one finding, **2** nothing
was found and something failed, so the run cannot be read as clean (a rule
file that would not load, a target that could not be read, a source file that
would not parse).

## Writing a rule

```yaml
rules:
  - id: avoid-eval
    message: eval on data a caller controls runs whatever they send
    severity: ERROR
    languages:
      - python
    pattern: |
      eval($X)
```

The fields are `id`, `pattern`, `message`, `severity`, `languages` and `paths`.
Anything else is refused with the file, the line and the rule named.

A pattern is written in the same lexical rules as the code it scans, so the
same parser reads both. Three spellings are pattern only:

| Spelling | Meaning |
| --- | --- |
| `$X` | a metavariable: one expression, bound and reported |
| `...` | zero or more whole arguments of a call |
| `name=value` | a keyword argument, matched by name |

```yaml
rules:
  - id: shell-call
    message: a shell string built from a variable is an injection risk
    severity: ERROR
    languages: [python]
    paths:
      exclude:
        - "**/generated/**"
    pattern: |
      subprocess.call($CMD, shell=True)
```

The matcher is structural, never textual: `"ab"` matches `'a' 'b'`,
`1` does not match `1.0`, and `$X` used twice must match the same expression
twice. `SPEC.md` section 3 documents exactly how, including how a wildcard chooses
which arguments it takes.

## Working on it

```sh
go test ./...           # everything
go test ./... -cover    # with the coverage of each package
gofmt -l .              # must print nothing
```

The layout is one package per layer, and the direction of the imports is one
way: `lex` <- `pyast` <- `pyparse` <- `pattern` <- `rule` <- `scan` <-
`report`, with `cmd/semgrepclean` on top. Nothing in `internal/` imports
`report`, and only `scan` touches the file system.

| Path | Contents |
| --- | --- |
| `internal/lex` | the tokenizer |
| `internal/pyast` | the tree, the canonical printer, structural equality, the walker |
| `internal/pyparse` | the parser |
| `internal/pattern` | the pattern compiler and the matcher |
| `internal/ruleyaml` | the YAML subset the rule file needs |
| `internal/rule` | the rule model, the loader and the validator |
| `internal/scan` | the target walk, the path filters, the driver |
| `internal/report` | JSON and text |
| `cmd/semgrepclean` | the CLI |
| `examples/` | a runnable example, with a rule file that is refused on purpose |
| `testdata/` | the files the tests scan |

## Limitations

This is a prototype, deliberately. The known limits, in the order they are
likely to matter:

1. One language subset, the one in `SPEC.md` section 2. `lambda`, comprehensions and
   `yield` are not in it, and a file that uses them does not parse.
2. One `pattern` per rule. No `pattern-either` and no `pattern-not`, so a rule
   that needs a second condition cannot express it.
3. No taint or dataflow analysis. A match is structural; nothing is followed.
4. No autofix, and no other output format than JSON and text.
5. No suppression comments and no ignore file; the only filters are `paths`
   and the command line globs.
6. No parallelism, and no target size limit beyond `--max-file-size`.
7. The YAML subset is narrow on purpose (section 4.1 of the spec). Anchors, tags, flow
   mappings and the folded `>` scalar are refused.

`STATUS.md` records what has been verified and what has not.
