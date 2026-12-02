# function-metadata / call-bind / this-binding root-cause detail

- Agent (session name): `flash32-16`
- Worktree: `E:/starail/worktrees/flash32-16-function-metadata-root-cause-detail`
- Branch: `flash32/16-function-metadata-root-cause-detail`
- Base (read-only HEAD): `1efac01f`; function-metadata fix `61ecfdd5` was integrated in Wave 2.
- Generated: `2026/12/02/(utc+9)/18/06/52`
- Mode: read-only static analysis. No engine code changed, no Cargo/Test262 execution, no push, no other worktree touched.

## 1. Scope and evidence

This report explains *why* the three related failure families remain in the Test262 inventory. It is a
detail layer over the existing classification docs, not a new measurement and not an ES2022 claim.

| id | source | what it establishes |
|---|---|---|
| E1 | `agents/docs/es2022-failure-classification.md` (sections 4-5) | integrated baseline counts 406 / 95 / 42 and recommended changes |
| E2 | `agents/docs/test262-fail-breakdown-integrated.json` (families at lines 644, 891, 1157) | structured count, priority, leverage, representative paths |
| E3 | `dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/coverage-summary.md` (generated 2026/12/02, head `27b89d2c`, manifest SHA `f2cf3112...`) | post-integration residual: `function-metadata` 33, all in TypedArrayConstructors `name.js`/`length.js` |
| E4 | `git show 61ecfdd5` (crash32-02) | the shared initializer was added, but only wired to user functions |
| E5 | `dev/bang-runtime/crates/starail-engine/src/vm.rs` at HEAD | concrete code paths for metadata, call/apply/bind, and this substitution |

E3 is a coverage inventory, not a same-binary pass/fail delta; the drop from 406 to 33 is **not** claimed as
an isolated effect of `61ecfdd5`. It is evidence that residual metadata failures are now concentrated in
one construction path.

## 2. Top causes (ranked)

| rank | id | family | integrated | residual | leverage | mechanism (one line) |
|---:|---|---|---:|---:|---|---|
| 1 | RC-01 | function-metadata | 406 | 33 | very-high | Builtin `name`/`length` are installed via `set_non_enum` with `writable: true`; spec and the user-function path require `writable: false`. |
| 2 | RC-02 | function-metadata | (part of 406) | (part of 33) | very-high | `init_function_metadata` has exactly one call site (user `MakeFunction`); builtins and TypedArray constructors bypass it entirely. |
| 3 | RC-03 | function-call-bind | 95 | not tabulated | medium-high | `bind` creates a synthetic object with `__bound_*` fields instead of a bound-function exotic object; call/apply are a thin `Value::Method` dispatch. |
| 4 | RC-04 | function-this-binding | 42 | not tabulated | medium | Sloppy `this` substitutes null/undefined to `globalThis` but never ToObject-boxes primitive receivers. |
| 5 | RC-05 | function-metadata | (part of 406) | — | high | Strict `caller`/`arguments` poison-pill accessors are registered in two independent places, so creation paths can diverge. |
| 6 | RC-06 | function-metadata | (part of 406) | — | medium | `prototype` handling is split between builtin constructors, user functions (`fn_protos`), and a synthetic `Value::Builtin` surface. |

RC-01 and RC-02 are the same defect seen from two angles: the shared helper exists and is correct, but it
is not the single boundary that its name implies. RC-03 and RC-04 sit in the adjacent call path and are
smaller but more targeted.

## 3. Family deep dives

### 3.1 function-metadata (406 integrated / 33 residual, P1, very-high, shared-refactor)

**What the tests check.** Representative paths (E2):
`test/built-ins/Symbol/name.js`, `test/built-ins/Array/of/name.js`,
`test/built-ins/DataView/name.js`, `test/built-ins/Date/UTC/name.js`.
These are descriptor tests: `Object.getOwnPropertyDescriptor(F, "name"/"length")` must report
`{ writable: false, enumerable: false, configurable: true }` for builtins.

**Code mechanism (E5).**

