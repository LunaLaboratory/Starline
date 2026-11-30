# ES2022 Regression Verification Matrix

- Generated: 2026/12/01/(utc+9) by [amane-regress](../../../agents/list/amane-regress.md)(v1)
- Worktree: `E:/starail/worktrees/es2022-regression` (branch `es2022-regression`, base `integration-round2` @ `0116944e`)
- Purpose: reproducible integration verification matrix. No runtime semantics changes.

## Baseline (this worktree, observed)

- Full Cargo regression command:
  ```bash
  bash /mnt/e/starail/worktrees/es2022-regression/scripts/es2022-regression.sh
  ```
- Equivalent manual form:
  ```bash
  cd /mnt/e/starail/worktrees/es2022-regression/dev/bang-runtime/crates/starail-engine
  CARGO_TARGET_DIR=/mnt/e/starail-target-es2022-regression \
  CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh \
  cargo test -j 1 --no-fail-fast
  ```
- Observed result (2026/11/30 UTC run from this session): **69 test-result entries, 1271 passed, 0 failed, 0 ignored**.
  - lib: 449 passed / 0 failed
  - test262_harness: 12 passed / 0 failed
  - doc-tests: 0 passed / 0 failed
- Expected baseline from task context: 1,283 passed / 0 failed across 70 test-result entries (including separate harness run; lib 449/449; harness 12/12). Delta should be investigated if it persists; do not claim ES2022.

## Test262 Reference (reeval-integrated-20261130)

- Corpus: `/mnt/d/test262` @ `2a1ade303f72d3de80565c921d685222405c32ce`
- Reports: `dev/bang-runtime/reports/reeval-integrated-20261130/`
- Policy: generated harness prelude; unsupported includes/module/async skips; module-aware runner where available; negative = error expected (phase approx); timeout 10s/file; `T262_STRICT_NEGATIVE=1` for strict phase/class audit.
- Core11 raw: 5434 pass / 3832 fail / 2784 skip. Additional ES2022: 4720 pass / 3063 fail / 649 skip.
- In-scope dedup union: 9562 pass / 5682 fail / 2333 skip / 17577 total (54.40% pass/total, 13.27% skip, 37.03% manifest coverage). **ES2022 not claimed.**

## Matrix

