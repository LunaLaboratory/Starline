# Array callback / search / reduction and iterator close — root-cause detail

- generated: `2026/12/02/(utc+9)/18/09/20`
- agent: `flash32-18` (subagent; unique name checked against `agents/docs/agentslist.md`)
- worktree: `E:/starail/worktrees/flash32-18-array-iterator-root-cause-detail`
- branch: `flash32/18-array-iterator-root-cause-detail`
- method: **read-only** report/JSON analysis plus read-only engine source inspection; no Cargo, no Test262 run, no engine code modified
- input: `dev/bang-runtime/reports/reeval-integrated-20261130/test262-failure-classification.json` (5,682 deduplicated failures; engine source recorded as `e6b30c1c51887bb693eff40621c21f8c5ebbfe39`)
- companion machine-readable artifact: `agents/docs/array-iterator-root-cause-detail.json`

> ES2022 is **not** claimed. This doc decomposes an existing classified failure set into concrete, evidence-backed causes. Counts are direct classified coverage, not measured pass deltas; a rerun is required to confirm any fix.

## 1. Scope

| group | root-cause families (classification JSON) | records |
|---|---|---:|
| Array callback | `array-callback-iteration` 220, `array-callback-this` 24, `array-method-semantics` 18 | 262 |
| Array search | `array-search` 187 | 187 |
| Array reduction | `array-reduction` 129 | 129 |
| Iterator close | `iterator-protocol-close` 219 | 219 |
| **total** | | **797** |

All 797 are `genuine_engine_failure` disposition at the classification layer, `medium` confidence, and heuristic (not source-proven) family labels. This document refines those labels by deterministic evidence-signature matching and read-only source cross-checks.

## 2. Top causes (ranked across both groups)

| rank | cause | count | group | suggested owner | leverage |
|---:|---|---:|---|---|---|
| 1 | `defineprop_setup_failure` — `Object.defineProperty` rejects a valid data→accessor transition in test setup | 183 | 179 Array + 4 Iterator | Object model / descriptors | very-high (shared) |
| 2 | `abrupt_not_propagated_destr` — abrupt completions swallowed in destructuring; `return()` not called | 109 | Iterator | Iterator protocol / language lowering | high (shared) |
| 3 | `missing_array_lastindexof` — `Array.prototype.lastIndexOf` is not exposed | 89 | Array search | Builtin exposure | very-high (single fix) |
| 4 | `callback_count_or_control_flow` — callback invocation count / early-exit / live-mutation mismatch | 82 | Array callback | Array builtins | high |
| 5 | `generic_receiver_non_object` — no `ToObject` of primitive/JSON/function receivers | 68 | Array | Array builtins (shared coercion) | high (shared) |
| 6 | `close_timing_wrong_or_silent` — iterator close conditional logic wrong (Map/Object.fromEntries/Promise.all) | 26 | Iterator | Iterator protocol + builtins | medium-high |
| 7 | `fromindex_length_coercion` — `fromIndex` and length coercion not applied | 22 | Array search | Array builtins | medium-high |
| 8 | `iterator_prototype_metadata` — iterator prototype `name`/`length`/`@@toStringTag` descriptors | 22 | Iterator | Function/class metadata | medium |
| 9 | `destructuring_binding_value_mismatch` — wrong bound value / hole handling | 20 | Iterator | Language lowering | medium |
| 10 | `species_result_or_length` — map/filter species result length and holes | 17 | Array callback | Array builtins + species | medium |

Remaining: `other_iterator` 15, `iterator_result_validation` 10, `arrayfrom_error_path` 8, `reduce_seed_or_accumulator` 8, `iterator_overadvance` 5, `callback_this_binding` 5, `other_array` 108 (mixed assertion failures without a single dominant signature).

## 3. Array callback / search / reduction detail (578)

### 3.1 `defineprop_setup_failure` — 179 (80 callback + 34 search + 65 reduction)

