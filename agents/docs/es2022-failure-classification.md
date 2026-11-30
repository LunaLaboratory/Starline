# ES2022 Test262 failure classification

- generated: 2026/11/30/(utc+9)/21/15/32
- agent: [amane-classify](agents/list/amane-classify.md)(v1)
- worktree: `E:/starail/worktrees/es2022-fail-classify`
- branch: `es2022-fail-classify` (base `integration-round2` @ `0116944e`)
- report source: `dev/bang-runtime/reports/reeval-integrated-20261130`
- engine source recorded by scope audit: `e6b30c1c51887bb693eff40621c21f8c5ebbfe39`
- corpus: `2a1ade303f72d3de80565c921d685222405c32ce`
- manifest SHA-256: `f2cf3112654e1953761c5e33667bd612d10bbb4f324683f5d39f8e7935269e9e`
- method: read-only report/manifest analysis; no Cargo or Test262 execution

> **ES2022 is not claimed.** This report classifies the existing failure set; it does not establish conformance or a pass-rate improvement.

## 1. Reconstructed failure set

All 23 category reports were parsed and intersected with the frozen ES2022 manifest. Category failure observations were deduplicated by test path before classification.

| metric | count |
|---|---|
| Frozen manifest ES2022 in-scope | 47463 |
| Evaluated category union | 17577 |
| Manifest coverage | 37.03% |
| Not evaluated | 29886 |
| Pass | 9562 |
| Skip | 2333 |
| Category failure observations before dedup | 5746 |
| Duplicate observations removed | 64 |
| Deduplicated failures classified | 5682 |

The 64 removed observations are the Atomics paths repeated in TypedArray and Atomics. Canonical category counts assign those paths to Atomics while retaining both source categories in JSON.

### Deduplicated category attribution

| canonical category | failures |
|---|---|
| Array | 1258 |
| Object | 1219 |
| RegExp | 518 |
| String | 332 |
| Date | 324 |
| TypedArray | 257 |
| LanguageEval | 219 |
| Modules | 202 |
| Function | 195 |
| LanguageGenerator | 181 |
| Promise | 175 |
| Collection | 153 |
| Number/Math | 111 |
| LanguageClass | 87 |
| Proxy | 78 |
| LanguageStrict | 75 |
| LanguageIterationEnv | 65 |
| Atomics | 64 |
| Reflect | 53 |
| LanguageWith | 52 |
| Symbol | 38 |
| BigInt | 21 |
| Iterator | 5 |

## 2. Failure origin and policy separation

The following dispositions are mutually exclusive. Flags in JSON are non-exclusive so fixture/runner overlap remains visible.

| disposition | count | representative paths |
|---|---|---|
| genuine_engine_failure | 5547 | `test/built-ins/Map/map.js`; `test/built-ins/Set/set.js`; `test/built-ins/Date/name.js` |
| harness_artifact_candidate | 75 | `test/built-ins/DataView/detached-buffer.js`; `test/built-ins/Atomics/wait/null-bufferdata-throws.js`; `test/built-ins/Atomics/notify/null-bufferdata-throws.js` |
| standalone_fixture | 36 | `test/language/module-code/verify-dfs-a_FIXTURE.js`; `test/language/module-code/verify-dfs-b_FIXTURE.js`; `test/language/module-code/eval-rqstd-once_FIXTURE.js` |
| runner_artifact | 19 | `test/language/module-code/top-level-await/rejection-order_a_FIXTURE.js`; `test/language/module-code/top-level-await/fulfillment-order_a_FIXTURE.js`; `test/language/module-code/top-level-await/rejection-order_setup_FIXTURE.js` |
| approximate_negative_false_pass | 5 | `test/language/eval-code/direct/strict-caller-global.js`; `test/language/global-code/decl-lex-restricted-global.js`; `test/language/eval-code/direct/var-env-global-lex-non-strict.js` |

Non-exclusive flags:

| flag | count |
|---|---|
| Authoritative module runner artifacts in failure set | 19 |
| Additional explicit harness-helper artifact candidates | 75 |
| Standalone *_FIXTURE.js paths | 55 |
| Negative-expected-but-passed records | 5 |

Harness-artifact candidate evidence: $DETACHBUFFER helper missing (75).

