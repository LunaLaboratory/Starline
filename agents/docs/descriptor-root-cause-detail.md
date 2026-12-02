# Descriptor validation / flags — detailed root-cause analysis

- generated: `2026/12/02/(utc+9)/18/08/16`
- agent: `flash32-15` (subagent; worktree `E:/starail/worktrees/flash32-15-descriptor-root-cause-detail`, branch `flash32/15-descriptor-root-cause-detail`)
- mode: read-only analysis. No engine source, tests, or reports were modified. No Cargo / Test262 run.
- companion machine-readable artifact: `agents/docs/descriptor-root-cause-detail.json`

> This is a root-cause *detail* pass over an existing heuristic classification. It is not an
> ES2022 conformance claim, and the counts below are not a before/after pass delta.

## 0. Inputs and provenance

| input | identity | role |
|---|---|---|
| `dev/bang-runtime/reports/reeval-integrated-20261130/test262-failure-classification.json` | engine `e6b30c1c`, corpus `2a1ade30`, generated 2026/11/30, 5,682 deduplicated in-scope failures | authoritative family counts and per-area distribution |
| `agents/docs/test262-fail-breakdown-integrated.json`, `agents/docs/es2022-failure-classification.md` | same snapshot | cross-check of family/share numbers |
| `dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/raw/*.tsv` | branch-local wave1 @ `27b89d2c`, published head `1efac01f`, v2 harness policy, 12,581 fail rows | current failure-signature evidence |
| `dev/bang-runtime/crates/starail-engine/src/{vm.rs,gc.rs,compiler.rs}` @ `1efac01f` | engine source at this worktree's HEAD | source grounding for each root cause |

The baseline and the wave1 run are different engine revisions and different sampling policies.
They are used together only to show which descriptor failure modes persist and concentrate.

## 1. Headline numbers

| metric | count | share |
|---|---:|---:|
| baseline deduplicated in-scope failures | 5,682 | 100% |
| family `descriptor-validation` | 714 | 12.57% |
| family `descriptor-flags` | 507 | 8.92% |
| **two descriptor families combined** | **1,221** | **21.49%** |
| current wave1 fail rows | 12,581 | 100% |
| current wave1 rows with a descriptor/flag signature | 963 | 7.65% |
| current wave1 rows for the single class-enumerability signature | 700 | 5.56% |

Descriptor-flags is the most geographically spread family: it appears in 19 feature areas.
Descriptor-validation is concentrated entirely in the Object area (all 714 records).

## 2. Top causes, ranked

Ranking uses current-wave row volume, baseline family volume, and estimated leverage of a
shared fix. Counts are direct classified coverage, not guaranteed pass deltas.

### RC-1 — Class method / accessor properties are created enumerable (rank 1)

- family: `descriptor-flags` · confidence: high · leverage: very-high
- evidence: 700 current-wave rows with `assert failed: m descriptor should be enumerable=false`; 702 paths under `test/language/{expressions,statements}/class/elements/` (351 + 351).
- spec: class methods and accessors are defined with `[[Enumerable]]: false`, `[[Configurable]]: true`, for string, computed, and symbol keys.
- current behavior: the string-key definition paths leave flags at `DataFlags::DEFAULT`, which is all-true (`writable/enumerable/configurable = true`), and the legacy accessor helper hard-codes `enumerable: true`.
- source:
  - `vm.rs:23968-24026` `define_method`: the symbol branch calls `set_prop_flags(..., DataFlags { writable: true, enumerable: false, configurable: true })` at 23989-23992, but the string-key branch (24013-24026) writes the cell and returns **without setting flags**.
  - `vm.rs:24227-24311` `define_accessor`: both the object and function branches insert `Accessor { enumerable: true, configurable: true }` (24281-24286, 24296-24301).
  - `vm.rs:6294-6305` `Op::DefineAccessor` and `vm.rs:6348-6353` `Op::DefineMethod` route class definitions to those legacy helpers.
  - `compiler.rs:3374, 3446` (accessors), `compiler.rs:3391, 3463` (methods) emit those ops.
  - A correct helper already exists: `vm.rs:24319` `define_accessor_attrs(..., enumerable, configurable)`, currently used only by builtin setup (2784, 3851, 3866, 4492, 4517, 4541).
- fix: set explicit `enumerable: false` flags in the string-key `define_method` branch, and route class-definition accessors through `define_accessor_attrs(..., false, true)`. Add regressions covering method, getter, setter, computed string key, and computed symbol key.

### RC-2 — Builtin `name` / `length` / `prototype` metadata descriptors are missing or carry default flags (rank 2)