- `vm.rs:4594-4599` `set_non_enum` writes `DataFlags { writable: true, enumerable: false, configurable: true }`
  and is used for builtin function `name`/`length` at many sites (e.g. `vm.rs:2439`, `2575`, `3707`,
  `3900`, `3953`). This is the direct source of the descriptor mismatch.
- `vm.rs:4683` `set_collection_ctor_metadata` is a partial second helper for Map/Set/WeakMap/WeakSet/
  WeakRef/FinalizationRegistry; it is not used by Array, Date, Symbol, or the TypedArray constructors.
- `vm.rs:4606-4640` `init_function_metadata` is the correct shared initializer: it installs `name`/
  `length` with `writable: false, enumerable: false, configurable: true`, allocates the `fn_protos`
  entry, and installs strict `caller`/`arguments` `%ThrowTypeError%` accessors.
- `vm.rs:13980` is its **only** call site. `git show 61ecfdd5` confirms the fix added the helper and
  rewired `MakeFunction`, but left every builtin registration path on the old scattered helpers.
- `vm.rs:8511-8528` shows a third representation: for `Value::Func`, `name`/`length` are synthesised on
  read with the correct flags, so heap objects look right while `Value::Builtin` values are read from
  `builtin_own_props` (`vm.rs:8501-8510`) with `writable: true` defaults.

**Residual (E3).** All 33 remaining metadata failures in the post-fix wave are
`test/built-ins/TypedArrayConstructors/<Ctor>/length.js` and `/name.js` (BigInt64Array, BigUint64Array,
Float32Array, ...). No TypedArray constructor registration goes through `init_function_metadata` or
`set_collection_ctor_metadata`; they are populated from a different table, so the residual is a single
unconverted construction path rather than 33 independent bugs.

**Recommended change.** Make `init_function_metadata` (or a thin wrapper taking an already-built
descriptor map) the sole registration boundary for every callable: builtins, collection constructors,
and TypedArray constructors. Then delete the `writable: true` branch of `set_non_enum` for `name`/`length`
so the two cannot drift again. Follow with an isolated rerun to confirm the 33 residual clears.

### 3.2 function-call-bind (95 integrated, P2, medium-high, targeted)

**What the tests check.** Representative paths (E2):
`test/built-ins/Function/S15.3.3_A2_T1.js`, `S15.3.3_A2_T2.js`,
`S15.3.5_A1_T1.js`, `S15.3.5_A1_T2.js` — call/apply/bind receiver, `newTarget`, and argument handling.

**Code mechanism (E5).**

- `vm.rs:13226-13247`: `Function.prototype.call/apply/bind` do not implement the spec algorithms. They
  take `args[0]` as target, check `is_callable_value`, then re-dispatch to `Builtin::FuncCall` /
  `FuncApply` / `FuncBind` through `invoke_method`. The explicit `this` and the receiver are collapsed
  into one `Value::Method` receiver.
- `vm.rs:11228-11230` and `11306-11308`: `f.call` / `f.apply` / `f.bind` are returned as
  `Value::Method(FuncCall|FuncApply|FuncBind, receiver)` from two separate member-lookup branches.
- `vm.rs:12732-12742`: `FuncCall`/`FuncApply` extract `args[0]` as `this` and the rest as arguments
  (`apply` reads a heap array without full `CreateListFromArrayLike` coercion checks).
- `vm.rs:12744-12767`: `FuncBind` allocates an ordinary object holding `__bound_target`, `__bound_this`,
  `__bound_args`, and `prototype`. It copies `target.prototype` into `fn_protos` so `new bound()` can
  resolve `newTarget.prototype`, but it does not produce a real bound-function exotic object: no
  `[[BoundTargetFunction]]`/`[[BoundThis]]`/`[[BoundArguments]]` internal slots, no `name` of the form
  `"bound " + target.name`, no spec `length` (`max(0, target.length - boundArgs.count)`), and no
  `construct` guard against calling a non-constructor with `new`.

**Root cause.** The family is not one bug in `call`; it is the absence of a bound-function representation.
Every bound-function observable (metadata, construct behavior, newTarget) is emulated by convention on a
plain object, and each convention is a separate place to drift. This matches the classification's
"targeted" strategy: fix receiver/newTarget/argument behavior at the existing `invoke_method` boundary
before attempting a full exotic-object model.

