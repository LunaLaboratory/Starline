# semgrepclean -- SPEC

This is the specification of what is implemented, what is deliberately left
out, and why the choices that are easy to argue with were made. Anything not
listed here is not implemented, and the tests do not claim it is.

## 1. Scope

| Layer | Package | What it does |
| --- | --- | --- |
| Tokenizer | `internal/lex` | line oriented lexer: names, numbers, strings, operators, NEWLINE/INDENT/DEDENT |
| Parser and AST | `internal/pyparse`, `internal/pyast` | recursive descent parser of the language subset, span carrying tree, canonical printer |
| Pattern language | `internal/pattern` | compiles a pattern, matches it, binds metavariables |
| Rule file | `internal/rule`, `internal/ruleyaml` | loads the YAML subset, validates a rule, compiles its pattern |
| Scan driver | `internal/scan` | walks targets, applies path filters, runs the rules |
| Reporters | `internal/report` | JSON and text output, deterministic order |
| CLI | `cmd/semgrepclean` | flags, exit codes, error messages |

Only the Go standard library is used. The module is `go 1.27`.

## 2. The language subset

Parsable and reported on:

- identifiers, including `$X` (a metavariable name in a pattern; a lexical
  error in code)
- numeric literals: `1`, `1.5`, `1_000`, `.5`, `1e-3`, `0x1f`, `0o17`, `0b101`
- string literals: `'x'`, `"x"`, `r"raw\n"`, `b"x"`, `f"ls {d}"`,
  triple quoted, implicit concatenation `'a' 'b'`
- calls with positional, `name=value`, `*args` and `**kwargs` arguments
- attribute access, subscripting, unary and binary operators, `and` / `or`,
  comparisons (`==`, `!=`, `<`, `>`, `<=`, `>=`, `in`, `not in`, `is`,
  `is not`), conditional expressions, `...`
- list, tuple, set, dict and parentheses displays
- statements: `def`, `class`, `return`, `pass`, `break`, `continue`, `raise`,
  `assert`, `del`, `import`, `from ... import`, `global`, `nonlocal`,
  assignment (chained, annotated, augmented), expression statements,
  `if`/`elif`/`else`, `for`/`else`, `while`/`else`, `try`/`except`/`else`/
  `finally`, `with`, `async def`, decorators, one-line bodies
- `#` comments, line continuation, `;` separated statements, blank lines,
  CRLF

Deliberately outside the subset:

- `lambda`, comprehensions and generator expressions, `yield`, `match`,
  walrus, positional-only or keyword-only parameter lists, `async for` and
  `async with` bodies, walrus targets, f-string interpolation, type
  parameter lists, global statements with unusual syntax
- every decorator expression is kept, but the decorated class carries its
  position only, not its decorators (see section 7)

A construct outside the subset is a parse error with a line and a column.
Nothing is silently skipped, because a half read file produces findings at
the wrong line.

## 3. Structural matching

A pattern is compiled from the same grammar as the scanned code, so a pattern
that the language cannot express cannot be written. Three things differ:

1. `$X` becomes a metavariable.
2. `...` becomes a wildcard.
3. A keyword argument keeps its name.

Everything else is a constraint that must be reproduced exactly. The rules,
in the order the matcher applies them:

- a **metavariable matches exactly one expression**, including a literal. The
  same name used twice in one pattern must describe structurally equal
  expressions. Equality ignores spans but not literals: `$X == 1` does not
  match `1 == 2`, and `$X + $X` does not match `1 + 2`.
- a **literal matches only an identical literal of the same kind**. A string
  pattern matches `'x'` and `"x"` but not `"1"`, and `1` does not match `1.0`.
  Implicit concatenation is one literal, so `"ab"` matches `'a' 'b'`.
- a **wildcard matches zero or more whole arguments** in a call. Outside an
  argument list it matches nothing, because `...` means "some arguments", not
  "anything".