- family: `descriptor-flags` · confidence: high · leverage: very-high
- evidence: baseline 507 records across 19 areas. Failure modes: `name descriptor value mismatch` 96, `length descriptor value mismatch` 67, `length configurability mismatch` 33, `name descriptor should be writable=false` 11, `length descriptor should be writable=false` 8. Current wave: `length should be an own property` 21, `prototype descriptor should be enumerable=false` 19, `name should be an own property` 12, `name descriptor should be enumerable=false` 7.
- spec: constructor/method `name` and `length` are own data properties `{writable: false, enumerable: false, configurable: true}`; constructor `prototype` is `{writable: false, enumerable: false, configurable: false}`; `@@toStringTag` is non-enumerable.
- current behavior: many registries insert `name`/`length` directly into the cell without recording flags, so `prop_flags` falls back to `DataFlags::DEFAULT` (all true); `define_property` then short-circuits builtin redefinition, so a probe/restore cannot repair it.
- source:
  - `vm.rs:4683-4694` `set_collection_ctor_metadata` and `vm.rs:4697-4729` `set_collection_proto_metadata` are correct one-off helpers, not a shared boundary.
  - `vm.rs:9848-9854` `define_property` returns `Ok(true)` unconditionally for `Value::Builtin(_)`.
  - flag default: `gc.rs:1719-1722` `DataFlags::DEFAULT` (all true).
- fix: introduce one builtin-metadata initializer used by every constructor/prototype/method registration; define `name`, `length`, `prototype`, and `@@toStringTag` with explicit `DataFlags`; remove the unconditional builtin early-return.

### RC-3 — One generic TypeError amplifies every internal `false` from `[[DefineOwnProperty]]` (rank 3)

- family: `descriptor-validation` · confidence: high · leverage: very-high
- evidence: baseline 205 records with uncaught `TypeError: Object.defineProperty failed`; 59 `propertyDefineCorrect !== true`, 28 configurability mismatch, 136 `assert.sameValue` mismatches.
- spec: `Object.defineProperty` returns the target on success and throws TypeError only on a genuine failure; `Reflect.defineProperty` returns `false`; strict/sloppy assignment and internal callers must keep their own error policy.
- current behavior: any `false` from the shared helper is converted into an uncaught TypeError with the same message, including cases where a plain `false` or a different error class is expected (partial descriptors, array/typedarray receivers, Proxy traps, non-extensible targets).
- source: `vm.rs:18701-18715` (`Builtin::ObjectDefineProperty`) throws when `define_property` returns false and no exception is pending; `vm.rs:9848-9986` `define_property` returns false from many internal paths without carrying a reason.
- fix: make the internal helper return a typed outcome (`Ok`, `Rejected`, `Thrown`), and let only the `Object.defineProperty` boundary decide whether to throw, with the spec-mandated class. Keep `Reflect.defineProperty` returning `false`.

### RC-4 — `ValidateAndApplyPropertyDescriptor` transitions are incomplete (rank 4)

- family: `descriptor-validation` · confidence: medium-high · leverage: high
- evidence: baseline 28 `0 configurability mismatch` plus 11 descriptor-flags configurability mismatches; current wave 13 `0 descriptor value mismatch`, 2 `expected not configurable`, 2 `expected configurable:false`, 2 `expected writable:false`, 2 `y is not defined as an own property after the object is frozen`.
- spec: non-configurable/non-writable properties reject incompatible redefinition, data/accessor conversion requires configurability, and `SameValue` equality governs allowed value updates.
- current behavior: `define_property_raw` implements most steps, but failed transitions are reported as `Ok(false)` rather than a strict-mode TypeError, accessor flag defaults are `(true, cfg)`, and the non-configurable/non-writable guard maps are maintained separately for string and symbol keys.
- source: `vm.rs:9669-9845` (`define_property_raw`), `vm.rs:9477-9509` (`current_prop_state`), `vm.rs:8798-8829` (`set_prop_flags` string/symbol split), `vm.rs:8867-8869` (`stored_accessor_flags`).
- fix: centralize VAP with one outcome type, unify string/symbol guard storage, and apply the strict-mode throw at the boundary (same change as RC-3).

### RC-5 — `getOwnPropertyDescriptor` receiver coercion / descriptor shape (rank 5)

