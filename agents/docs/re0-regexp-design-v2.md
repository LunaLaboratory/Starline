# RegExp Engine Design v2 (Bang! Runtime) — RE-0 Re-evaluation

- Author: re0 (v2)
- Worktree: fix-function-hoisting
- Status: design only (no engine source changes)
- Supersedes: `agents/docs/re0-regexp-design.md` (v1)
- Related: `agents/docs/re-regexp-ast-design.md` (Pattern AST / parser slice)

## 1. Goal

Add ECMAScript `RegExp` support to the Bang! runtime. Today the engine has no
`RegExp` value, no regex literals, and no `RegExp`-aware `String` methods.
Test262 RegExp cases are therefore skipped/failing. This document re-evaluates
candidate backends after checking current crate capabilities (regress 0.12.0,
fancy-regex, Rust `regex`) and ECMAScript-specific semantics, then recommends an
integration approach.

## 2. Summary / Recommendation

- Rust `regex` alone remains **insufficient**: no backreferences, no lookaround,
  and no ES flag/escape/replacement semantics. It is still the right tool for a
  fast, ReDoS-safe *fast path* only.
- `regress` remains the **best single matcher** for ES backref/lookaround syntax,
  named groups, `u`/`v` flags, and backtracking semantics, but it has a newly
  confirmed gap: **Unicode property escapes (`\p{...}`/`\P{...}`) and named
  character classes are NOT implemented** (regress 0.12.0 docs). ES2018 requires
  `\p{...}`, so regress alone is not conformance-complete.
- `fancy-regex` (regex crate + backtracking fallback) gives both backrefs/
  lookaround **and** `\p{}` via the regex crate, but its syntax target is
  Oniguruma/Rust-regex, not ECMAScript; it lacks `v`-flag set notation and
  ES-specific escape rules, so a translation layer would be required.
- A **from-scratch engine** is the only way to guarantee full ES conformance
  (including `\p{}`, `v` set operations, Annex B escapes, surrogate handling)
  but costs the most.
- **Recommended approach (v2): Hybrid "regress core + property-escape expansion
  + v-mode set handling"**, with a documented fallback to a custom engine if
  conformance testing shows the shim is insufficient. Concretely:
  1. Use `regress` as the single backtracking matcher for patterns that do not
     need `\p{}`/`\P{}` or `v`-mode set operations (covers the majority of
     Test262 cases and all backref/lookaround cases).
  2. Add a compile-time **Unicode property expansion pass**: rewrite
     `\p{...}`/`\P{...}` into explicit code-point ranges/alternations using a
     Unicode data crate (e.g. `unicode-properties` / tables generated from UCD),
     then feed the expanded pattern to regress. Cache expansions.
  3. Implement `v`-flag set notation (intersection/subtraction, string
     properties) as a higher-level preprocessor over the AST before expansion,
     or, if too complex, route `v`-mode patterns with set operations to a
     custom matcher.
  4. Keep an optional fast path using Rust `regex` for patterns with no
     backrefs/lookaround **and** no `\p{}` (defer until profiling).
  5. ReDoS mitigation is mandatory: pattern size/capture limits, cached
     compiled objects, and (optionally) match timeouts.

## 3. Candidate Backends

| Backend | ES syntax | Backrefs/lookaround | `\p{}` props | `v` set ops | Unicode | ReDoS safety | Notes |
|---|---|---|---|---|---|---|---|
| Rust `regex` | High (partial) | No | Yes (large subset) | Partial | Yes | Yes (linear) | Fast; missing required ES features |
| `fancy-regex` | Medium-High | Yes (backtracking fallback) | Yes (via regex) | No | Yes | Mixed | Oniguruma/Rust syntax, not ES; translation needed |
| `regress` 0.12.0 | ES2018+ (`u`/`v`) | Yes | **No** | Claims `v`, but no `\p{}` | Yes (code points) | No (backtracking) | Best fit for JS engine; property gap |
| Custom engine | Full control | Yes | Full control | Full control | Full control | Configurable | Highest effort/risk |

## 4. ECMAScript Compatibility Evaluation

### 4.1 Backreferences (`\1`, `\k<name>`)

- Rust `regex`: **No** (not supported by design).
- `fancy-regex`: Yes.
- `regress`: Yes (including named backrefs).
- Custom: Yes.
- Bang! action: none beyond backend; ensure duplicate named groups across
  alternatives are allowed (regress allows).

### 4.2 Lookahead / lookbehind (`(?=)`, `(?!)`, `(?<=)`, `(?<!)`)

- Rust `regex`: No.
- `fancy-regex`: Yes (variable-length lookbehind via feature).
- `regress`: Yes (arbitrary/variable-width lookbehind).
- Custom: Yes.
- Bang! action: none; regress covers ES semantics including capture groups
  inside lookbehind.

### 4.3 Named groups (`(?<name>...)`, `\k<name>`)

- Rust `regex`: Yes (`(?<name>...)`, `(?P<name>...)`).
- `fancy-regex`: Yes.
- `regress`: Yes (`named_group`/`named_groups` APIs).
- Custom: Yes.
- Bang! action: map regress `Match::named_group` to JS capture array and
  `groups` object; handle unmatched groups (`undefined`).

