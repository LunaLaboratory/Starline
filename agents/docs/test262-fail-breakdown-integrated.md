# Test262 fail breakdown — integrated re-evaluation (2026/11/30)

Source reports: `dev/bang-runtime/reports/reeval-integrated-20261130/` (category markdown/JSON + scope audit + failure classification).
Classification source: `agents/docs/es2022-failure-classification.md`.
Engine source: `integration-round2` @ `e6b30c1c51887bb693eff40621c21f8c5ebbfe39`.
Corpus: `/mnt/d/test262` @ `2a1ade303f72d3de80565c921d685222405c32ce`.
Scope: 23 evaluated categories, 17,577 deduplicated in-scope tests.

> ES2022 is not claimed. This report classifies the existing failure set; it does not establish conformance.

## Totals

| metric | value |
|---|---:|
| fail (deduplicated) | 5682 |
| category observations before dedup | 5746 |
| duplicate observations removed | 64 |
| genuine engine failure | 5547 |
| harness artifact candidate | 75 |
| standalone fixture | 36 |
| runner artifact | 19 |
| approximate negative false pass | 5 |
| non-engine/policy union | 135 |
| pass | 9562 |
| skip | 2333 |
| evaluated union | 17577 |
| manifest in-scope | 47463 |
| manifest coverage | 37.03% |

## Canonical categories (failures)

| canonical category | failures | % |
|---|---:|---:|
| Array | 1258 | 22.14 |
| Object | 1219 | 21.45 |
| RegExp | 518 | 9.12 |
| String | 332 | 5.84 |
| Date | 324 | 5.7 |
| TypedArray | 257 | 4.52 |
| LanguageEval | 219 | 3.85 |
| Modules | 202 | 3.56 |
| Function | 195 | 3.43 |
| LanguageGenerator | 181 | 3.19 |
| Promise | 175 | 3.08 |
| Collection | 153 | 2.69 |
| Number/Math | 111 | 1.95 |
| LanguageClass | 87 | 1.53 |
| Proxy | 78 | 1.37 |
| LanguageStrict | 75 | 1.32 |
| LanguageIterationEnv | 65 | 1.14 |
| Atomics | 64 | 1.13 |
| Reflect | 53 | 0.93 |
| LanguageWith | 52 | 0.92 |
| Symbol | 38 | 0.67 |
| BigInt | 21 | 0.37 |
| Iterator | 5 | 0.09 |
| **total** | **5682** | **100.00** |

## Dispositions

| disposition | count | representative paths |
|---|---:|---|
| genuine_engine_failure | 5547 | `test/built-ins/Map/map.js`; `test/built-ins/Set/set.js`; `test/built-ins/Date/name.js` |
| harness_artifact_candidate | 75 | `test/built-ins/DataView/detached-buffer.js`; `test/built-ins/Atomics/wait/null-bufferdata-throws.js`; `test/built-ins/Atomics/notify/null-bufferdata-throws.js` |
| standalone_fixture | 36 | `test/language/module-code/verify-dfs-a_FIXTURE.js`; `test/language/module-code/verify-dfs-b_FIXTURE.js`; `test/language/module-code/eval-rqstd-once_FIXTURE.js` |
| runner_artifact | 19 | `test/language/module-code/top-level-await/rejection-order_a_FIXTURE.js`; `test/language/module-code/top-level-await/fulfillment-order_a_FIXTURE.js`; `test/language/module-code/top-level-await/rejection-order_setup_FIXTURE.js` |
| approximate_negative_false_pass | 5 | `test/language/eval-code/direct/strict-caller-global.js`; `test/language/global-code/decl-lex-restricted-global.js`; `test/language/eval-code/direct/var-env-global-lex-non-strict.js` |

Non-exclusive flags: runner artifact=19, harness artifact candidate=75, standalone fixture=55, approximate negative false pass=5.

Harness-artifact candidate evidence: $DETACHBUFFER helper missing (75).

## Feature areas

