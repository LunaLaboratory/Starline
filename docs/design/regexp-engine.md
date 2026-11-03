# RegExp Engine Design

## 1. Engine Selection (RE-0)

Recommended: **Hybrid approach** — `regress` core + Unicode property expansion + v-mode set handling.

- Rust `regex` crate: high performance but lacks backreferences, lookahead/lookbehind, ES-specific semantics.
- `regress`: ES-focused Rust engine, supports backrefs/lookaround, but lacks `\p{}`/`\P{}` property escapes (conformance blocker for ES2018).
- `fancy-regex`: gives `\p{}` via regex crate, but Oniguruma/Rust syntax (not ES).
- Custom engine: full control but 40-60 days effort.
- **Hybrid**: regress core + property escape expansion pass + v-mode set handling. Estimated 19-28 days.

## 2. ECMAScript RegExp Syntax (RE-1)

- Parser: oxc already parses RegExp literals with `RegExpFlags` (includes `D = 1 << 6` for /d).
- Need: `.with_options(parse_regular_expression = true)` in Parser::new.
- Need: `Expression::RegExpLiteral` arm in `convert_expr`.
- Pattern AST: mirror `oxc_regular_expression::ast` (Pattern, Disjunction, Alternative, Term, etc.).
- Error handling: oxc diagnostics → early SyntaxError for literals.

## 3. RegExp Object / VM Integration (RE-2..RE-4)

- RegExp as heap cell (`Cell::RegExp`) with pattern, flags, lastIndex.
- Built-in object: constructor, exec, test, toString, flags getters (global, ignoreCase, multiline, dotAll, unicode, sticky, hasIndices).
- `exec` returns match array with groups, index, input, indices (if /d).
- `test` calls exec and returns boolean.
- `lastIndex` handling for global/sticky flags.

## 4. Matching Core (RE-2)

- Use `regress` as matching backend.
- Capture group positions: regress provides capture offsets.
- Named capture groups: map names to indices.
- Backreferences: regress supports.
- Lookahead/lookbehind: regress supports.
- Unicode: handle via `u`/`v` flags and property escapes (expansion pass).

## 5. ES2022 Match Indices (RE-6)

- `/d` flag sets `hasIndices = true`.
- `match.indices` is array of [start, end] pairs (or undefined for unmatched).
- `match.indices.groups` is object with named group indices.
- Requires capture position tracking in the engine (regress provides this).

## 6. Implementation Order

1. RE-0: Engine selection (this doc) ✅
2. RE-1: Parser conversion (RegExpLiteral → Expr::RegExp)
3. RE-2: VM RegExp object + exec/test
4. RE-3: Capture groups + named groups
5. RE-4: RegExp prototype + flags
6. RE-5: Unicode / lookaround / backrefs compatibility
7. RE-6: /d flag + match indices
8. RE-7: Test262 conformance

## 7. Test262 RegExp Classification

- Total RegExp test files: ~hundreds under `built-ins/RegExp` and `language/literals/regexp`.
- Features tested: construction, matching, capture groups, named groups, flags, unicode, lookaround, backreferences, quantifiers, prototype surface, String integration (match/replace/split/search).
- ES2022 /d subset: match.indices, indices.groups, hasIndices.
- Currently 0 RegExp failures in recorded suite (RegExp dirs not included in runner).

## 8. Dependencies

- `regress` crate (add to Cargo.toml).
- `oxc_regular_expression` for AST (already available via oxc).
- No changes to existing VM architecture needed beyond new Value variant and builtins.


## Revision: Design Corrections (2026/11/03)

### 1. UTF-16 / UCS-2 and Match Range Conversion

JavaScript strings are UTF-16 code units. Rust's `regress` operates on UTF-8 bytes or UTF-16 code units (via `utf16` feature). Match ranges from regress must be converted to UTF-16 code unit offsets for JavaScript (used in `match.index`, `match.indices`).

Rules:
- `regress` with `utf16` feature provides UTF-16-based matching.
- Match start/end are UTF-16 code unit offsets (not byte offsets, not code points).
- For surrogate pairs, a single code point may span 2 code units; match ranges are in code units.
- `lastIndex` is in UTF-16 code units.
- String.prototype methods (match, replace, split, search) must convert between Rust string indices and UTF-16 code unit indices.

### 2. Compiled Pattern vs RegExp Object Separation

- `CompiledRegExp`: immutable data (pattern, flags, compiled regress regex). Shared/cached. Stored in `Cell::RegExp` or a separate cache.
- `RegExp Object`: JS object with `lastIndex` (mutable), reference to `CompiledRegExp`. Each `new RegExp()` or literal evaluation creates a new object.
- `RegExp` literal evaluation: creates new RegExp object each time (spec: each literal evaluation creates new object).
- `lastIndex` is a property of the object, not the compiled pattern.

### 3. lastIndex in RE-2

`lastIndex` must be implemented in RE-2 because:
- `exec()` reads and updates `lastIndex` for global/sticky flags.
- `test()` calls `exec()` and is affected by `lastIndex`.
- Without `lastIndex`, `g`/`y` flags cannot work.

Implementation: RegExp object stores `lastIndex: usize` (UTF-16 code units). `exec`:
- If not global/sticky: reset lastIndex to 0 before matching.
- If global/sticky: start matching at lastIndex.
- On match: set lastIndex to end of match.
- On no match: set lastIndex to 0.

### 4. Backtracking Execution Limit

`regress` uses backtracking (no linear-time guarantee). Design:
- Add a step counter / budget to the matching process.
- VM-level timeout: if matching exceeds N steps, throw (or abort).
- Integration with VM's execution limit (if any).
- Interface: `CompiledRegExp::exec(input, start, budget) -> Result<Match, Error>`.

### 5. Flag Management

Flags: d, g, i, m, s, u, v, y.
- Duplicate flags: SyntaxError.
- `u` and `v` are mutually exclusive: SyntaxError if both.
- Invalid flag character: SyntaxError.
- Both literal and constructor must validate flags.

### 6. String.prototype Integration (future)

- `String.prototype.match`, `matchAll`, `replace`, `replaceAll`, `search`, `split`.
- `Symbol.match`, `Symbol.matchAll`, `Symbol.replace`, `Symbol.search`, `Symbol.split`.
- Deferred to RE-7 or later; design interface now.

### 7. Error Handling

- Parser (literal): SyntaxError (early, at parse time).
- Constructor (runtime): SyntaxError (thrown, catchable).
- Invalid flags: SyntaxError.
- Invalid unicode: SyntaxError (for u/v flags).
