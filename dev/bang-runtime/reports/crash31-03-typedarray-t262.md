# crash31-03: Test262 TypedArray / ArrayBuffer / DataView (ES2022 residual)

- identity: [crash31-03](../../../agents/list/crash31-03.md)
- branch: `crash31/03-typedarray-t262` @ base `crash30/09-typedarray-remaining` (8d68420f)
- target: `/mnt/e/starail-target-crash31-03-typedarray-t262`
- cargo/rustc: all via `crash30_cargo_slot.sh` (flock), `CARGO_BUILD_JOBS=1`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `cargo -j 1`
- scope: receiver / descriptor / species / detach semantics, ES2022 only.
  Float16 / ES2024+ `resizable-arraybuffer` / `transferable-arraybuffer` excluded.

## Baseline (inherited)

Existing reports at base:

| report | pass | fail | skip |
|---|---:|---:|---:|
| `reports/test262-typedarray.md` (2026/11/29) | 102 | 169 | 2456 |
| `reports/reeval-20261130/test262-typedarray.md` | 105 | 166 | 2456 |

Dirs: `TypedArray`, `ArrayBuffer`, `DataView`, `SharedArrayBuffer`, `Atomics`.

## Failure classification (from frontmatter `features:`)

- **ES2024+ out of scope**: `resizable-arraybuffer` (new ArrayBuffer(len, {maxByteLength}),
  resize tracking, `fill`/`includes`/`values`/`with`/`subarray` resize cases),
  `transferable-arraybuffer` (`transfer`, `transferToFixedLength`, `extensible`),
  Float16 (`getFloat16` / `setFloat16`). These dominate the "undefined is not a function"
  and `assert.sameValue ... !== function` failures and are excluded from the ES2022 gate.
- **Runner / harness gap**: `$262 is not defined` (realm tests), `Function is not defined`
  (`DataView/proto.js`), SAB detection in `DataView`/`TypedArray` construction paths.
- **ES2022 in scope (fixed in this branch)**:
  1. `ToIndex` truncation: `ArrayBuffer` length, `DataView` byteOffset/byteLength and
     `get/set*` byteOffset incorrectly rejected fractional values instead of truncating
     toward zero (spec: 0.9 -> 0, -0.9 -> 0, -1.1 -> RangeError).
  2. NewTarget prototype selection: `ArrayBuffer` / `SharedArrayBuffer` / `DataView` /
     TypedArray constructors must use `NewTarget.prototype` when object/null, otherwise
     fall back to the intrinsic prototype (`Reflect.construct` cases).
  3. `ArrayBuffer.prototype.slice` species / `Symbol.species` descriptor semantics.

## Changes

- `src/vm.rs`
  - `ta_index`: apply ToIntegerOrInfinity (NaN -> +0, truncate) before negative/limit check.
  - `Builtin::DataViewMethod`: requestIndex now goes through `ta_index`.
  - `ta_ctor_default_proto` + `new_target_prototype` helpers; `do_new_with` applies
    GetPrototypeFromConstructor for TypedArray-family builtin constructors.
- `tests/typedarray_es2022_residual.rs` (new): 6 Rust regressions covering the above.

## Verification

Pending: build slot is heavily contended (20+ queued agents). See `cmdlog.md` for
the exact slot invocations and results once they complete.
