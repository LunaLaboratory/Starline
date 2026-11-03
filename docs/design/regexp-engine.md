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