The scope audit also reports **884 approximate negative passes** whose phase/error class was not validated. They are outside the 5682 failure set and are not genuine validated passes. The 5 negative-expected-but-passed records are inside the failure set and are separated above.

## 3. Feature areas

| feature area | failures | share | top root causes |
|---|---|---|---|
| Array | 1258 | 22.14% | array-callback-iteration (220), array-search (187), missing-builtin-method (175), array-reduction (129), array-mutation (95) |
| Object | 1219 | 21.45% | descriptor-validation (714), object-prototype-model (167), descriptor-flags (122), object-enumeration (94), missing-builtin-method (41) |
| RegExp | 518 | 9.12% | regexp-exec-test (252), regexp-match-semantics (90), regexp-lastindex (37), regexp-syntax-flags (31), descriptor-flags (24) |
| String | 332 | 5.84% | string-regexp-methods (78), string-method-semantics (55), function-metadata (45), vm-stack-imbalance (33), string-constructor-coercion (25) |
| Date | 324 | 5.70% | descriptor-flags (140), date-prototype-conversion (118), date-constructor-timeclip (29), date-semantics (12), abrupt-completion-propagation (6) |
| DataView / ArrayBuffer | 257 | 4.52% | dataview-conversion (84), harness-helper-missing (71), descriptor-flags (51), species-constructor (16), typedarray-constructor (14) |
| Function | 237 | 4.17% | function-call-bind (95), function-this-binding (42), abrupt-completion-propagation (35), missing-builtin-method (17), error-class-ordering (14) |
| Eval | 219 | 3.85% | eval-parser-early-errors (145), eval-completion (68), descriptor-flags (4), negative-missing-expected-error (2) |
| Modules | 202 | 3.56% | module-top-level-await (65), standalone-fixture-execution (36), module-tdz-live-bindings (24), module-export-resolution (22), module-namespace (21) |
| Generators | 181 | 3.19% | iterator-protocol-close (120), generator-state-machine (22), generator-early-errors (14), generator-prototype-metadata (12), function-metadata (7) |
| Promise / async | 175 | 3.08% | promise-combinators (40), species-constructor (33), descriptor-flags (29), promise-then-finally (28), iterator-protocol-close (14) |
| Collections | 153 | 2.69% | function-metadata (55), collection-method-semantics (38), species-constructor (26), iterator-protocol-close (21), abrupt-completion-propagation (8) |
| Number / Math | 111 | 1.95% | function-metadata (90), number-coercion (13), descriptor-flags (5), error-class-ordering (1), vm-stack-imbalance (1) |
| Class | 87 | 1.53% | class-construction (42), class-definition (25), descriptor-flags (15), function-metadata (5) |
| Proxy | 78 | 1.37% | proxy-invariants (76), species-constructor (2) |
| Lexical environments | 65 | 1.14% | language-completion (32), iterator-protocol-close (22), descriptor-flags (5), lexical-environment (4), vm-stack-imbalance (2) |
| Atomics | 64 | 1.13% | descriptor-flags (25), function-metadata (13), error-class-ordering (10), atomics-semantics (8), harness-helper-missing (4) |
| Reflect | 53 | 0.93% | function-metadata (24), reflect-semantics (19), descriptor-flags (9), species-constructor (1) |
| With | 52 | 0.92% | with-environment (52) |
| Symbol | 38 | 0.67% | symbol-semantics (14), function-metadata (10), abrupt-completion-propagation (5), missing-builtin-method (4), descriptor-flags (3) |
| Strict mode | 30 | 0.53% | strict-mode (28), negative-missing-expected-error (1), descriptor-flags (1) |
| BigInt | 21 | 0.37% | function-metadata (8), descriptor-flags (6), coercion-order (6), abrupt-completion-propagation (1) |
| Iterator | 5 | 0.09% | iterator-protocol-close (5) |
| Identifier resolution | 3 | 0.05% | identifier-resolution (1), coercion-order (1), negative-missing-expected-error (1) |

## 4. Root-cause families

Counts are direct classified coverage, not guaranteed pass deltas. Each family has a proposed owner, priority, fix strategy, and representative paths in the JSON.