### 4.4 Unicode

- Code points / surrogate handling:
  - regress assumes UTF-8 input and `u` flag semantics; non-`u` UCS-2
    semantics are not natively expressible. Bang! must convert `Value::Str`
    (UTF-8/UTF-16?) at builtin boundaries and, for non-`u` mode, emulate
    UCS-2-ish behavior or restrict (document deviation).
  - Rust `regex`: Unicode by default; good `\p{}` subset.
- Property escapes `\p{...}`/`\P{...}`:
  - Rust `regex`: Yes (large subset, but not exact ES property set).
  - `fancy-regex`: Yes (inherited).
  - `regress`: **No** (explicitly unimplemented in 0.12.0).
  - Custom: Yes (full UCD).
  - **This is the key gap driving v2.**
- `u` vs `v` flags:
  - regress claims `v` support, but without `\p{}` and set notation the
    `v`-mode value is limited. Bang! must validate flag combinations
    (`u`+`v` mutually exclusive) regardless.
- Case folding: regress supports Unicode case folding; Bang! must still handle
  ES-specific case folding and `i`-flag behavior for surrogate pairs.

### 4.5 `lastIndex`, `global` (`g`), `sticky` (`y`)

None of the backends track `lastIndex` or global/sticky state — this is a
JS object-level concern. Bang! must implement:
- `RegExp.prototype.exec`/`test` mutate `lastIndex` on success; reset to 0 on
  failure for global/sticky.
- Global iteration zero-length match advancement (+1 code unit / surrogate
  handling).
- Sticky requires match anchored at `lastIndex` (use regress `find_from` with
  start = lastIndex and verify match starts at lastIndex).
- `find_from` already supports start index and empty trailing iterator,
  mirroring JS `lastIndex` semantics.

### 4.6 Replacement templates

- regress `replace`/`replace_all` support `$1`..`$n`, `$0`, `$$`. ES
  additionally requires `$&`, `` $` ``, `$'`, `$<name>`, and special handling
  when groups are undefined. Bang! must implement ES replacement string
  processing itself (do not delegate to regress replacement for JS semantics).

## 5. What Needs Custom Implementation (regardless of backend)

1. Lexer/parser:
   - Regex literals `/pattern/flags` with correct termination/escape rules.
   - Flag validation (`g i m s u v y d`).
2. Runtime value model:
   - `RegExp` objects with internal slots and `lastIndex`.
   - Prototype chain and constructor.
3. Builtin operations:
   - `exec`, `test`, `toString`, `Symbol.match/matchAll/replace/search/split`.
   - Getters incl. `unicodeSets`, `hasIndices`.
4. String integration:
   - `match`, `matchAll`, `replace`, `replaceAll`, `search`, `split`.
5. Unicode/case behavior:
   - ES case folding, surrogate handling, `\p{}` expansion.
6. Match indices (`d` flag):
   - Capture group start/end offsets.
7. Unicode property expansion pass (new in v2).

## 6. Performance Considerations

- Rust `regex`: linear, ReDoS-safe; use as optional fast path.
- `regress`: backtracking; mitigate with size/capture limits, caching, and
  optional timeouts.
- Property expansion can blow up pattern size; cache expansions and enforce a
  max expanded length.
- Hybrid fast path: detect patterns without backrefs/lookaround and without
  `\p{}` and delegate to Rust `regex` only after semantic-equivalence tests.

## 7. Integration with Bang! VM

Same as v1 section 9, plus:
- Add a Unicode property expansion module (pure Rust, no VM changes) invoked
  during RegExp compilation (`new RegExp` and literal compile).
- Store both original source and expanded source for `RegExp.prototype.source`
  (source must reflect original, not expanded).

## 8. Milestones

1. M1: Add `regress` dependency; compile/cache RegExp; `exec`/`test`.
2. M2: Flags/getters, `toString`, `lastIndex` semantics.
3. M3: Regex literals in parser (Pattern AST already designed).
4. M4: String methods.
5. M5: `d` flag match indices and replacement templates.
6. M6: Unicode property expansion pass + `v`-mode set handling.
7. M7: Test262 RegExp + String RegExp cases; benchmarks; ReDoS limits.

## 9. Effort Estimate

- Hybrid (regress + property expansion): 22-34 engineering days across M1-M7.
- From-scratch custom engine: 45-70 engineering days plus higher testing risk.
- Pure regress (v1 plan, incomplete conformance): 19-28 days but fails `\p{}`
  Test262 cases.

## 10. Risks

- Backtracking ReDoS exposure; mitigated by limits and documentation.
- regress lacks `\p{}`; expansion pass must be correct and complete (UCD
  coverage risk).
- `v`-mode set notation may exceed expansion approach; fallback to custom
  matcher for those patterns.
- Unicode edge cases (surrogates, case folding) require Test262 coverage.
- GC integration of opaque compiled payloads must avoid leaks/dangling refs.

## 11. Decision Criteria

Choose the hybrid approach if Test262 RegExp pass rate with property expansion
reaches the target (e.g. >= 90% of non-Annex-B cases). If expansion cannot
cover `v`-mode string properties or surrogate semantics, escalate to a
from-scratch engine for the remaining cases.