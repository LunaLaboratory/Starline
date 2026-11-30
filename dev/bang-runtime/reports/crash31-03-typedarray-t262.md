# crash31-03: Test262 TypedArray / ArrayBuffer / DataView (ES2022 residual)

- identity: [crash31-03](../../../agents/list/crash31-03.md)
- branch: `crash31/03-typedarray-t262` @ base `crash30/09-typedarray-remaining` (8d68420f)
- target: `/mnt/e/starail-target-crash31-03-typedarray-t262`
- cargo/rustc: all via `crash30_cargo_slot.sh` (flock), `CARGO_BUILD_JOBS=1`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `cargo -j 1`
- scope: receiver / descriptor / species / detach semantics, ES2022 only.
  Float16 / ES2024+ `resizable-arraybuffer` / `transferable-arraybuffer` excluded.

## Test262 results (same corpus/harness policy across all rounds)

Corpus `/mnt/d/test262`; runner `scripts/test262-typedarray.sh`; fresh report at
`reports/crash31-03/test262-typedarray.md`.

| round | pass | fail | skip |
|---|---:|---:|---:|
| inherited report (2026/11/29, older corpus/policy) | 102 | 169 | 2456 |
| inherited reeval (2026/11/30, older engine) | 105 | 166 | 2456 |
| this lane, before ToIndex/NewTarget fixes (same corpus) | 419 | 455 | 1853 |
| after ToIndex + NewTarget + species fixes | 456 | 418 | 1853 |
| **final (after SharedArrayBuffer ToIndex + species)** | **461** | **413** | **1853** |

Comparable delta within this lane: **+42 pass / −42 fail** (419→461).
Skip count unchanged (1853 = 1841 unsupported includes + 12 module/async flags).

## Failure classification (final report, 413 failures)

- Out of scope (ES2023+/ES2024+ features in frontmatter): `resizable-arraybuffer`,
  `transferable-arraybuffer`, `immutable-arraybuffer`, `Float16`, `Atomics.pause`,
  `sliceToImmutable` / `transferToImmutable`, and Float16/transfer extras.
- Runner / harness gaps: `DataView/proto.js` (`Function is not defined`),
  `proto-from-ctor-realm` / cross-realm (`$262`), `Function` builtin descriptor cases.
- Remaining in-scope failures are dominated by object-model gaps owned by other lanes
  (inherited `constructor` past a second prototype hop, builtin `name`/`length`
  descriptors, SAB grow tracking, Atomics single-thread deviation).

## Fixes applied

`dev/bang-runtime/crates/starail-engine/src/vm.rs`:

1. **ToIndex** — `ta_index` now performs ToIntegerOrInfinity (NaN→+0, truncate toward
   zero) before negative/limit checks; `DataViewMethod` requestIndex routed through it.
   Fixed `ArrayBuffer` length, `DataView` byteOffset/byteLength and every `get*/set*`
   byteOffset coercion test.
2. **ToPrimitive in TA paths** — added `ta_to_number` (ToPrimitive "number" then
   ToNumber) and applied it to 35 TypedArray/DataView conversion call sites, so
   `{valueOf(){...}}` / `{toString(){...}}` arguments coerce per spec.
3. **NewTarget prototype** — added `ta_ctor_default_proto` + `new_target_prototype`
   and patched `do_new_with` so ArrayBuffer / SharedArrayBuffer / DataView / TypedArray
   builtin constructors use `NewTarget.prototype` when it is an Object, otherwise the
   realm intrinsic (null is *not* an Object → fallback).
4. **Species** — both `TypedArraySpeciesCreate` and the (renamed) `species_create_buffer`
   now read `@@species` from any Object `constructor` value (spec no longer requires the
   constructor itself to be callable); SharedArrayBuffer.prototype.slice now goes through
   the same SpeciesConstructor path.
5. **SharedArrayBuffer ctor** — ToIndex truncation + ToPrimitive for `length` and
   `maxByteLength`.

`dev/bang-runtime/crates/starail-engine/tests/typedarray_es2022_residual.rs` (new, 7 tests):
ToIndex truncation/negative-zero, negative-integer rejection, ArrayBuffer/DataView/
TypedArray NewTarget prototypes, species descriptor + slice species, SharedArrayBuffer
ToIndex + slice species.

## Verification

Final slot run: build OK; all five suites green —
`typedarray_es2022_residual` 7/7, `typedarray_conformance` 12/12,
`typedarray_remaining` 11/11, `typed_arrays` 5/5, `typed_array_methods` 8/8.
Test262 pass/fail/skip as in the table above.

## Blockers / out of scope

- `DataView/custom-proto-if-object-is-used.js` still fails: `sample.constructor` is
  undefined because object literals do not resolve inherited `constructor` across a
  second prototype hop — a general object-model gap outside this lane.
- `SharedArrayBuffer/options-non-object.js` uses the ES2024 `options` argument
  (`maxByteLength`), excluded from the ES2022 gate.
- Float16 / ES2024+ transfer extras intentionally untouched.
- Cargo slot contention (20+ queued agents) and two WSL restarts made each verification
  cycle slow; all builds/tests still went through `crash30_cargo_slot.sh`.