| root-cause family | count | share | owner | priority | leverage | strategy |
|---|---|---|---|---|---|---|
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
| string-regexp-methods | 78 | 1.37% | String builtins + RegExp | P2 | medium-high | shared-refactor |
| proxy-invariants | 76 | 1.34% | Proxy / Reflect | P1 | medium-high | shared-refactor |
| harness-helper-missing | 75 | 1.32% | Test262 runner / harness | P0 | medium-high | targeted |
| error-class-ordering | 68 | 1.20% | Runtime abstract operations / VM | P1 | medium-high | shared-refactor |
| eval-completion | 68 | 1.20% | Language / eval | P1 | medium-high | shared-refactor |
| module-top-level-await | 65 | 1.14% | ES modules + Promise | P2 | medium-high | targeted |
| string-method-semantics | 55 | 0.97% | String builtins | P2 | medium-high | targeted |
| with-environment | 52 | 0.92% | Language / with environments | P2 | medium-high | targeted |
| class-construction | 42 | 0.74% | Class / derived constructors | P1 | medium | shared-refactor |
| function-this-binding | 42 | 0.74% | Function / call / bind | P1 | medium | shared-refactor |
| promise-combinators | 40 | 0.70% | Promise / async runtime | P1 | medium | shared-refactor |
| collection-method-semantics | 38 | 0.67% | Collections / weak collections | P2 | medium | targeted |
| regexp-lastindex | 37 | 0.65% | RegExp engine | P2 | medium | targeted |
| standalone-fixture-execution | 36 | 0.63% | Test262 runner / fixtures | P0 | medium | targeted |
| language-completion | 32 | 0.56% | Language / completion values | P1 | medium | shared-refactor |
| array-concat-spreadability | 31 | 0.55% | Array builtins | P2 | medium | targeted |
| regexp-syntax-flags | 31 | 0.55% | RegExp engine | P2 | medium | targeted |
| date-constructor-timeclip | 29 | 0.51% | Date / time builtins | P2 | medium | shared-refactor |
| promise-then-finally | 28 | 0.49% | Promise / async runtime | P1 | medium | shared-refactor |
| strict-mode | 28 | 0.49% | Language / strict mode | P2 | medium | targeted |
| array-copy-flat | 26 | 0.46% | Array builtins | P2 | medium | shared-refactor |
| class-definition | 25 | 0.44% | Class / function metadata | P2 | medium | targeted |
| string-constructor-coercion | 25 | 0.44% | String builtins | P2 | medium | shared-refactor |
| array-callback-this | 24 | 0.42% | Array builtins | P2 | medium | targeted |
| module-tdz-live-bindings | 24 | 0.42% | ES modules | P1 | medium | shared-refactor |
| coercion-order | 23 | 0.40% | Runtime abstract operations | P1 | medium | shared-refactor |
| generator-state-machine | 22 | 0.39% | Generators / async generators | P2 | medium | shared-refactor |
| module-export-resolution | 22 | 0.39% | ES modules | P1 | medium | shared-refactor |
| module-namespace | 21 | 0.37% | ES modules | P1 | medium | shared-refactor |
| regexp-named-groups | 21 | 0.37% | RegExp engine | P2 | medium | targeted |
| array-length-index | 20 | 0.35% | Array object model | P1 | medium | shared-refactor |
| regexp-flags-accessors | 20 | 0.35% | RegExp engine | P2 | medium | targeted |
| module-runner-artifact | 19 | 0.33% | Test262 runner / module harness | P0 | medium | targeted |
| reflect-semantics | 19 | 0.33% | Proxy / Reflect | P2 | medium | targeted |
| array-method-semantics | 18 | 0.32% | Array builtins | P2 | medium | targeted |
| string-search-methods | 15 | 0.26% | String builtins | P2 | medium | targeted |
| generator-early-errors | 14 | 0.25% | Parser / generators | P2 | low | targeted |
| symbol-semantics | 14 | 0.25% | Symbol | P2 | low | targeted |
| typedarray-constructor | 14 | 0.25% | TypedArray / ArrayBuffer / DataView | P2 | low | targeted |
| number-coercion | 13 | 0.23% | Number / Math | P2 | low | targeted |
| date-semantics | 12 | 0.21% | Date / time builtins | P2 | low | targeted |
| generator-prototype-metadata | 12 | 0.21% | Generators / function metadata | P2 | low | targeted |
| promise-resolve-reject | 12 | 0.21% | Promise / async runtime | P2 | low | targeted |
| array-construction | 10 | 0.18% | Array builtins | P2 | low | targeted |
| parser-early-errors | 9 | 0.16% | Parser / early errors | P1 | low | targeted |
| atomics-semantics | 8 | 0.14% | SharedArrayBuffer / Atomics | P2 | low | shared-refactor |
| regexp-match-indices | 8 | 0.14% | RegExp engine | P2 | low | targeted |
| array-constructor-model | 7 | 0.12% | Array object model | P2 | low | targeted |
| array-tostring-locale | 7 | 0.12% | Array builtins | P3 | low | targeted |
| promise-reaction-ordering | 7 | 0.12% | Promise / async runtime | P1 | low | shared-refactor |
| negative-missing-expected-error | 5 | 0.09% | Runtime semantics + Test262 negative policy | P1 | low | targeted |
| string-normalization-locale | 5 | 0.09% | String builtins | P3 | low | targeted |
| lexical-environment | 4 | 0.07% | Language / lexical environments | P1 | low | shared-refactor |
| typedarray-method-semantics | 3 | 0.05% | TypedArray / ArrayBuffer / DataView | P2 | low | targeted |
| utf16-code-units | 3 | 0.05% | String / UTF-16 representation | P1 | low | shared-refactor |
| array-holes | 2 | 0.04% | Array object model | P2 | low | shared-refactor |
| date-parse | 1 | 0.02% | Date / time builtins | P2 | low | targeted |
| identifier-resolution | 1 | 0.02% | Language / lexical environments | P2 | low | shared-refactor |
| regexp-dotall | 1 | 0.02% | RegExp engine | P2 | low | targeted |