| Feature / common-cause family | Owner worktree / branch (origin) | Focused Rust tests (cargo test -j 1 --no-fail-fast `<test>` ) | Test262 category report(s) | Focused command | Expected baseline (observed) | Integration gate |
|---|---|---|---|---|---|---|
| Full regression / harness | integration-round2 (amane) | all | all reeval-integrated reports | `bash scripts/es2022-regression.sh` | 69 entries, 1271 pass, 0 fail | Blocker: any failure. Must be 0 fail before ES2022 claim. |
| Test262 harness/prelude | test262-harness-compat (asahi), integration-round2 | `test262_harness`, `test262_module_fixtures`, `test262_hotfixes` | `test262-harness.md` (reports), scope-audit | `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh cargo test -j 1 --no-fail-fast --test test262_harness --test test262_module_fixtures --test test262_hotfixes` | 12+6+8=26 pass | No harness regression; strict negative/phase policy tracked separately. |
| Object / Reflect / descriptors / prototypes | object-remaining-conformance (tsukihana), object-reflect-conformance (yanagi), object-create-prototypes (hoshikage), crash30-02, crash31-01 | `object_es2022_conformance`, `object_reflect_conformance`, `object_create_prototypes`, `object_prototype_fallback`, `object_t262_semantics`, `descriptor_flags`, `descriptor_validation` | `test262-object.md`, `test262-reflect.md` | `... cargo test -j 1 --no-fail-fast --test object_es2022_conformance --test object_reflect_conformance --test object_create_prototypes --test object_prototype_fallback --test object_t262_semantics --test descriptor_flags --test descriptor_validation` | 19+20+17+14+9+11+13=103 pass | No regression; Proxy/Object invariants remain consistent. |
| Proxy / Reflect traps | proxy-remaining-conformance (kagetsu/sazanka identity history), proxy-conformance2 (yozora), crash30-03, crash31-10 | `proxy_conformance`, `proxy_reflect_es2022`, `proxy_remaining_conformance` | `test262-proxy.md`, `test262-reflect.md` | `... cargo test -j 1 --no-fail-fast --test proxy_conformance --test proxy_reflect_es2022 --test proxy_remaining_conformance` | 7+5+7=19 pass | Revocation/invariant/receiver semantics unchanged. |
| Array / iteration holes / species | array-conformance2 (suigetsu), array-conformance-remaining (kozue), crash30-06, crash31-02 | `array_conformance`, `array_conformance_remaining`, `array_t262_regressions` | `test262-array.md` | `... cargo test -j 1 --no-fail-fast --test array_conformance --test array_conformance_remaining --test array_t262_regressions` | 9+8+5=22 pass | No holes/species/index-coercion regression. |
| String / Unicode / UTF-16 | str1b-utf16-storage (shirakumo), string-regexp-conformance2 (aozora), crash30-16, crash31-06 | `string_methods`, `string_regexp_edge`, `string_t262_semantics`, `string_utf16_residual`, `utf16_storage`, `parser_surrogates` | `test262-string.md` | `... cargo test -j 1 --no-fail-fast --test string_methods --test string_regexp_edge --test string_t262_semantics --test string_utf16_residual --test utf16_storage --test parser_surrogates` | 13+17+7+8+8+13=66 pass | UTF-16 code-unit semantics preserved; no ES2024 isWellFormed/toWellFormed claim. |
| RegExp | regexp-conformance (kagayaki), regexp-engine-deep (kagutsuchi), crash30-15, crash31-? | `regexp_compile`, `regexp_conformance`, `regexp_engine_deep`, `regexp_es2022_residual`, `string_regexp_edge` | `test262-regexp.md` | `... cargo test -j 1 --no-fail-fast --test regexp_compile --test regexp_conformance --test regexp_engine_deep --test regexp_es2022_residual --test string_regexp_edge` | 6+12+12+9+17=56 pass | lastIndex/indices/named groups/unicode flags/exec semantics stable. |
| Number / Math | number-math-conformance (yayoi), crash30-05, crash31-12 | `number_math_conformance` | `test262-number-math.md` | `... cargo test -j 1 --no-fail-fast --test number_math_conformance` | 23 pass | ToNumber/ToIntegerOrInfinity/Math coercion unchanged. |
| BigInt | bigint-conformance (kuzunoha), crash30-04, crash31-11 | `bigint`, `bigint_conformance`, `bigint_t262` | `test262-bigint.md` | `... cargo test -j 1 --no-fail-fast --test bigint --test bigint_conformance --test bigint_t262` | 9+20+12=41 pass | BigInt/Number mixing errors and asIntN/asUintN unchanged. |
| Promise / async / unhandled rejection | promise-rejections (shion), promise-error-conformance (sayo), async-await-remaining (sazanka), crash30-08, crash31-05 | `promise`, `promise_error_conformance`, `promise_es2022_t262`, `promise_rejections`, `async_await_remaining` | `test262-promise.md` | `... cargo test -j 1 --no-fail-fast --test promise --test promise_error_conformance --test promise_es2022_t262 --test promise_rejections --test async_await_remaining` | 30+10+11+16+20=87 pass | Microtask ordering, thenable assimilation, rejection tracking unchanged. |
| Iterator / generator / async generator | iterator-conformance (kaguya v1), generator-async-conformance (kotonoha), crash30-18, crash31-15 | `iterator_conformance`, `generator_async_conformance`, `async_generator_autoawait` | `test262-iterator.md` | `... cargo test -j 1 --no-fail-fast --test iterator_conformance --test generator_async_conformance --test async_generator_autoawait` | 17+8+5=30 pass | Close/return/throw protocol and async iteration ordering unchanged. |
| Modules / namespace / import | modules-conformance2 (hayate), modules-namespace-conformance (tsukimori), crash30-01, crash31-09 | `modules`, `modules_namespace_conformance`, `dynamic_import` | `test262-modules.md` | `... cargo test -j 1 --no-fail-fast --test modules --test modules_namespace_conformance --test dynamic_import` | 60+18+13=91 pass | Live bindings, namespace invariants, TLA/dynamic import graph behavior unchanged. |
| TypedArray / ArrayBuffer / DataView / SAB / Atomics | typedarray-remaining-conformance (yukina), typedarray-conformance (katsura), crash30-09, crash31-03, crash31-18, atomics-full (minato) | `typed_arrays`, `typed_array_methods`, `typedarray_conformance`, `typedarray_es2022_residual`, `typedarray_remaining`, `typedarray_subclass_residual` | `test262-typedarray.md`, `test262-Atomics.md` | `... cargo test -j 1 --no-fail-fast --test typed_arrays --test typed_array_methods --test typedarray_conformance --test typedarray_es2022_residual --test typedarray_remaining --test typedarray_subclass_residual` | 12+5+11+7+8+8=51 pass | Detach/OOB/species/receiver/SAB view tracking unchanged; Atomics deviations documented separately. |
| Date / time | date-time-conformance (toki), crash31-13, crash31-14 | `date` | `test262-Date.md` | `... cargo test -j 1 --no-fail-fast --test date` | 10 pass | UTC/local/parse/toString/ToPrimitive behavior unchanged. |
| Collection / Weak / structured clone collections | map-set (kuon), weak-collections (tsuyu), collection-prototype (crash30-13), crash31-08 | `map_set`, `weakrefs_gc`, `collection_es2022_conformance`, `structured_clone_collections` | `test262-collection.md` | `... cargo test -j 1 --no-fail-fast --test map_set --test weakrefs_gc --test collection_es2022_conformance --test structured_clone_collections` | 9+8+9+4=30 pass | SameValueZero, iteration order, ephemeron/WeakRef/FR semantics unchanged. |
| Symbol / well-known protocols | symbol-conformance (hoshizora), symbol-protocol-completion (kaguya v2) | `symbol` | `test262-symbol.md` | `... cargo test -j 1 --no-fail-fast --test symbol` | 17 pass | Registry, description, well-known symbol keys, enumeration unchanged. |
| Function / class / private elements | function-class-conformance (touka), class-private-elements (kotori), crash30-07, crash30-11 | `function_class_conformance`, `function_prototype`, `class_private_elements` | `test262-function.md`, `test262-language-class.md` (integrated) | `... cargo test -j 1 --no-fail-fast --test function_class_conformance --test function_prototype --test class_private_elements` | 15+7+25=47 pass | name/length/construct/call/private brand/static semantics unchanged. |
| Strict / eval / with / language early errors | strict-eval-with (shizuru), crash30-10, crash31-04 | `strict_eval_with`, `strict_language` | `integrated-language-strict.md`, `integrated-language-eval.md`, `integrated-language-with.md` | `... cargo test -j 1 --no-fail-fast --test strict_eval_with --test strict_language` | 23+14=37 pass | Early errors, direct/indirect eval, with semantics unchanged. |
| JSON / structured clone / error / misc builtins | json-full-conformance (sakuya), json-edge-cases (narumi), error-cause-desc (hibiki) | `json_full_conformance`, `structured_clone_collections`, `error_cause_desc` | (covered by object/builtins; no dedicated single category) | `... cargo test -j 1 --no-fail-fast --test json_full_conformance --test structured_clone_collections --test error_cause_desc` | 6+4+7=17 pass | JSON reviver/replacer/cycle and Error cause/descriptor semantics unchanged. |
| Intl (separate gate) | intl-conformance (konoha), crash31-19 docs | `intl_conformance` | (Intl not in ES2022 core gate) | `... cargo test -j 1 --no-fail-fast --test intl_conformance` | 7 pass | Separate ECMA-402 gate; do not fold into ES2022 pass rate. |
| GC / stress / runtime stability | gc-weakrefs (shiranui), gc-stress-fuzz (nayuta), crash31-14 | `gc_stress`, `weakrefs_gc` | (stability, not a Test262 category) | `... cargo test -j 1 --no-fail-fast --test gc_stress --test weakrefs_gc` | 17+8=25 pass | No stale idx/root leak; low-memory deterministic behavior. |