- Signature: `bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed` (80/34/65 respectively).
- Evidence: representative tests set up data→accessor conversion on an array index, e.g.
  - `test/built-ins/Array/prototype/every/15.4.4.16-7-b-11.js`: `Object.defineProperty(arr, "0", {get: fn, configurable: true})` then `arr.every(cb)`.
  - `test/built-ins/Array/prototype/reduce/15.4.4.21-8-b-3.js`: same pattern on `"0"` and `"1"`.
  - `test/built-ins/Array/prototype/indexOf/15.4.4.14-9-11.js`: same pattern with a getter mutating `arr[1]` during traversal.
- Source anchor: `crates/starail-engine/src/vm.rs:18701-18715` — `Builtin::ObjectDefineProperty` throws exactly this TypeError when `define_property` returns `false`.
- **Interpretation:** these failures occur in the *test fixture*, before the array method under test runs. The array callback/search/reduction implementation is not exercised. The shared root cause is `ValidateAndApplyPropertyDescriptor` on array-index data→accessor transitions (the `descriptor-validation` family, 714). Fixing that boundary should retire ~179 of these 578 records at once; do not write array-specific fixes for them.

### 3.2 `missing_array_lastindexof` — 89 (search)

- Signature: `bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')`; 88 of 89 live under `Array/prototype/lastIndexOf/15.4.4.15-1-*`.
- Evidence: `test/built-ins/Array/prototype/lastIndexOf/15.4.4.15-1-10.js` is simply `Array.prototype.lastIndexOf.call(Math, 100)` — the error means the method itself is `undefined`.
- Source anchor: `crates/starail-engine/src/vm.rs:2372-2408` — `Array.prototype` method table registers `indexOf`, `includes`, `find`, `findLast`, `findLastIndex`, … but **no `lastIndexOf`**; `gc.rs` has only `StrLastIndexOf`. `findIndex` is also absent from the same table (its residual failures are counted in `missing-builtin-method`).
- **Interpretation:** one missing builtin registration (plus a `Builtin::ArrayLastIndexOf` implementation mirroring `ArrayIndexOf` with reverse traversal and `fromIndex`) removes the single largest genuine array-search cluster.

### 3.3 `callback_count_or_control_flow` — 82

- Signatures: `callCnt`/`testResult`/`accessed` assertion failures (e.g. `15.4.4.18-8-*`, `15.4.4.16-8-*`), plus `result !== true`, `true !== false`.
- Subgroups: forEach invocation count `15.4.4.18-8-*`, every/some early termination `15.4.4.16-8-*`/`15.4.4.17-8-*`, live mutation during traversal.
- Source anchor: `vm.rs:21314-21368` — one shared `ArrMap|ArrFilter|ArrForEach|ArrSome|ArrEvery` loop calls `array_index_has`/`array_index_get` each step and `sync_call_value` with `(item, index, recv)`. Callback count and short-circuit are produced here; mismatches indicate the loop's `HasProperty` snapshot/early-exit behaviour diverges from the spec (notably mutation-during-iteration and hole handling).

### 3.4 `generic_receiver_non_object` — 68

- Signatures: `プロパティアクセス不可: Bool(true)/Bool(false)/Undefined/Null`, `Cannot set property on Bool(true)`, `Cannot read properties of undefined (reading 'call')` outside `lastIndexOf`.
- Evidence: `*/call-with-boolean.js` and `15.4.4.16-1-1..4.js` across every/filter/forEach/map/some, plus `return-abrupt-from-this.js`, `this-is-not-object.js`.
- Source anchor: `vm.rs:21249-21283` and `21314-21320` use `self.to_object(&recv, ...)` then check `self.exception.is_some()` — abrupt completion from `ToObject` is returned as `Ok(Undefined)` instead of being propagated, so tests expecting a TypeError from a primitive receiver observe wrong behaviour.

### 3.5 `fromindex_length_coercion` — 22

- Signatures: `添字 N は配列範囲外`, `N !== -N ([...].indexOf(...))`, `fromIndex`/`tointeger`/`tolength`/`valueOf`/`toStringAccessed`, `includes(...Infinity)`.
- Source anchor: `vm.rs:21249-21265` (`ArrayIndexOf`) reads only `args.first()`; **`args[1]` (`fromIndex`) is never read**; `ArrayIncludes` (`vm.rs:21267-21283`) likewise ignores `fromIndex`. Required: `ToIntegerOrInfinity(fromIndex)`, negative-from-index wrap (`len + n`), clamping, and `ToLength(length)` ordering.

