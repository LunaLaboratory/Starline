# ES2022 RegExp residual fixes (crash30-15)

Scope: highest-leverage ES2022 residuals only. ES2025 `RegExp.escape` / `v` modifiers
remain out of scope.

## 1. dotAll / supplementary-plane behaviour

`regress::Regex::find_from_utf16` combines surrogate pairs into one code point even
when the compiled pattern has no `u`/`v` flag. ES2022 non-Unicode mode operates on
UTF-16 **code units**, so `/^.$/s` must not match a supplementary-plane character.

- `Vm::regexp_find` now takes a `unicode` flag and dispatches to
  `find_from_utf16` for `u`/`v` patterns and `find_from_ucs2` (one code unit per
  element) otherwise. All 13 call sites were updated.
- `AdvanceStringIndex` in string loops already used code-point-aware advancement
  only under `u`/`v`; this stays unchanged.

## 2. RegExp constructor return semantics

- Added `Vm::construct_regexp`: canonical flag validation/normalisation,
  empty-pattern source `"(?:)"`, fresh `lastIndex`, and non-enumerable /
  non-configurable `lastIndex` descriptor.
- Added `Vm::regexp_call_short_circuit`: when called (not constructed) with a
  RegExp-like object (truthy `Symbol.match`), no `flags` argument, and
  `pattern.constructor === RegExp`, the very same object is returned.
- `do_new_with` special-cases `RegExpCtor` so `new RegExp(re)` always allocates a
  fresh object (previously call and construct forms were indistinguishable).

## 3. flags / source / lastIndex descriptors

- `RegExp.prototype` now owns accessor properties for `source`, `flags`, `global`,
  `ignoreCase`, `multiline`, `dotAll`, `unicode`, `sticky`, `hasIndices`, and
  `unicodeSets`, all `{get, enumerable: false, configurable: true}`.
- New `Builtin::RegExpFlagGetter(u8)` returns the flag from the instance's original
  flags, and `undefined` for `RegExp.prototype` itself.
- `get RegExp.prototype.flags` now follows the ES2022 algorithm: `Get` + `ToBoolean`
  of `hasIndices, global, ignoreCase, multiline, dotAll, unicode, sticky` in that
  exact order, so coercion and get-order Test262 cases work on arbitrary objects.
- `lastIndex` is a data property (`0, true, false, false`) on both the prototype and
  instances.

## 4. legacy exec semantics

- `RegExp.prototype.exec` now returns a **real Array** (ES2022 result of
  `RegExpExec`), with `index`, `input`, `groups` (and `indices` for `/d`) stored as
  non-enumerable named properties in the new `match_array_fields` side table. The
  side table participates in GC rooting and stale-index cleanup.
- `RegExpTest`/`RegExpExec` read `lastIndex` exactly once via `Get` (triggering
  custom `valueOf` even for non-global regexps), but write it only for `g`/`y`.
  Writes go through `Set` so custom setters are honoured. Failure with `g`/`y`
  resets `lastIndex` to `0`.
- Zero-length matches are **not** advanced by `exec` itself (that belongs to
  matchAll / String loops); the match end is stored as required by
  `RegExpBuiltinExec`.

## Tests

`tests/regexp_es2022_residual.rs` adds 9 focused regressions covering all four areas.
Existing `regexp_conformance`, `regexp_engine_deep`, `string_regexp_edge`, and
`parser_surrogates` suites were used for regression checking.
