# RegExp Engine Design (Bang! Runtime)

- Author: re0 (v1)
- Worktree: fix-function-hoisting
- Status: design only (no engine source changes)

## 1. Goal

Add ECMAScript `RegExp` support to the Bang! runtime. Today the engine has no
`RegExp` value, no regex literals, and no `RegExp`-aware `String` methods.
Test262 RegExp cases are therefore skipped/failing. This document compares
candidate backends and proposes an integration plan.

## 2. Summary / Recommendation

- Rust's `regex` crate is **not sufficient** on its own: it intentionally omits
  backreferences and look-around assertions, and it does not model several
  ECMAScript-specific semantics (`u`/`v` flags, surrogate pairs, `lastIndex`,
  sticky matching, replacement template rules).
- Do **not** build a full compatibility layer on top of `regex` only. It would
  still need a second backtracking engine for the unsupported features, doubling
  the implementation and testing surface.
- Recommended backend: **`regress`** (Rust crate targeting ECMAScript RegExp
  syntax, including backreferences, lookahead/lookbehind, named groups, Unicode
  property escapes, and the `u`/`v` flags). It is a backtracking engine, so
  ReDoS mitigation and size limits are required.
- Optional later optimization: a hybrid fast path using Rust `regex` for patterns
  that contain no backreferences/lookaround. Defer until profiling shows need.
- Estimated effort: **~4-6 weeks** for full RegExp + String integration using
  `regress`; **~10-14 weeks** for a from-scratch custom engine.

## 3. Candidate Backends

| Backend | ES syntax coverage | Backrefs/lookaround | Unicode props | ReDoS safety | Notes |
|---|---|---|---|---|---|
| Rust `regex` | High (partial) | No | Yes (large subset) | Yes (linear) | Fast, but missing required ES features |
| `fancy-regex` | Medium-High | Yes (via backtracking fallback) | Yes | Mixed | Hybrid; API less ES-focused |
| `regress` | ES2018+ (`u`/`v`) | Yes | Yes (ES-aligned) | No (backtracking) | Best fit for JS engine |
| Custom engine | Full control | Yes | Full control | Configurable | Highest effort/risk |

## 4. Rust `regex` Crate: Capabilities

Supported and useful:

- Named capture groups: `(?<name>...)`, `(?P<name>...)`.
- Non-capturing groups, flags `i`, `m`, `s`, `u`, `x`.
- Unicode mode by default; `\p{...}` property escapes; case folding.
- Greedy/lazy quantifiers; anchors; word boundaries.
- Linear-time matching (`O(m*n)`), safe on untrusted haystacks.
- Capture offsets (can support `d`/indices).
- Replacement templates with `$name`.

## 5. Gaps vs ECMAScript RegExp

### 5.1 Hard gaps (not supported by Rust `regex`)

- Backreferences: `\1`, `\k<name>`.
- Lookahead: `(?=...)`, `(?!...)`.
- Lookbehind: `(?<=...)`, `(?<!...)`.
- ES `v` (unicodeSets) flag semantics and set notation as specified.
- ES-specific octal/identity escape rules and Annex B web-compat behavior.
- Surrogate-pair handling for non-`u` mode.

### 5.2 Semantic/behavioral gaps