### Representative paths for the largest families

#### descriptor-validation (714)

- Owner: Object model / descriptors
- Priority / leverage: P1 / very-high
- Proposed change: Centralize ValidateAndApplyPropertyDescriptor and receiver/internal-slot checks; preserve current Proxy and array-length special cases.
- Representative paths:
  - `test/built-ins/Object/defineProperty/name.js`
  - `test/built-ins/Object/defineProperties/name.js`
  - `test/built-ins/Object/defineProperty/15.2.3.6-1.js`
  - `test/built-ins/Object/defineProperty/15.2.3.6-1-1.js`

#### descriptor-flags (507)

- Owner: Object model / descriptors
- Priority / leverage: P1 / very-high
- Proposed change: Correct writable/enumerable/configurable defaults and transitions at the shared property-definition boundary.
- Representative paths:
  - `test/built-ins/Date/name.js`
  - `test/built-ins/Array/name.js`
  - `test/built-ins/Array/of/of.js`
  - `test/built-ins/BigInt/name.js`

#### function-metadata (406)

- Owner: Function / class metadata
- Priority / leverage: P1 / very-high
- Proposed change: Use one function-metadata initializer for name, length, prototype, arguments, and caller descriptors.
- Representative paths:
  - `test/built-ins/Symbol/name.js`
  - `test/built-ins/Array/of/name.js`
  - `test/built-ins/DataView/name.js`
  - `test/built-ins/Date/UTC/name.js`

#### missing-builtin-method (254)

- Owner: Builtin exposure / runtime
- Priority / leverage: P1 / high
- Proposed change: Expose or implement the missing builtin at the existing prototype/constructor registry; verify descriptors and generic receiver behavior.
- Representative paths:
  - `test/built-ins/Function/S15.3_A3_T1.js`
  - `test/built-ins/Function/S15.3_A3_T2.js`
  - `test/built-ins/Function/S15.3_A3_T3.js`
  - `test/built-ins/Function/S15.3_A3_T4.js`

#### regexp-exec-test (252)

- Owner: RegExp engine
- Priority / leverage: P1 / high
- Proposed change: Align RegExp exec/test and legacy exec Array result construction, index/input fields, and global lastIndex behavior.
- Representative paths:
  - `test/built-ins/RegExp/S15.10.2.3_A1_T1.js`
  - `test/built-ins/RegExp/S15.10.2.3_A1_T2.js`
  - `test/built-ins/RegExp/S15.10.2.3_A1_T3.js`
  - `test/built-ins/RegExp/S15.10.2.3_A1_T4.js`