- a **keyword argument pattern matches only the argument of the same name**,
  at the same position in the list. `f(shell=True)` does not match
  `f(a=1, shell=True)`, and a non-keyword pattern never matches a keyword
  argument.
- the **attribute name** of `$X.$Y` may be a metavariable, and it binds the
  name as an identifier, reported as its text. `...` is not an identifier, so
  there is no wildcard form of an attribute name.

### 3.1 Wildcard choice: shortest run, first success

`matchArgs` searches over how many arguments each wildcard consumes. Each
wildcard tries the **shortest** run first (zero arguments, then one, and so
on), and the first overall assignment that lets the rest of the pattern match
wins. The search is therefore deterministic and does not depend on map
iteration.

Examples:

| Pattern | Code | Result |
| --- | --- | --- |
| `f(..., x)` | `f(a, b, x)` | the wildcard takes `(a, b)` |
| `f(..., x)` | `f(x, x)` | the wildcard takes nothing, so `x` is the first argument |
| `f(y, ...)` | `f(y, a, b)` | the wildcard takes `(a, b)` |
| `f($A, ..., $B)` | `f(1, 2, 3)` | `$A=1`, `$B=3` |
| `f(..., $X, ...)` | `f(a, 1, b)` | `$X=a` -- the first wildcard takes nothing |

The last row is the consequence worth stating plainly: a wildcard between two
metavariables is resolved from the left, so the metavariable next to it gets
the earliest argument that still works. A rule that needs a specific argument
should not hide it behind two wildcards.

A wildcard consumes keyword arguments as whole arguments, so `f(..., a=1)`
matches `f(x, a=1)` and `f(x, y=2, a=1)` alike; what it never does is split
inside one argument, because an argument is the unit the wildcard takes.

### 3.2 Where patterns are tried

An expression pattern is tried against every expression in the file, a
statement pattern (`x = $Y`, `return $X`) against every statement. That is
what makes `eval(...)` report the call inside `return eval(request)` and
inside `x = eval(request)`.

A match that sits inside another match is not reported on its own: the
enclosing match already covers that code, and reporting both would count one
piece of code twice. "Inside" is decided **on the tree**, not on the line
numbers, so `f(1) + f(2)` reports two findings on one line while
`f(f(1))` reports only the outer one.

The order of the sites is the order they were found in, sorted by the first
line and then by the last. Bindings are listed in the order the pattern spells
them, so `f($A, $B, $C)` reports A, B, C.

## 4. The rule file

A rule file is a mapping with one key, `rules`, holding a sequence of
mappings. Each rule takes exactly:

| Field | Required | Notes |
| --- | --- | --- |
| `id` | yes | unique in the file |
| `pattern` | yes | one statement of the pattern language |
| `message` | yes | the text a report shows |
| `severity` | no, default `ERROR` | `INFO`, `WARNING` or `ERROR` |
| `languages` | yes | one or more entries, all `python` |
| `paths` | no | `include` and `exclude` sequences of globs |

Anything else -- an unknown field, a rule that is not a mapping, a severity
that is not one of the three, a language other than `python`, a `pattern` that
does not compile -- is an error that names the file, the line and the rule.
Duplicate ids in one file are an error too.

### 4.1 The YAML subset

`internal/ruleyaml` implements the subset the rule file needs: a block
mapping, a block sequence, `- key: value` items, flow sequences `[a, b]`,
quoted and plain scalars, literal block scalars `|` `|-` `|+`, and comments.
Not supported, and refused with a position: anchors and aliases, tags,
multiple documents, flow mappings, the folded `>` block scalar, and a tab in
the indentation.

This is the one part of the tool that is a deliberate reimplementation of a
general purpose format, so it is also the part most likely to surprise
someone who writes full YAML at it. The narrow subset is on purpose: a rule
file that is silently half read is worse than one that is refused.

### 4.2 Path globs

A glob is matched against the path relative to the scanned target, with the
separators normalised to `/`:

| Pattern | Matches |
| --- | --- |
| `*.py` | the last element of any path (`src/a.py`, `a.py`) |
| `src/*.py` | one directory deep |
| `src/**` | everything under `src`, any depth |
| `src/**/test.py` | `test.py` at any depth under `src` |
| `/src/a.py` | anchored at the root of the scanned tree |
| `src/` | the directory and everything under it |
| `[abc].py` | `a.py`, `b.py`, `c.py` |

`*` and `?` do not cross a slash; `**` does. `exclude` wins over `include`,
and a rule with no `include` accepts everything.

## 5. The scan

- A directory target is walked recursively; only `.py` files are read, and
  the paths of the files under it are reported relative to it. An explicitly
  named file is read whatever its name.
- `--include` and `--exclude` filter the walk; a rule's `paths` filters which
  rules apply to which file.
- A file that does not lex or parse is reported as an error and skipped. The
  parser stops at the first error, so there is no partial tree to match
  against.
- The result is sorted by path, then by the first line, then by the last
  line, then by rule id, so that two runs over the same tree produce the same
  bytes.

## 6. The reporters

JSON is the contract:

```json
{
  "results": [
    {
      "rule_id": "avoid-eval",
      "severity": "ERROR",
      "path": "app.py",
      "start_line": 17,
      "end_line": 17,
      "message": "avoid eval on untrusted input",
      "snippet": "return eval(request)",
      "metavariables": [{"name": "X", "value": "request", "line": 17}]
    }
  ],
  "errors": [{"kind": "parse", "path": "bad.py", "message": "line 3: ..."}]
}
```

`metavariables` is always a list, never null. `errors` is always present.

Text output is `path:line: message [rule]`, then the matched snippet and the
bindings indented under it. There is no colour and no summary that hides a
finding.

## 7. Design decisions

- **Positions are on every node.** A finding is a line range, and the
  containment check is on the tree, so a node has to know where it was
  written. `Col` is a byte column, because the console is cp932 and a byte
  count is the only one every terminal agrees on.
- **Parse errors stop the parse.** Recovery would have to guess what a broken
  file meant, and a guess reported as a finding is worse than no finding.
- **Span printing is canonical and ASCII.** The canonical text of an
  expression is used as the identity of a metavariable value, so it escapes
  everything outside printable ASCII rather than emitting a byte that will not
  survive the console.
- **A decorated class keeps its position, not its decorators.** A decorator is
  a name applied at class creation, and the pattern language has no statement
  form that would express it, so the position is kept and the decorator list
  is dropped. A `def` does keep its decorators.
- **Bindings are immutable from the outside.** Extending a binding set copies
  it, so a failed branch of the search cannot leave a half-built binding
  behind.
- **Wildcard search is shortest-first.** See section 3.1: it is the choice that makes
  the result independent of iteration order, and it is the one that surprises
  people least, because "the pattern matched the smallest run that works" is
  what a reader expects from reading the pattern left to right.

## 8. Non-goals

These are not implemented and are not planned for this tool:

- taint and dataflow analysis, interfile analysis, constant propagation
- the other pattern operators of the upstream DSL: `patterns`, `pattern-either`,
  `pattern-not`, `pattern-inside`, `pattern-regex`, and every `metavariable-*`
  constraint
- autofix, SARIF or any other output format
- `nosemgrep` suppression comments, `.semgrepignore` files, a target size
  limit (`--max-file-size` is a size limit, not an ignore system)
- other languages, and any language that is not the Python subset above
- parallelism: one goroutine scans one tree, and the order of the result does
  not depend on it

## 9. Licensing

The upstream project this tool was inspired by (semgrep/semgrep) is LGPL-2.1.
Nothing here was derived from it: the input was the public documentation -- the
rule schema, the output schema and the published behaviour -- and no upstream
source, text or binary is used or linked. This repository is therefore an
independent implementation, Apache-2.0, and the copyleft of the upstream
license does not reach code that never derived from it.

See `LICENSE` for the full text and `README.md` for the short version.