| feature area | failures | share | top root causes |
|---|---:|---:|---|
| Array | 1258 | 22.14% | array-callback-iteration (220), array-search (187), missing-builtin-method (175) |
| Object | 1219 | 21.45% | descriptor-validation (714), object-prototype-model (167), descriptor-flags (122) |
| RegExp | 518 | 9.12% | regexp-exec-test (252), regexp-match-semantics (90), regexp-lastindex (37) |
| String | 332 | 5.84% | string-regexp-methods (78), string-method-semantics (55), function-metadata (45) |
| Date | 324 | 5.7% | descriptor-flags (140), date-prototype-conversion (118), date-constructor-timeclip (29) |
| DataView / ArrayBuffer | 257 | 4.52% | dataview-conversion (84), harness-helper-missing (71), descriptor-flags (51) |
| Function | 237 | 4.17% | function-call-bind (95), function-this-binding (42), abrupt-completion-propagation (35) |
| Eval | 219 | 3.85% | eval-parser-early-errors (145), eval-completion (68), descriptor-flags (4) |
| Modules | 202 | 3.56% | module-top-level-await (65), standalone-fixture-execution (36), module-tdz-live-bindings (24) |
| Generators | 181 | 3.19% | iterator-protocol-close (120), generator-state-machine (22), generator-early-errors (14) |
| Promise / async | 175 | 3.08% | promise-combinators (40), species-constructor (33), descriptor-flags (29) |
| Collections | 153 | 2.69% | function-metadata (55), collection-method-semantics (38), species-constructor (26) |
| Number / Math | 111 | 1.95% | function-metadata (90), number-coercion (13), descriptor-flags (5) |
| Class | 87 | 1.53% | class-construction (42), class-definition (25), descriptor-flags (15) |
| Proxy | 78 | 1.37% | proxy-invariants (76), species-constructor (2) |
| Lexical environments | 65 | 1.14% | language-completion (32), iterator-protocol-close (22), descriptor-flags (5) |
| Atomics | 64 | 1.13% | descriptor-flags (25), function-metadata (13), error-class-ordering (10) |
| Reflect | 53 | 0.93% | function-metadata (24), reflect-semantics (19), descriptor-flags (9) |
| With | 52 | 0.92% | with-environment (52) |
| Symbol | 38 | 0.67% | symbol-semantics (14), function-metadata (10), abrupt-completion-propagation (5) |
| Strict mode | 30 | 0.53% | strict-mode (28), negative-missing-expected-error (1), descriptor-flags (1) |
| BigInt | 21 | 0.37% | function-metadata (8), descriptor-flags (6), coercion-order (6) |
| Iterator | 5 | 0.09% | iterator-protocol-close (5) |
| Identifier resolution | 3 | 0.05% | identifier-resolution (1), coercion-order (1), negative-missing-expected-error (1) |

## Root-cause families (top 20)

| family | count | share | owner | priority | leverage | strategy |
|---|---:|---:|---|---|---|---|
| descriptor-validation | 714 | 12.57% | Object model / descriptors | P1 | very-high | shared-refactor |
| descriptor-flags | 507 | 8.92% | Object model / descriptors | P1 | very-high | shared-refactor |
| function-metadata | 406 | 7.15% | Function / class metadata | P1 | very-high | shared-refactor |
| missing-builtin-method | 254 | 4.47% | Builtin exposure / runtime | P1 | high | targeted |
| regexp-exec-test | 252 | 4.44% | RegExp engine | P1 | high | shared-refactor |
| array-callback-iteration | 220 | 3.87% | Array builtins | P2 | high | shared-refactor |
| iterator-protocol-close | 219 | 3.85% | Iterator protocol / language lowering | P1 | high | shared-refactor |
| array-search | 187 | 3.29% | Array builtins | P2 | high | shared-refactor |
| abrupt-completion-propagation | 184 | 3.24% | Runtime abstract operations / VM | P1 | high | shared-refactor |
| species-constructor | 168 | 2.96% | Builtin species / constructors | P1 | high | shared-refactor |
| object-prototype-model | 167 | 2.94% | Object model / prototypes | P1 | high | shared-refactor |
| eval-parser-early-errors | 145 | 2.55% | Parser / eval | P1 | medium-high | targeted |
| array-reduction | 129 | 2.27% | Array builtins | P2 | medium-high | shared-refactor |
| date-prototype-conversion | 118 | 2.08% | Date / time builtins | P2 | medium-high | targeted |
| array-mutation | 95 | 1.67% | Array builtins | P2 | medium-high | shared-refactor |
| function-call-bind | 95 | 1.67% | Function / call / bind | P2 | medium-high | targeted |
| object-enumeration | 94 | 1.65% | Object model / enumeration | P2 | medium-high | targeted |
| regexp-match-semantics | 90 | 1.58% | RegExp engine | P1 | medium-high | shared-refactor |
| vm-stack-imbalance | 87 | 1.53% | Compiler / VM stack discipline | P0 | medium-high | shared-refactor |
| dataview-conversion | 84 | 1.48% | TypedArray / ArrayBuffer / DataView | P1 | medium-high | shared-refactor |