### 3.6 `species_result_or_length` — 17

- Signatures: `newArr.length`, `resArr.length`, `create-proxy.js`, `create-non-array.js`, ``constructor` property not accessed`.
- Source anchor: `vm.rs:23351-23384` `array_species_create` and `23387-23399` `array_species_fill`; `Hole` entries are skipped on fill, so map holes rely on result-array preallocation, and custom species results must be validated (`CreateDataPropertyOrThrow` semantics on non-writable/proxy targets).

### 3.7 `reduce_seed_or_accumulator` — 8 plus 8 related

- Signatures: `Reduce of empty array with no initial value` (8, uncaught where a catch/completion is expected), `undefined !== N (f.reduce(cb,N))` / `f.reduceRight(cb,N)` (16 in `other_array`).
- Source anchor: `vm.rs:21372-21423` — seed scan uses `HasProperty`/`Get`, `has_init = args.len() >= 2`, and `skipped_seed`; accumulator `undefined` results indicate the callback result is not written back on some paths (likely the `sync_call_value` early-return at 21419-21421).

### 3.8 `callback_this_binding` — 5 (+24 family total)

- Signatures: `predicate-call-this-strict.js`, `flatMap/thisArg-argument.js`, `thisVals`.
- Source anchor: `vm.rs:21300-21305` / `21332-21336` pass `this_arg` directly into `sync_call_value`; ES2022 strict/sloppy `this` substitution and receiver boxing for primitives are not applied in the shared callback path.

## 4. Iterator close detail (219)

### 4.1 `abrupt_not_propagated_destr` — 109

- Signatures: `Expected a TestNError/TypeError/ReferenceError to be thrown but no exception was thrown at all` (56 + 44 + 12 across the family).
- Evidence paths: `test/language/{expressions,statements}/generators/dstr/*` (120 records combined in this family), `test/language/statements/let/dstr/*`, e.g. `ary-init-iter-get-err.js`, `ary-ptrn-elem-id-iter-step-err.js`, `ary-ptrn-elem-id-iter-val-err.js`, `ary-ptrn-elem-id-init-unresolvable.js`.
- Source anchor: `vm.rs:16230-16264` (`iter_close`, `close_destr_iter`) and `16282-16289` (`for_of_iter_next`, comment: exceptions are handled by unwind). A VM unit test even records the gap at `vm.rs:31179-31180`: `TODO: destructuring 中に default 初期化子が throw した場合の IteratorClose 呼出は未検証`.
- **Interpretation:** abrupt completions from `GetIterator`, `next()`, iterator result `value` accessors, and default initializers are swallowed by destructuring lowering; the abnormal path never reaches `close_destr_iter`, so `return()` is not called and the expected error never surfaces. This is the highest-leverage iterator fix and is shared with the `abrupt-completion-propagation` family (184).

### 4.2 `close_timing_wrong_or_silent` — 26 (+ `iterator_overadvance` 5)

- Signatures: empty detail excerpt (26) and `should only advance once` (5).
- Evidence: `Map/iterator-close-after-set-failure.js`, `Map/iterator-close-failure-after-set-failure.js`, `Map/iterator-items-are-not-object-close-iterator.js`, `Object/fromEntries/iterator-closed-for-{null,string,throwing-entry-key-accessor}.js`, `Promise/all/iter-step-err-no-close.js`, `Promise/all/iter-next-val-err-no-close.js`.
- **Interpretation:** close/no-close decision is inverted or missing in the builtin iterator consumers: close must happen on abrupt completion during item extraction, but must **not** happen when `next()` returns a non-object or when the iterator is already exhausted; advancing must stop after the failing step.

### 4.3 `iterator_prototype_metadata` — 22