#### array-callback-iteration (220)

- Owner: Array builtins
- Priority / leverage: P2 / high
- Proposed change: Share map/filter/forEach/every/some callback invocation, thisArg, HasProperty/Get, and species result creation.
- Representative paths:
  - `test/built-ins/Array/prototype/map/create-proxy.js`
  - `test/built-ins/Array/prototype/map/15.4.4.19-1-1.js`
  - `test/built-ins/Array/prototype/map/15.4.4.19-1-2.js`
  - `test/built-ins/Array/prototype/map/15.4.4.19-1-3.js`

#### iterator-protocol-close (219)

- Owner: Iterator protocol / language lowering
- Priority / leverage: P1 / high
- Proposed change: Implement GetMethod, iterator-result validation, and IteratorClose in shared helpers used by arrays, collections, destructuring, and loops.
- Representative paths:
  - `test/built-ins/Array/from/iter-adv-err.js`
  - `test/built-ins/Map/iterator-next-failure.js`
  - `test/built-ins/Array/from/iter-map-fn-err.js`
  - `test/built-ins/Map/iterator-value-failure.js`

#### array-search (187)

- Owner: Array builtins
- Priority / leverage: P2 / high
- Proposed change: Share Array indexOf/lastIndexOf/includes/find traversal with correct length, fromIndex, holes, and callback receiver semantics.
- Representative paths:
  - `test/built-ins/Array/prototype/includes/get-prop.js`
  - `test/built-ins/Array/prototype/indexOf/15.4.4.14-1-1.js`
  - `test/built-ins/Array/prototype/indexOf/15.4.4.14-1-2.js`
  - `test/built-ins/Array/prototype/indexOf/15.4.4.14-1-3.js`

#### abrupt-completion-propagation (184)

- Owner: Runtime abstract operations / VM
- Priority / leverage: P1 / high
- Proposed change: Preserve abrupt completions across property creation, callbacks, iterator steps, and constructor paths instead of swallowing them.
- Representative paths:
  - `test/built-ins/Function/15.3.5-1gs.js`
  - `test/built-ins/Function/15.3.5-2gs.js`
  - `test/built-ins/String/symbol-wrapping.js`
  - `test/built-ins/Function/15.3.5.4_2-1gs.js`

#### species-constructor (168)

- Owner: Builtin species / constructors
- Priority / leverage: P1 / high
- Proposed change: Route species/newTarget construction through a shared constructor helper with correct fallback and result validation.
- Representative paths:
  - `test/built-ins/Map/undefined-newtarget.js`
  - `test/built-ins/Array/from/iter-cstm-ctor.js`
  - `test/built-ins/Map/Symbol.species/length.js`
  - `test/built-ins/Map/proto-from-ctor-realm.js`

#### object-prototype-model (167)

- Owner: Object model / prototypes
- Priority / leverage: P1 / high
- Proposed change: Correct Object.prototype fallback, per-instance prototypes, and get/setPrototypeOf invariants in shared object operations.
- Representative paths:
  - `test/built-ins/Object/create/15.2.3.5-4-5.js`
  - `test/built-ins/Object/create/15.2.3.5-4-6.js`
  - `test/built-ins/Object/create/15.2.3.5-4-12.js`
  - `test/built-ins/Object/create/15.2.3.5-4-13.js`

#### eval-parser-early-errors (145)

- Owner: Parser / eval
- Priority / leverage: P1 / medium-high
- Proposed change: Apply the correct eval parse goal and early-error rule; keep this separate from eval completion semantics.
- Representative paths:
  - `test/language/eval-code/indirect/super-call.js`
  - `test/language/eval-code/direct/new.target-fn.js`
  - `test/language/eval-code/direct/super-call-fn.js`
  - `test/language/eval-code/direct/parse-failure-3.js`

#### array-reduction (129)

- Owner: Array builtins
- Priority / leverage: P2 / medium-high
- Proposed change: Share reduce/reduceRight traversal, accumulator initialization, holes, and abrupt-completion handling.
- Representative paths:
  - `test/built-ins/Array/prototype/reduce/15.4.4.21-1-1.js`
  - `test/built-ins/Array/prototype/reduce/15.4.4.21-1-2.js`
  - `test/built-ins/Array/prototype/reduce/15.4.4.21-1-3.js`
  - `test/built-ins/Array/prototype/reduce/15.4.4.21-1-4.js`