Full 79 families are in the JSON artifact.

## Workstreams

| owner workstream | count | priorities |
|---|---:|---|
| Object model / descriptors | 1221 | P1=1221 |
| Array builtins | 922 | P1=175, P2=740, P3=7 |
| RegExp engine | 460 | P1=342, P2=118 |
| Function / class metadata | 406 | P1=406 |
| Runtime abstract operations / VM | 252 | P1=252 |
| Iterator protocol / language lowering | 219 | P1=219 |
| Object model / prototypes | 208 | P1=208 |
| Builtin species / constructors | 168 | P1=168 |
| Date / time builtins | 165 | P2=160, P1=5 |
| Function / call / bind | 154 | P2=95, P1=59 |
| Parser / eval | 145 | P1=145 |
| String builtins | 112 | P2=95, P1=12, P3=5 |
| TypedArray / ArrayBuffer / DataView | 101 | P2=17, P1=84 |
| Proxy / Reflect | 95 | P1=76, P2=19 |
| Object model / enumeration | 94 | P2=94 |
| Compiler / VM stack discipline | 87 | P0=87 |
| Promise / async runtime | 87 | P1=75, P2=12 |
| String builtins + RegExp | 78 | P2=78 |
| Test262 runner / harness | 75 | P0=75 |
| Language / eval | 68 | P1=68 |
| ES modules | 67 | P1=67 |
| ES modules + Promise | 65 | P2=65 |
| Language / with environments | 52 | P2=52 |
| Class / derived constructors | 42 | P1=42 |
| Collections / weak collections | 38 | P2=38 |
| Test262 runner / fixtures | 36 | P0=36 |
| Language / completion values | 32 | P1=32 |
| Array object model | 29 | P1=20, P2=9 |
| Language / strict mode | 28 | P2=28 |
| Class / function metadata | 25 | P2=25 |
| Runtime abstract operations | 23 | P1=23 |
| Generators / async generators | 22 | P2=22 |
| Test262 runner / module harness | 19 | P0=19 |
| Symbol | 18 | P2=14, P1=4 |
| Parser / generators | 14 | P2=14 |
| Number / Math | 13 | P2=13 |
| Generators / function metadata | 12 | P2=12 |
| Parser / early errors | 9 | P1=9 |
| SharedArrayBuffer / Atomics | 8 | P2=8 |
| Language / lexical environments | 5 | P2=1, P1=4 |
| String / UTF-16 representation | 3 | P1=3 |
| Language / eval + Test262 negative policy | 2 | P1=2 |
| ES modules + Test262 negative policy | 1 | P1=1 |
| Language / strict mode + Test262 negative policy | 1 | P1=1 |
| Runtime semantics + Test262 negative policy | 1 | P1=1 |

## Potentially actionable runtime fixes (P0/P1)