- Signatures: `Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object`, `Cannot read properties of null (reading 'Symbol(Symbol.iterator)')`, `Symbol(Symbol.iterator) descriptor should be enumerable=false`, `Array Iterator !== Object`.
- Evidence: `ArrayIteratorPrototype/next/{length,name,property-descriptor,non-own-slots}.js`, `ArrayIteratorPrototype/Symbol.toStringTag/*`, `Iterator/prototype/Symbol.iterator/*`, `String/prototype/Symbol.iterator/{length,name}.js`.
- **Interpretation:** iterator prototype objects and their methods lack correct own `name`/`length`, `@@iterator` and `@@toStringTag` descriptors (overlaps `function-metadata` 406 and `descriptor-flags` 507).

### 4.4 `destructuring_binding_value_mismatch` — 20

- Signatures: `assert.sameValue failed: N !== N ()`, `undefined !== N ()`, `N !== undefined ()`.
- Evidence: `dstr/ary-ptrn-elem-id-init-hole.js`, `ary-ptrn-elem-id-iter-val-array-prototype.js`, `obj-ptrn-rest-skip-non-enumerable.js` across generator/let/const.
- **Interpretation:** hole/default-value and rest-property enumeration handling assigns the wrong value before the close decision; overlaps `array-holes` and `object-enumeration`.

### 4.5 `iterator_result_validation` — 10, `arrayfrom_error_path` — 8

- `iterator next() must return an object` / `iterator.next() did not return an object` / `iterator に next がない`; `Array/from/iter-{adv,get-iter,get-iter-val,map-fn,set-elem-prop,set-length}-err.js`.
- **Interpretation:** `GetMethod`/result validation must be shared by `Array.from`, Map/Set/Weak* constructors, `Object.fromEntries`, and Promise combinators; today error paths are inconsistent (some throw the wrong error, some never close).

## 5. Recommended fix order (dependency-aware)

1. **Descriptor boundary first** (`define_property` / ValidateAndApplyPropertyDescriptor data→accessor on array indices): retires 183 records across all three array families and 4 iterator records. This is the top common cause and is outside Array builtins.
2. **Expose `Array.prototype.lastIndexOf`** (+ `findIndex` audit): 89 + related `missing-builtin-method` records, single targeted change.
3. **Abrupt-completion propagation in destructuring** with `IteratorClose` on all abnormal paths: 109 records plus part of `abrupt-completion-propagation`.
4. **Unify array callback/search traversal** (`ToObject` receiver, `ToLength`, `ToIntegerOrInfinity(fromIndex)`, `HasProperty/Get`, callback count, species result) in one helper: ~190 records.
5. **Iterator close conditional logic + result validation** in consumers (Map/Set/Weak*, Object.fromEntries, Promise.all/race/any, Array.from): ~49 records.
6. **Metadata**: iterator prototype `name`/`length`/`@@toStringTag` descriptors: 22 records.

Do not start with per-test fixes; the top two causes alone account for 272 of 797 records (34.1%).

## 6. Validation and limitations

- Selection is reproducible: filter `root_cause_family` ∈ the six families on the frozen classification JSON; sub-causes are assigned by ordered evidence-signature rules (see JSON `methodology.sub_cause_rules`).
- Every count in this doc is directly derived from the JSON records; sample paths were cross-checked against raw reports (`test262-array.md`) and, for the three representative cases, the frozen Test262 corpus at `/mnt/d/test262`.
- Engine anchors were inspected read-only; no line was edited. Error signatures were matched to their throw sites (e.g. `vm.rs:18713`, `vm.rs:21249-21265`, `vm.rs:21314-21423`, `vm.rs:16230-16264`).
- Sub-cause assignment is evidence-based classification, not a proven fix; low-confidence assertions (notably the "uncaught `Reduce of empty array`" cases) require manual reproduction before code changes.
- No Cargo build, no Test262 run, no commit of engine code, no push were performed. Only this file and its JSON companion are committed.

## 7. Machine-readable artifact

`agents/docs/array-iterator-root-cause-detail.json` contains the same counts, per-family breakdown, ranked causes, evidence signatures, sample paths, source anchors, methodology, and validation notes.
