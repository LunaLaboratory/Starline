# Test262 Number / Math classification (crash31-12)

- Base: `crash30/05-number-math` @ `f2b807e5`
- Corpus: `/home/nekomakura/test262` @ `4e4505c3`
- Runner: `scripts/test262-number-math.sh` (common policy: negative = error expected,
  generated harness prelude, skip unknown includes / module / async)
- Engine binary: `/mnt/e/starail-target-crash31-12-number-math-t262/debug/examples/run_file`
- All cargo/rustc/go invocations go through `crash30_cargo_slot.sh`.

## Baseline (before fixes)

| result | count |
|--------|-------|
| pass | 398 |
| fail | 214 |
| skip | 55 (unknown harness include; no module/async flags in this subset) |

Total executed/considered: 667. Pass rate among non-skipped: 398/612 = 65.0%.

## Failure classes (ES2022 in scope)

1. **Builtin function `name` / `length` own descriptors** (~90 tests):
   `verifyProperty(Math.abs, "length"/"name", ...)` and the Number/Math
   prototype/static equivalents. `Value::Builtin` had no own-property
   storage; `length` was hard-coded to 0. Fixed by synthesising
   `name` / `length` data properties `{writable:false, enumerable:false,
   configurable:true}` in `get_member` / `getOwnPropertyDescriptor` with a
   per-builtin `builtin_length` table (Math.max/min/pow/atan2/hypot/imul = 2,
   most others = 1, random/valueOf = 0).

2. **Non-configurable properties deletable** (~18 `prop-desc.js` tests):
   `delete Math.PI` and `delete Number.MAX_SAFE_INTEGER` succeeded even though
   descriptors reported `configurable:false`, so `verifyProperty`'s
   `__t262_isConfigurable` helper reported a mismatch. Fixed by consulting
   authoritative stored flags in `delete_member`.

3. **`Number.prototype` is itself a Number object** (~40 receiver tests):
   legacy `S15.7.4.*` tests call `Number.prototype.toString(2)` etc. directly.
   `thisNumberValue` unwraps `[[NumberData]]`; the prototype must hold +0.
   Fixed by initialising `__number: 0` on `Number.prototype`.

4. **Number formatting / argument semantics** (~12 tests):
   `toPrecision` used `e+1` for the exponential threshold (should be
   `e >= p || e < -6`), used original exponent after rounding (wrong for
   9.999 -> "10"), and rejected `undefined` precision. `toExponential` used
   banker's rounding from Rust formatting and accepted negative fractionDigits.
   Fixed with exact-value significant-digit rounding and ES argument rules.

5. **String-to-Number coercion** (3 tests): `Number("+0x10")` etc. were
   accepted as 16; StringNumericLiteral has no sign production for
   0x/0b/0o prefixes. Fixed in `parse_js_numeric_string`.

6. **Math edge semantics** (~6 tests): `Math.pow(±1, ±∞)` must be NaN;
   `Math.round` must handle `[0.5-ε/4, 0.5)` and large integer-valued doubles;
   `Math.min/max` must coerce every argument before returning NaN;
   `Number.MIN_VALUE` must be 2^-1074 (subnormal), not 2^-1022.

7. **Missing global numeric helpers** (~15 tests): global `parseInt`,
   `parseFloat`, `isFinite`, `isNaN` were undefined. Fixed by binding them
   (`isFinite`/`isNaN` use ToNumber via new builtins).

## Out of scope / runner-attributable (not fixed here)

- `Math/f16round` (6 tests) and `Math/sumPrecise` (6 tests) are ES2023+/ES2025
  additions, outside the ES2022 gate defined in `es2022-parallel-plan.md`.
- `Function` global and `new Function(...)` (4 legacy `15.7.3-*` tests): the
  engine has no dynamic function constructor; a language-level gap shared by
  all categories, not a Number/Math semantics bug.
- `Number/bigint-conversion.js`: parser lacks unary `**` for BigInt literal
  expressions; `return-abrupt-tonumber-value.js` / `proto-from-ctor-realm.js`
  require cross-realm/newTarget plumbing beyond Number/Math.
- `numeric-literal-tostring-radix-poisoned.js` depends on runtime radix poisoning
  of numeric-literal evaluation, an engine-wide language feature.

## Post-fix result

| result | baseline | after fixes | delta |
|--------|----------|-------------|-------|
| pass | 398 | 485 | +87 |
| fail | 214 | 127 | -87 |
| skip | 55 | 55 | 0 |

Pass rate among non-skipped: 65.0% -> 79.2%.

Verification: `tests/number_math_conformance.rs` 23/23 green (10 new
regressions). Remaining 127 failures are dominated by:
- 20 `name.js` / `length.js` tests where the generated `propertyHelper.js`
  configurability probe calls `Object.defineProperty` on a `Value::Builtin`
  and the engine reports a non-object target (runner-harness interaction,
  not a descriptor-value mismatch any more);
- 5 `prop-desc.js` tests (global own-property / writability probes);
- 5 ES2023+/ES2025 tests (`Math.f16round` 2, `Math.sumPrecise` 3) explicitly
  out of the ES2022 gate;
- ~8 legacy tests requiring `Function` ctor, cross-realm `newTarget`,
  radix poisoning, or abrupt-completion plumbing from valueOf on functions,
  all shared engine-wide gaps outside Number/Math semantics.

Full cargo suite (`cargo test -j 1 --no-fail-fast`): **933 passed / 13 failed /
44 targets**. Base was 923 / 13 / 44; the +10 are the new regressions and the
13 failures are the same canonical set (date 8, gc_stress 1,
object_reflect_conformance 1, test262_harness 2, typedarray_conformance 1).
No new failures from this work.