- `lastIndex`, `global` (`g`), and `sticky` (`y`) matching state.
- Zero-length match advancement rules in global iteration.
- `RegExp.prototype.exec/test` state mutation and `lastIndex` reset on failure.
- Duplicate named capture groups across alternatives (ES allows; Rust may not).
- Replacement string special handling (`$&`, `` $` ``, `$'`, `$$`, `$<name>`).
- `RegExp.prototype.toString`, `@@match`, `@@matchAll`, `@@replace`, `@@search`,
  `@@split`.
- `String.prototype` methods that accept RegExp: `match`, `matchAll`, `replace`,
  `replaceAll`, `search`, `split`.
- Constructor coercion (`new RegExp(regexp, flags)`), subclassing hooks
  (`RegExp.prototype[Symbol.species]`), and `@@species`.

### 5.3 Integration gaps

- No regex literal token in the current lexer/parser.
- No `RegExp` heap object or internal slots.
- No compiled-pattern cache.

## 6. Compatibility Layer Feasibility

A compatibility layer over Rust `regex` alone is **not recommended**:

- Patterns with backreferences or lookaround cannot be handled by Rust `regex`
  at all, so a fallback engine is mandatory.
- Even for supported syntax, ES flag/escape/replacement semantics differ enough
  that a translation + emulation layer is substantial.
- Maintaining two engines risks inconsistent results.

Feasible alternative: use `regress` as the single backend and implement the JS
object/prototype/method layer around it. This keeps matching semantics in one
place.

## 7. What Needs Custom Implementation (regardless of backend)

1. Lexer/parser:
   - Regex literals `/pattern/flags` with correct termination and escape rules.
   - Flag validation (`g`, `i`, `m`, `s`, `u`, `v`, `y`, `d`).

2. Runtime value model:
   - `RegExp` objects with internal slots: `[[RegExpMatcher]]`, `[[OriginalSource]]`,
     `[[OriginalFlags]]`, `lastIndex`, and (for `d`) match indices.
   - Prototype chain and constructor.

3. Builtin operations:
   - `RegExp` constructor, `exec`, `test`, `toString`, `Symbol.match`,
     `Symbol.matchAll`, `Symbol.replace`, `Symbol.search`, `Symbol.split`.
   - Getters: `source`, `flags`, `global`, `ignoreCase`, `multiline`,
     `dotAll`, `unicode`, `unicodeSets`, `sticky`, `hasIndices`, `lastIndex`.

4. String integration:
   - `String.prototype.match/matchAll/replace/replaceAll/search/split` RegExp
     branches.

5. Unicode/case behavior:
   - ES case folding and `u`/`v` code point handling.
   - Empty-match advancement and `lastIndex` updates.

6. Match indices (`d` flag):
   - Capture group start/end offsets for all groups.

## 8. Performance Considerations

- Rust `regex`: linear time, ReDoS-safe, excellent for untrusted patterns.
- `regress`: backtracking; can be exponential on adversarial patterns. Mitigate:
  - Enforce pattern size/complexity limits at compile time.
  - Cache compiled `RegExp` objects and avoid recompiling.
  - Consider an optional timeout/cancellation for pathological matches.
  - Keep haystack operations on `&str` (UTF-8) to avoid conversion overhead.
- JS engines typically accept ReDoS risk for full syntax; Bang! should document
  this and provide limits rather than guarantee linear time for all patterns.
- Hybrid fast path (future): detect patterns without backrefs/lookaround and
  delegate to Rust `regex`. Only pursue if benchmarks show need; semantic
  equivalence must be tested extensively.

## 9. Integration with Bang! VM

- Add `RegExp` constructor and prototype to `install_builtins()` in `vm.rs`
  (design only; not modified here).
- Represent a compiled RegExp in the heap, e.g. an object with an opaque Rust
  payload (`Arc<regress::Regex>` or a boxed compiled form) held by the GC-managed
  object. Ensure GC can traverse only JS-visible references; the compiled payload
  is not a GC root.
- Add `Builtin` variants for RegExp and String RegExp-aware operations, following
  the existing `Builtin` enum pattern in `gc.rs`.
- Regex literals require parser/lexer changes; until then, `new RegExp(source, flags)`
  is sufficient for initial milestones.
- Reuse existing string storage (`Value::Str` / `StrHost`) and convert to/from
  Rust strings at builtin boundaries.
- Error handling: invalid patterns throw `SyntaxError`; type errors follow
  existing VM error propagation.

## 10. Milestones

1. M1: Add `regress` dependency; compile and cache RegExp; `RegExp.prototype.exec/test`.
2. M2: Flags/getters, `toString`, `lastIndex` semantics.
3. M3: Regex literals in parser.
4. M4: String methods (`match`, `search`, `replace`, `split`, `matchAll`).
5. M5: `d` flag match indices and replacement templates.
6. M6: Test262 RegExp + String RegExp cases; performance benchmarks.

## 11. Effort Estimate

- Using `regress`: 19-28 engineering days across milestones M1-M6.
- From-scratch custom engine: 40-60 engineering days plus higher testing risk.
- Hybrid fast path (optional): +8-12 days.

## 12. Risks

- Backtracking ReDoS exposure; mitigated by limits and documentation.
- `regress` API stability/bugs; pin version and add conformance tests.
- Unicode edge cases (surrogates, case folding) require Test262 coverage.
- GC integration of opaque compiled payloads must avoid leaks/dangling refs.
}