- family: `descriptor-flags` (with a validation component) · confidence: medium · leverage: medium
- evidence: 49 current-wave rows with `TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object`; 22 baseline descriptor-flag records with the same signature.
- spec: `Object.getOwnPropertyDescriptor` applies `ToObject` (TypeError only for null/undefined); `Reflect.getOwnPropertyDescriptor` throws TypeError for every non-object receiver; both return a normalized descriptor object.
- current behavior: the two builtins are separated in the dispatcher, but descriptor construction has several special cases (Proxy, module namespace, RegExp, inlined cell path) that can throw or return a partially populated descriptor for boxed primitives and builtin values.
- source: `vm.rs:18731-18769` (dispatcher), `vm.rs:9304-9474` (`get_own_property_descriptor`), `vm.rs:9183` (`get_own_property_descriptor_raw`).
- fix: funnel `Object.getOwnPropertyDescriptor` through a single `to_object_wrapper` path; keep null/undefined as the only TypeError cases; keep Reflect strict; verify descriptor field defaults at one exit point.

### RC-6 — Array / TypedArray own-property special cases bypass the shared path (rank 6)

- family: `descriptor-flags` + `descriptor-validation` · confidence: medium · leverage: high
- evidence: current wave 10 TypedArray `DefineOwnProperty` descriptor rows, 2 `GetOwnProperty` rows, 18 `Object.defineProperty failed` rows in TypedArray constructor tests, 4 `defineProperty returns false` rows; baseline DataView/ArrayBuffer descriptor-flags 51, Array 28.
- spec: TypedArray exotic `[[DefineOwnProperty]]` / `[[GetOwnProperty]]` apply integer-index, bounds, detached-buffer, and `[[Configurable]]`/`[[Writable]]` restrictions before delegating to `ValidateAndApplyPropertyDescriptor`.
- current behavior: only `Value::Arr` is special-cased inside `current_prop_state`; array string-key properties are explicitly unsupported; TypedArray has no internal-method path, so failures surface as generic `false` or generic TypeError.
- source: `vm.rs:9490-9501` (array-only special case), `vm.rs:9578-9601` (`write_data_prop` array branch; string keys return false), `vm.rs:9855-9986` (module-namespace special case only).
- fix: add TypedArray `[[DefineOwnProperty]]`/`[[GetOwnProperty]]` wrappers that perform receiver/index/detach checks and then call the shared VAP helper; decide array string-key storage policy explicitly.

### RC-7 — Proxy / builtin `defineProperty` invariant gaps (rank 7)

- family: `descriptor-flags` (adjacent to `proxy-invariants`) · confidence: medium · leverage: medium
- evidence: baseline `proxy-invariants` 76 records; `define_property` blanket early-return for builtins (see RC-2).
- current behavior: builtin targets accept every redefinition, and proxy `defineProperty` invariant checks are only partially shared with `getOwnPropertyDescriptor`.
- source: `vm.rs:9848-9854`, `vm.rs:9910-9986`, `vm.rs:9336-9474`.
- fix: remove the blanket builtin success path and validate trap results against the same normalized descriptor representation used by RC-1/RC-2.

## 3. Baseline cross-area distribution

`descriptor-validation` (714, 100% Object area): 714 Object.

`descriptor-flags` (507):

| feature area | records | feature area | records |
|---|---:|---|---:|
| Date | 140 | Array | 28 |
| Object | 122 | Atomics | 25 |
| DataView / ArrayBuffer | 51 | RegExp | 24 |
| Promise / async | 29 | String | 24 |
| Class | 15 | Reflect | 9 |
| Function | 7 | BigInt | 6 |
| Generators | 6 | Number / Math | 5 |
| Lexical environments | 5 | Eval | 4 |
| Collections | 3 | Symbol | 3 |
| Strict mode | 1 | | |

## 4. Recommended fix order

1. **RC-1** — one focused change removes 700 current-wave failures; lowest risk, highest immediate yield.
2. **RC-2 + RC-7** — shared builtin-metadata initializer plus removal of the blanket builtin success path.
3. **RC-3 + RC-4** — typed define-property outcome and centralized VAP; re-run Object / defineProperty subsets before other lanes.
4. **RC-6** — TypedArray / array own-property internal methods on top of the shared VAP.
5. **RC-5** — descriptor coercion/shape normalization, then Proxy invariant consolidation.

Re-run the affected subset after each step; do not claim ES2022 conformance from classified coverage alone.

## 5. Limitations

- Root causes are source-grounded hypotheses for the dominant signatures, not a proof for every one of the 1,221 baseline records.
- Baseline (`e6b30c1c`) and wave1 (`27b89d2c` / `1efac01f`) are different revisions with different harness policy; their counts must not be subtracted.
- The `descriptor-flags` signature filter is text-based; some matched rows (e.g., generic `assert.sameValue` failures) may have non-descriptor primary causes.
- Negative-test policy in wave1 is approximate (any nonzero exit passes); strict phase/error-class validation is not applied.
- No engine code, tests, or reports were changed by this analysis.