## Integration Gates

1. **Gate G0 - Full regression green**: `scripts/es2022-regression.sh` exits 0, 0 failed.
2. **Gate G1 - Focused family green**: all mapped Rust tests for touched family pass.
3. **Gate G2 - Test262 report integrity**: report files UTF-8, no BOM, required header fields and totals present; `scripts/es2022-artifact-check.sh` passes.
4. **Gate G3 - No semantic drift**: no runtime semantics changes in regression-harness-only commits; runtime-changing commits must include targeted tests and matrix update.
5. **Gate G4 - ES2022 claim blocked until**: pass/total >= 95%, skip <= 5%, strict negative validation green, runner-attributable failures zero, full manifest coverage/accounting complete, final audit approval.

## Notes

- Owner worktree/branch names are historical origin pointers; integration is on `integration-round2` / `es2022-regression`.
- Commands assume WSL bash and the crash30 cargo slot script. Run cargo via slot to avoid concurrent cargo contention.
- ES2023+ features (Array findLast/findLastIndex/toSorted/toReversed/with, Hashbang already stage? etc., RegExp v flag, Float16) are excluded from ES2022 evidence unless explicitly marked.
- Atomics waitAsync and growable SAB are ES2022-outside extensions; single-thread deviations follow `docs/atomics-deviations.md`.