#### date-prototype-conversion (118)

- Owner: Date / time builtins
- Priority / leverage: P2 / medium-high
- Proposed change: Correct the specific Date getter/setter/to* conversion or local/UTC field mapping.
- Representative paths:
  - `test/built-ins/Date/prototype/toJSON/builtin.js`
  - `test/built-ins/Date/prototype/toJSON/to-object.js`
  - `test/built-ins/Date/prototype/toJSON/non-finite.js`
  - `test/built-ins/Date/prototype/toUTCString/format.js`

#### array-mutation (95)

- Owner: Array builtins
- Priority / leverage: P2 / medium-high
- Proposed change: Share Array mutation methods' length/coercion, property transfer, and abrupt-completion rules.
- Representative paths:
  - `test/built-ins/Array/prototype/sort/bug_596_1.js`
  - `test/built-ins/Array/prototype/sort/bug_596_2.js`
  - `test/built-ins/Array/prototype/push/S15.4.4.7_A3.js`
  - `test/built-ins/Array/prototype/pop/S15.4.4.6_A2_T1.js`

## 5. Common causes with high leverage

- **descriptor-validation — 714 direct failures (very-high)**: Centralize ValidateAndApplyPropertyDescriptor and receiver/internal-slot checks; preserve current Proxy and array-length special cases.
- **descriptor-flags — 507 direct failures (very-high)**: Correct writable/enumerable/configurable defaults and transitions at the shared property-definition boundary.
- **function-metadata — 406 direct failures (very-high)**: Use one function-metadata initializer for name, length, prototype, arguments, and caller descriptors.
- **regexp-exec-test — 252 direct failures (high)**: Align RegExp exec/test and legacy exec Array result construction, index/input fields, and global lastIndex behavior.
- **array-callback-iteration — 220 direct failures (high)**: Share map/filter/forEach/every/some callback invocation, thisArg, HasProperty/Get, and species result creation.
- **iterator-protocol-close — 219 direct failures (high)**: Implement GetMethod, iterator-result validation, and IteratorClose in shared helpers used by arrays, collections, destructuring, and loops.
- **array-search — 187 direct failures (high)**: Share Array indexOf/lastIndexOf/includes/find traversal with correct length, fromIndex, holes, and callback receiver semantics.
- **abrupt-completion-propagation — 184 direct failures (high)**: Preserve abrupt completions across property creation, callbacks, iterator steps, and constructor paths instead of swallowing them.
- **species-constructor — 168 direct failures (high)**: Route species/newTarget construction through a shared constructor helper with correct fallback and result validation.
- **object-prototype-model — 167 direct failures (high)**: Correct Object.prototype fallback, per-instance prototypes, and get/setPrototypeOf invariants in shared object operations.
- **array-reduction — 129 direct failures (medium-high)**: Share reduce/reduceRight traversal, accumulator initialization, holes, and abrupt-completion handling.
- **array-mutation — 95 direct failures (medium-high)**: Share Array mutation methods' length/coercion, property transfer, and abrupt-completion rules.
- **regexp-match-semantics — 90 direct failures (medium-high)**: Align RegExp exec/match/replace/split/search result construction and global lastIndex handling in the shared wrapper.
- **vm-stack-imbalance — 87 direct failures (medium-high)**: Trace the bytecode/op path that leaves the VM stack unbalanced; fix the common emitter or opcode contract with focused regressions.
- **dataview-conversion — 84 direct failures (medium-high)**: Share DataView receiver validation, ToIndex/ToNumber conversion, detached checks, and endian read/write helpers.
- **string-regexp-methods — 78 direct failures (medium-high)**: Route String match/matchAll/replace/replaceAll/search/split through the shared RegExp method protocol.
- **proxy-invariants — 76 direct failures (medium-high)**: Validate trap results and target invariants in shared Proxy internal-method wrappers.
- **error-class-ordering — 68 direct failures (medium-high)**: Align receiver checks, coercion, bounds checks, and error classes with the specification order.
- **eval-completion — 68 direct failures (medium-high)**: Preserve eval parse goals, lexical environment, strictness, and completion values through the common eval path.
- **class-construction — 42 direct failures (medium)**: Correct derived constructor binding initialization, super calls, return override, and this checks in one construction state machine.
- **function-this-binding — 42 direct failures (medium)**: Correct sloppy/strict this substitution and receiver boxing in the shared function-call path.
- **promise-combinators — 40 direct failures (medium)**: Share Promise all/allSettled/any/race capability, iterator-close, resolve/reject element, and ordering logic.
- **language-completion — 32 direct failures (medium)**: Carry statement/update/loop completion values and abrupt overrides through the common lowering path.
- **date-constructor-timeclip — 29 direct failures (medium)**: Share Date constructor/UTC argument coercion, component defaults, and TimeClip calculations.
- **promise-then-finally — 28 direct failures (medium)**: Correct then/catch/finally reaction creation, receiver checks, and species capability handling.
- **array-copy-flat — 26 direct failures (medium)**: Share slice/flat/flatMap/join length, hole, and species behavior where applicable.
- **string-constructor-coercion — 25 direct failures (medium)**: Share String constructor/fromCharCode ToString and wrapper-object coercion behavior.
- **module-tdz-live-bindings — 24 direct failures (medium)**: Preserve module environment cells and initialization state across instantiation/evaluation cycles.
- **coercion-order — 23 direct failures (medium)**: Correct ToPrimitive/ToNumber/ToIndex ordering and Symbol/BigInt error behavior in shared coercion helpers.
- **generator-state-machine — 22 direct failures (medium)**: Align generator next/return/throw state transitions and finally handling with the shared generator state machine.
- **module-export-resolution — 22 direct failures (medium)**: Centralize ResolveExport/GetExportedNames for star exports, cycles, string names, and ambiguous bindings.
- **module-namespace — 21 direct failures (medium)**: Implement namespace exotic-object internal methods over live module bindings, including TDZ and descriptor invariants.
- **array-length-index — 20 direct failures (medium)**: Correct array length/index canonicalization, 2^32 boundaries, holes, and length descriptor updates at the shared array boundary.