| priority | family | count | owner | recommended change |
|---|---|---:|---|---|
| P0 | vm-stack-imbalance | 87 | Compiler / VM stack discipline | Trace the bytecode/op path that leaves the VM stack unbalanced; fix the common emitter or opcode contract with focused regressions. |
| P0 | harness-helper-missing | 75 | Test262 runner / harness | Inject the missing Test262 helper or correct the runner skip/prelude policy, then rerun the affected subset. |
| P0 | standalone-fixture-execution | 36 | Test262 runner / fixtures | Stop counting *_FIXTURE.js as standalone tests; execute fixtures only through their owning test/module graph. |
| P0 | module-runner-artifact | 19 | Test262 runner / module harness | Resolve virtual module specifiers and module fixture graphs in the runner; do not change module semantics to satisfy runner-only failures. |
| P1 | descriptor-validation | 714 | Object model / descriptors | Centralize ValidateAndApplyPropertyDescriptor and receiver/internal-slot checks; preserve current Proxy and array-length special cases. |
| P1 | descriptor-flags | 507 | Object model / descriptors | Correct writable/enumerable/configurable defaults and transitions at the shared property-definition boundary. |
| P1 | function-metadata | 406 | Function / class metadata | Use one function-metadata initializer for name, length, prototype, arguments, and caller descriptors. |
| P1 | missing-builtin-method | 254 | Builtin exposure / runtime | Expose or implement the missing builtin at the existing prototype/constructor registry; verify descriptors and generic receiver behavior. |
| P1 | regexp-exec-test | 252 | RegExp engine | Align RegExp exec/test and legacy exec Array result construction, index/input fields, and global lastIndex behavior. |
| P1 | iterator-protocol-close | 219 | Iterator protocol / language lowering | Implement GetMethod, iterator-result validation, and IteratorClose in shared helpers used by arrays, collections, destructuring, and loops. |
| P1 | abrupt-completion-propagation | 184 | Runtime abstract operations / VM | Preserve abrupt completions across property creation, callbacks, iterator steps, and constructor paths instead of swallowing them. |
| P1 | species-constructor | 168 | Builtin species / constructors | Route species/newTarget construction through a shared constructor helper with correct fallback and result validation. |
| P1 | object-prototype-model | 167 | Object model / prototypes | Correct Object.prototype fallback, per-instance prototypes, and get/setPrototypeOf invariants in shared object operations. |
| P1 | eval-parser-early-errors | 145 | Parser / eval | Apply the correct eval parse goal and early-error rule; keep this separate from eval completion semantics. |
| P1 | regexp-match-semantics | 90 | RegExp engine | Align RegExp exec/match/replace/split/search result construction and global lastIndex handling in the shared wrapper. |
| P1 | dataview-conversion | 84 | TypedArray / ArrayBuffer / DataView | Share DataView receiver validation, ToIndex/ToNumber conversion, detached checks, and endian read/write helpers. |
| P1 | proxy-invariants | 76 | Proxy / Reflect | Validate trap results and target invariants in shared Proxy internal-method wrappers. |
| P1 | error-class-ordering | 68 | Runtime abstract operations / VM | Align receiver checks, coercion, bounds checks, and error classes with the specification order. |
| P1 | eval-completion | 68 | Language / eval | Preserve eval parse goals, lexical environment, strictness, and completion values through the common eval path. |
| P1 | class-construction | 42 | Class / derived constructors | Correct derived constructor binding initialization, super calls, return override, and this checks in one construction state machine. |
| P1 | function-this-binding | 42 | Function / call / bind | Correct sloppy/strict this substitution and receiver boxing in the shared function-call path. |
| P1 | promise-combinators | 40 | Promise / async runtime | Share Promise all/allSettled/any/race capability, iterator-close, resolve/reject element, and ordering logic. |
| P1 | language-completion | 32 | Language / completion values | Carry statement/update/loop completion values and abrupt overrides through the common lowering path. |
| P1 | promise-then-finally | 28 | Promise / async runtime | Correct then/catch/finally reaction creation, receiver checks, and species capability handling. |
| P1 | module-tdz-live-bindings | 24 | ES modules | Preserve module environment cells and initialization state across instantiation/evaluation cycles. |
| P1 | coercion-order | 23 | Runtime abstract operations | Correct ToPrimitive/ToNumber/ToIndex ordering and Symbol/BigInt error behavior in shared coercion helpers. |
| P1 | module-export-resolution | 22 | ES modules | Centralize ResolveExport/GetExportedNames for star exports, cycles, string names, and ambiguous bindings. |
| P1 | module-namespace | 21 | ES modules | Implement namespace exotic-object internal methods over live module bindings, including TDZ and descriptor invariants. |
| P1 | array-length-index | 20 | Array object model | Correct array length/index canonicalization, 2^32 boundaries, holes, and length descriptor updates at the shared array boundary. |
| P1 | parser-early-errors | 9 | Parser / early errors | Add the specific grammar/early-error rule at parse time; avoid broad parser rewrites for isolated syntax families. |
| P1 | promise-reaction-ordering | 7 | Promise / async runtime | Use one reaction/microtask queue path for then, combinators, finally, and thenable assimilation; preserve species and ordering. |
| P1 | negative-missing-expected-error | 5 | Runtime semantics + Test262 negative policy | Reproduce the missing abrupt completion under strict phase/error-class validation before changing semantics. |
| P1 | lexical-environment | 4 | Language / lexical environments | Create per-iteration bindings and preserve closure/TDZ behavior in the shared lexical-environment implementation. |
| P1 | utf16-code-units | 3 | String / UTF-16 representation | Preserve UTF-16 code units through parser, string storage, indexing, iteration, and wrapper spread; add lone-surrogate regressions. |

