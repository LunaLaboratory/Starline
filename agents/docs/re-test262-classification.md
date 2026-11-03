# Test262 RegExp Failure Classification (Agent D)

Scope: classification of Test262 cases covering `RegExp` and regular-expression
literals. No engine source (`vm.rs`/`compiler.rs`/`gc.rs`/`parser.rs`) was
modified. This document is docs-only.

## 1. Background

Bang! has **no RegExp support at all** today: no `RegExp` value/heap cell, no
regex literals in the parser, no `RegExp` prototype, and no RegExp-aware
`String` methods. Consequently every Test262 case that exercises RegExp is
expected to fail (or be skipped) until the RegExp milestones (M1-M6 in
`re0-regexp-design.md` / `re-regexp-vm-design.md`) are implemented.

The current Test262 runner invocation in this repository does **not** include
the RegExp directories (`test/built-ins/RegExp`, `test/language/literals/regexp`,
`test/language/expressions/regular-expression-literal`), so the 103 failures
recorded in `agents/docs/es2022-audit.md` contain **zero** RegExp cases. This
document is the predictive classification for when those directories are added.

## 2. Test262 RegExp test locations

| Path | What it covers |
|---|---|
| `test/built-ins/RegExp/` | `RegExp` constructor, prototype methods, properties, subclasses |
| `test/built-ins/RegExp/prototype/` | `exec`, `test`, `toString`, `compile`, getters |
| `test/built-ins/RegExp/prototype/Symbol.match` | `@@match` |
| `test/built-ins/RegExp/prototype/Symbol.matchAll` | `@@matchAll` |
| `test/built-ins/RegExp/prototype/Symbol.replace` | `@@replace` |
| `test/built-ins/RegExp/prototype/Symbol.search` | `@@search` |
| `test/built-ins/RegExp/prototype/Symbol.split` | `@@split` |
| `test/language/literals/regexp/` | regex literal syntax, flags, errors |
| `test/language/expressions/regular-expression-literal/` | literal evaluation |
| `test/built-ins/String/prototype/*` (RegExp args) | `match`, `matchAll`, `replace`, `replaceAll`, `search`, `split` |

## 3. Classification by feature

All categories below are **unimplemented** in Bang! and would fail.

### A. Basic construction & literal parsing

- Regex literals `/.../flags` and their termination/escape rules.
- `new RegExp(pattern, flags)` and call form.
- `RegExp(pattern)` coercion from string / another RegExp.
- Flag validation (`g`, `i`, `m`, `s`, `u`, `v`, `y`, `d`) and duplicate-flag
  rejection.
- Invalid pattern -> `SyntaxError`.

### B. Basic matching

- `RegExp.prototype.exec` (match text, `index`, `input`).
- `RegExp.prototype.test` (boolean + `lastIndex` updates).
- Non-global (no `g`/`y`): matching starts at 0, `lastIndex` reset to 0.
- No match returns `null`.

### C. Capture groups

- Numbered capture groups `$1..` in result array.
- Nested groups.
- Non-participating groups -> `undefined`.
- `exec` result array length = number of groups + 1.

### D. Named capture groups

- `(?<name>...)` syntax.
- `result.groups` object.
- `\k<name>` backreferences (engine-dependent).
- Duplicate named groups across alternatives (ES allows).

### E. Flags

- `g` (global): successive `exec`/`test`, `lastIndex` advancement, reset on failure.
- `i` (ignoreCase): case-insensitive matching.
- `m` (multiline): `^`/`$` line anchors.
- `s` (dotAll): `.` matches newlines.
- `u` (unicode): code-point semantics, Unicode property escapes.
- `v` (unicodeSets): set notation, string literals, properties of strings.
- `y` (sticky): match must start exactly at `lastIndex`.
- Zero-length match advancement rules for `g` iteration.

### F. Unicode

- Surrogate-pair handling (with/without `u`).
- `\p{...}` / `\P{...}` property escapes.
- Case folding under `i` + `u`.
- Astral code points.

### G. Lookaround

- Lookahead `(?=...)`, `(?!...)`.
- Lookbehind `(?<=...)`, `(?<!...)`.
- (Rust `regex` does not support these; `regress` recommended.)

### H. Backreferences

- Numeric backreferences `\1`, `\2`, ...
- Named backreferences `\k<name>`.
- Forward references.

### I. Quantifiers & alternation

- Greedy / lazy / possessive (where applicable) quantifiers.
- Alternation `|`, grouping `(...)`, non-capturing `(?:...)`.
- Anchors `^`, `$`, `\b`, `\B`.

### J. Object/prototype surface

- `source`, `flags`, `global`, `ignoreCase`, `multiline`, `dotAll`, `unicode`,
  `unicodeSets`, `sticky`, `hasIndices`, `lastIndex` getters.
- `toString()` -> `"/source/flags"`.
- `compile()`.
- `Symbol.match`, `Symbol.matchAll`, `Symbol.replace`, `Symbol.search`,
  `Symbol.split`.
- `RegExp.prototype[Symbol.species]` and subclassing.

### K. String integration

- `String.prototype.match`, `matchAll`, `replace`, `replaceAll`, `search`, `split`
  with RegExp arguments.
- Replacement template special tokens (`$&`, `` $` ``, `$'`, `$$`, `$<name>`).

## 4. ES2022-specific: `/d` flag (match indices)

The `d` flag ("hasIndices") is ES2022. It is currently **unimplemented** and is
listed as unimplemented in `agents/docs/es2022-audit.md`.

Test262 coverage for `d`:

- `test/built-ins/RegExp/prototype/` cases with `flags` including `d`.
- `exec` result gains an `indices` property when `d` is set.
- `indices` is an array of `[start, end]` pairs for the full match and each
  capture group.
- Non-participating groups yield `undefined` in `indices`.
- Named groups also populate `indices.groups`.
- `String.prototype.matchAll` results include `indices` when the RegExp has `d`.
- ES2022 audit marks `RegExp match indices (d flag)` as Unimplemented (RegExp
  engine not implemented).

Classification: **all `d`-flag Test262 cases fail** (subset of category A/B/C/D
above, gated on the `d` flag). They additionally require capture-offset tracking
in the backend, which `regress`/Rust `regex` can provide but which must be wired
into the result array construction.

## 5. Estimated impact when RegExp dirs are added

- Total RegExp-related Test262 files: not run in this environment (no test262
  checkout accessible). Based on Test262 structure, roughly several hundred files
  under `built-ins/RegExp` plus literal/expression tests.
- Expected outcome: **100% failure** until M1-M6 are delivered; `d`-flag subset
  additionally blocked on match-index tracking.
- Recommended backend: `regress` (per `re0-regexp-design.md`) for full
  ES2018+ coverage including backreferences/lookaround/`u`/`v`.

## 6. Notes

- No engine source was modified; this is a classification document only.
- Boundary/regression tests for RegExp are not yet added; first pass should add
  tests under `dev/bang-runtime/tests/local/` as milestones land.
- Strict-mode interaction: RegExp literals in strict code are unaffected
  (RegExp has no strict-specific early errors beyond general syntax).