These are candidates for one shared change because the same abstract operation or object-model boundary appears across feature areas. The count is an upper bound on direct coverage; a rerun is required to measure actual passes and regressions.

## 6. Targeted fixes safer than broad refactors

- **missing-builtin-method (254)**: Expose or implement the missing builtin at the existing prototype/constructor registry; verify descriptors and generic receiver behavior.
- **eval-parser-early-errors (145)**: Apply the correct eval parse goal and early-error rule; keep this separate from eval completion semantics.
- **date-prototype-conversion (118)**: Correct the specific Date getter/setter/to* conversion or local/UTC field mapping.
- **function-call-bind (95)**: Correct Function call/apply/bind/construct receiver, newTarget, or argument behavior.
- **object-enumeration (94)**: Correct own-key ordering, enumerable filtering, and Object.assign/fromEntries/values/entries behavior.
- **harness-helper-missing (75)**: Inject the missing Test262 helper or correct the runner skip/prelude policy, then rerun the affected subset.
- **module-top-level-await (65)**: Correct TLA grammar/evaluation and Promise integration for the specific dependency/order case.
- **string-method-semantics (55)**: Correct the specific String method's receiver, code-unit, regexp, or replacement behavior.
- **with-environment (52)**: Correct with-object environment lookup and HasBinding/GetMutableBinding behavior.
- **collection-method-semantics (38)**: Correct the specific Map/Set/Weak collection method, receiver, key, or iterator behavior.
- **regexp-lastindex (37)**: Correct global/sticky lastIndex read/write and failure reset in the exec wrapper.
- **standalone-fixture-execution (36)**: Stop counting *_FIXTURE.js as standalone tests; execute fixtures only through their owning test/module graph.
- **array-concat-spreadability (31)**: Implement IsConcatSpreadable and array-like length/index traversal in the concat-specific path.
- **regexp-syntax-flags (31)**: Correct the specific RegExp syntax/flag validation case.
- **strict-mode (28)**: Correct the specific strict directive, this, arguments, or restricted-property rule.
- **class-definition (25)**: Correct the specific class element/prototype/constructor definition rule.
- **array-callback-this (24)**: Pass the specified thisArg and preserve strict/sloppy callback receiver behavior.
- **regexp-named-groups (21)**: Correct named-capture mapping and groups object creation without changing the core matcher.
- **regexp-flags-accessors (20)**: Correct RegExp flag accessor values and descriptors from the compiled pattern state.
- **module-runner-artifact (19)**: Resolve virtual module specifiers and module fixture graphs in the runner; do not change module semantics to satisfy runner-only failures.
- **reflect-semantics (19)**: Correct the specific Reflect operation's coercion, receiver, or return-value contract.
- **array-method-semantics (18)**: Correct the specific Array method's length, callback, property-access, or result behavior.
- **string-search-methods (15)**: Correct includes/indexOf/lastIndexOf/startsWith/endsWith position and code-unit coercion.
- **generator-early-errors (14)**: Add the specific generator grammar/early-error rule without rewriting generator execution.
- **symbol-semantics (14)**: Correct Symbol registry, description, well-known, wrapper, or property-key behavior.
- **typedarray-constructor (14)**: Correct TypedArray constructor/newTarget argument and internal-slot initialization.
- **number-coercion (13)**: Correct Number conversion/classification for the failing edge case.
- **date-semantics (12)**: Correct Date parse/UTC/time-clip/coercion behavior for the failing case.
- **generator-prototype-metadata (12)**: Correct generator function prototype/name/length/Symbol.toStringTag descriptors and relationships.
- **promise-resolve-reject (12)**: Correct Promise.resolve/reject constructor, newTarget, and thenable assimilation behavior.
- **array-construction (10)**: Correct Array.from/fromAsync/of constructor, mapping, length, and property-creation order.
- **parser-early-errors (9)**: Add the specific grammar/early-error rule at parse time; avoid broad parser rewrites for isolated syntax families.
- **regexp-match-indices (8)**: Populate match indices arrays and descriptors from captured spans in the existing match result path.
- **array-constructor-model (7)**: Correct legacy Array constructor/prototype/object-model behavior for the isolated case.
- **array-tostring-locale (7)**: Correct Array toString/join/toLocaleString delegation for the specific edge case.
- **negative-missing-expected-error (5)**: Reproduce the missing abrupt completion under strict phase/error-class validation before changing semantics.
- **string-normalization-locale (5)**: Correct normalize/localeCompare behavior for the specific form or locale edge.
- **typedarray-method-semantics (3)**: Correct the specific TypedArray method's receiver, callback, element conversion, or result creation behavior.
- **date-parse (1)**: Correct Date.parse grammar and time-value calculation for the failing input.
- **regexp-dotall (1)**: Make dotAll matching include line terminators in the existing matcher.