## Wave 2 order

### 0. Measurement integrity
- Goal: Make the failure set trustworthy before claiming engine gains.
- Workstreams: Test262 runner / module harness, Test262 runner / harness, Test262 runner / fixtures
- Families: module-runner-artifact, harness-helper-missing, standalone-fixture-execution
- Exit criteria: Zero runner-attributable failures; fixtures excluded from test totals; strict negative phase/class policy enabled.

### 1. Shared semantic primitives
- Goal: Fix cross-cutting operations that unblock many feature lanes.
- Workstreams: Compiler / VM stack discipline, Object model / descriptors, Function / class metadata, Runtime abstract operations, Builtin species / constructors, Iterator protocol / language lowering
- Families: vm-stack-imbalance, descriptor-validation, descriptor-flags, function-metadata, function-this-binding, coercion-order, abrupt-completion-propagation, error-class-ordering, missing-builtin-method, species-constructor, iterator-protocol-close
- Exit criteria: Focused regressions green and direct classified coverage rechecked; no broad refactor without before/after subset evidence.

### 2. High-volume builtin lanes
- Goal: Attack the largest remaining feature clusters with shared helpers.
- Workstreams: Array builtins, Array object model, Object model / prototypes, RegExp engine, String / UTF-16 representation, TypedArray / ArrayBuffer / DataView, SharedArrayBuffer / Atomics
- Families: array-length-index, array-concat-spreadability, array-search, array-reduction, array-callback-iteration, array-mutation, array-copy-flat, array-method-semantics, object-prototype-model, regexp-match-semantics, regexp-exec-test, regexp-unicode-sets, utf16-code-units, dataview-conversion, typedarray-detach-resize, atomics-semantics
- Exit criteria: Category subsets rerun only after Wave 0/1 policy and primitive fixes are stable.

### 3. Async, modules, and language state
- Goal: Handle stateful semantics after shared coercion/descriptor/iterator behavior is stable.
- Workstreams: Promise / async runtime, ES modules, Language / eval, Class / derived constructors, Generators / async generators, Language / lexical environments
- Families: promise-combinators, promise-then-finally, promise-reaction-ordering, module-namespace, module-export-resolution, module-tdz-live-bindings, eval-parser-early-errors, eval-completion, class-construction, generator-state-machine, lexical-environment, identifier-resolution
- Exit criteria: Ordering/TDZ/constructor regressions green with strict negative validation.

### 4. Targeted long tail
- Goal: Finish isolated feature gaps and manually triage low-confidence records.
- Workstreams: Date / time builtins, Number / Math, BigInt, Collections / weak collections, Symbol, Proxy / Reflect, Triage required
- Families: date-parse, date-constructor-timeclip, date-prototype-conversion, string-constructor-coercion, string-regexp-methods, number-coercion, math-builtin, bigint-coercion, collection-method-semantics, symbol-semantics, reflect-semantics, unclassified-other
- Exit criteria: No P3 unclassified records remain; each targeted fix has a focused regression.

## Validation

- Parsed raw and in-scope counts match all 23 scope-audit category rows.
- Category observations: 5746; deduplicated paths: 5682; scope union: 5682.
- Fixture flags: 55 (scope audit 55).
- Negative-expected markers: 5 (scope audit 5).
- Authoritative runner artifacts in failure set: 19.
- Root causes are heuristic classifications, not source-level proofs; low-confidence records require manual reproduction.
- No runtime/report input was modified. No Cargo or Test262 was run.

## Machine-readable artifact

`agents/docs/test262-fail-breakdown-integrated.json` contains canonical categories, dispositions, feature areas, root-cause families, workstreams, actionable fixes, wave order, and validation evidence.
