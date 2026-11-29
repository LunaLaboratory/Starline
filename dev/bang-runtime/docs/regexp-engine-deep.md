# RegExp regress wrapper: deep semantics fixes (branch `regexp-engine-deep`)

Base: `0bc77559`. Scope: `dev/bang-runtime/crates/starail-engine/src/vm.rs`
plus `tests/regexp_engine_deep.rs`. All expected values were cross-checked
against Node 24.

## Implemented

1. **`lastIndex` is coerced with ToPrimitive(number) → ToIntegerOrInfinity.**
   String values, booleans, objects with `valueOf`, `NaN`, `±Infinity` and
   fractional/negative values now follow the spec instead of only accepting
   `Value::Number`. Clamped to `[0, input length]` in UTF-16 code units.
2. **`AdvanceStringIndex` helper** (`regexp_advance_index`): on empty matches,
   global loops advance one code unit normally, but one **code point** when
   `u`/`v` is set (surrogate pairs consume 2). Applied consistently to
   `matchAll`, `String.match`, `String.replace`/`replaceAll`,
   `RegExp[Symbol.match]`, `RegExp[Symbol.split]` and `String.split`.
   This fixes `"😀".match(/(?:)/gu)` hanging and gives the spec-correct
   0,2 indices for `"😀".matchAll(/(?:)/gu)`.
3. **UTF-16 preserving results.** `matchAll` now builds its match objects with
   the same helper as `exec` (including `indices`/`indices.groups`);
   `split` and `replace` assemble results as `Vec<u16>` and allocate them as
   JS strings. Lone surrogates are no longer replaced with U+FFFD in
   untouched portions, captures or callback return values.
4. **`split` semantics.** Trailing empty segments are kept
   (`"a1b2".split(/(\d)/)` → 5 elements). Empty separators split by
   UTF-16 code units without `u`/`v`, and by code points with them.
5. **`[Symbol.matchAll]` flag validation moved to the right layer.**
   Direct `rx[Symbol.matchAll](s)` no longer throws for a non-global regex
   (it yields one match); `String.prototype.matchAll` still throws a
   `TypeError`. `lastIndex` is snapshotted coerced and never mutated.
6. **GC rooting fix for `indices.groups`.** The side table holding named-group
   index pairs is now scanned as a GC root. Previously an `exec` followed by
   a `matchAll` could trigger collection and make `indices.groups` undefined.
7. Unicode property escapes (`\p{...}`, `\P{...}`), `v`-mode set operations
   (`--`, `&&`, `\q{...}`) and greedy/lazy/backreference/lookaround
   backtracking remain covered by regression tests.

## Tests

`tests/regexp_engine_deep.rs`: 12 integration tests covering all of the above.
Full suite with low-memory settings:

```
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
CARGO_TARGET_DIR=E:/starail/target-regexp-engine-deep cargo test -j 1
```

Result: exit 0; 401 lib tests + all integration suites green, including
`string_regexp_edge` (17/17) which had a pre-existing `indices.groups` GC
failure at base.

## Known limitations (not addressed here)

- Full Unicode case folding under `iu` (e.g. `ß` ↔ `SS`) and case-insensitive
  `v`-set complement are not implemented by the `regress` backend.
- `$`` / `$'` substitution with lone surrogates still goes through a lossy Rust
  `String` in `apply_substitution`.
- No catastrophic-backtracking step budget; existing loops have a 10000-iteration
  guard only.