Prefer targeted changes for isolated parser rules, missing builtins, Date/Number/BigInt edges, named RegExp groups, and runner policy. Broad rewrites of the VM, parser, RegExp matcher, or module evaluator should wait for a reproducible shared failure and before/after subset evidence.

## 7. Recommended Wave 2 order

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

## 8. Validation and limitations

- Parsed raw and in-scope counts match all 23 scope-audit category rows.
- Category observations: 5746; deduplicated paths: 5682; scope union: 5682.
- Fixture flags: 55 (scope audit 55).
- Negative-expected markers: 5 (scope audit 5).
- Authoritative runner artifacts in the failure set: 19 (22 raw report artifacts; 22 scope-audit raw total; the remainder are out of ES2022 scope).
- Manifest SHA-256 matches the scope audit.
- Every failure has one feature area, root-cause family, owner, priority, disposition, confidence, and evidence excerpt.
- Root causes are heuristic classifications, not source-level proofs; low-confidence records require manual reproduction.
- Additional harness-artifact candidates are explicitly flagged and are not silently removed from the authoritative total.
- No runtime/report input was modified. No Cargo or Test262 was run. No push was performed.

## 9. Machine-readable artifact

`dev/bang-runtime/reports/reeval-integrated-20261130/test262-failure-classification.json` contains all 5,682 deduplicated failure records, aggregate counts, representative paths, proposed owners, priorities, leverage estimates, Wave 2 order, and validation evidence.