### 3.3 function-this-binding (42 integrated, P1, medium, shared-refactor)

**What the tests check.** Representative paths (E2):
`test/language/function-code/S10.4.3_A1.js`, `10.4.3-1-1-s.js`, `10.4.3-1-103.js`, `10.4.3-1-104.js`
— sloppy/strict `this` determination per ES2022 10.4.3 / 9.2.1.

**Code mechanism (E5).**

- `vm.rs:12795-12816` `do_call_with_this` is the shared entry for `call`/`apply`/`bind`/bound calls.
  For strict functions it passes `this` through unchanged (correct). For sloppy functions it maps
  `null`/`undefined` to `globalThis` (correct) but the `_ => this.clone()` arm **does not box primitive
  receivers**. `function f(){ return this }; f.call(5)` therefore yields primitive `5` instead of a
  wrapped Number object — a direct spec violation and a plausible common cause for a large share of the 42.
- `vm.rs:12817-12862`: async/generator/arrow branches all reuse that same `this_val`, so the missing box
  propagates to every callable kind rather than being isolated to plain functions.
- `vm.rs:2093-2098` and `10773-10777`: `arguments_callee` is registered only for sloppy functions and
  strict accessors are handled separately, so `this`-adjacent `arguments.callee` behavior is also split.

**Root cause.** One missing abstract operation (`ToObject` on a primitive sloppy receiver) in the single
shared call path. This is the highest confidence / lowest risk fix of the three families: add the box in
`do_call_with_this` behind `data.is_strict == false`, with a focused regression for number/string/
boolean/primitive-symbol receivers.

## 4. Cross-cutting observations

1. **Two value representations.** Builtins are `Value::Builtin` with a synthetic surface from
   `builtin_own_props`; user functions are `Value::Func` heap objects with stored `DataFlags`. Metadata,
   call, and this-binding all reconcile these two representations ad hoc, which is why related defects
   appear in three separate families.
2. **Helper proliferation without a single boundary.** `set_non_enum`, `set_collection_ctor_metadata`,
   `set_prototype_descriptor`, `init_function_metadata`, and direct `cell.insert` calls all install
   callable metadata. `init_function_metadata` was the right idea (E4) but is not yet the only path.
3. **Duplicated strict poison-pill registration.** `vm.rs:4610-4624` (`init_function_metadata`) and
   `vm.rs:7835-7845` (`MakeFunction`) both install `caller`/`arguments` `%ThrowTypeError%` accessors.
   Any new creation path that uses one and not the other will fail descriptor tests.
4. **Counts are upper bounds.** The 406/95/42 counts are direct classification counts from a baseline
   classification, not measured post-fix passes. Only the 33 residual is from a post-integration wave.

## 5. Recommended fix order (top causes first)

1. RC-01 + RC-02: route every callable constructor through the shared metadata initializer; give
   TypedArray constructors explicit `name`/`length` descriptors with `writable: false`.
2. RC-04: add primitive-receiver boxing in `do_call_with_this` for sloppy functions.
3. RC-03: correct `call`/`apply`/`bind` receiver, argument coercion, and `newTarget` at the
   `invoke_method` boundary; add bound `name`/`length` and a non-constructor guard as a follow-up.
4. RC-05/RC-06: collapse the duplicate strict accessor registration and the split `prototype`
   handling into the same shared initializer.

## 6. Limits / non-goals

- No engine code was modified; no fix was attempted or verified. This is a read-only diagnosis.
- No Cargo or Test262 run was performed; all counts and code references come from committed reports and
  source at `1efac01f`.
- No ES2022 conformance claim is made. The coverage report explicitly warns that it is an inventory.
- `function-call-bind` and `function-this-binding` have no separate post-fix residual counts in E3.
- Line numbers refer to HEAD `1efac01f` and will drift as `vm.rs` changes.

## 7. Companion data

Machine-readable form: `agents/docs/function-metadata-root-cause-detail.json` (same directory).
