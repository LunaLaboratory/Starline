# Coverage wave1 uncategorized fail deep dive

- generated: 2026/12/02/(utc+9)
- agent: [flash32-12](agents/list/flash32-12.md)(v1)
- worktree: `E:/starail/worktrees/flash32-12-uncategorized-deep-dive`, branch `flash32/12-uncategorized-deep-dive` (base `1efac01f`)
- source: `agents/docs/test262-fail-breakdown-coverage.json` + `dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/raw/*.tsv`
- snapshot: the 9,556-fail coverage-wave1 run, recovered from commit `1bd4e7ff`
- classifier reference: `agents/temp/classify.py` (integration-round2 worktree)
- method: read-only report analysis; no Cargo, no Test262 execution, no engine changes

> ES2022 is not claimed. This report re-analyzes the existing failure set; it does not establish conformance.

## 1. Scope and verification

The published breakdown classified 9,556 fail rows into 20 root-cause families; 1,716 (17.96%) were labelled `uncategorized`. The current working-tree raw TSVs were regenerated at HEAD (12,581 fails), so the exact snapshot that produced the published breakdown was recovered from commit `1bd4e7ff`. The published coarse classifier was then reproduced verbatim from `agents/temp/classify.py`.

| metric | value |
|---|---:|
| coverage-wave1 fail rows | 9556 |
| uncategorized fails | 1716 |
| uncategorized share | 17.96% |
| distinct details | 746 |
| distinct paths | 1716 |
| coarse families reproduced | 20/20 exact |
| new families identified | 14 |
| sub-families identified | 18 |

All 20 published family counts were reproduced exactly (temporal-missing-builtin 3505, negative-missing-expected-error 1615, descriptor-flags 820, ... uncategorized 1716), confirming the recovered snapshot and classifier are the ones behind the published breakdown.

## 2. Composition of the uncategorized bucket

### By reason

| reason | count |
|---|---:|
| exit:1 | 1678 |
| timeout | 32 |
| negative:expected-error | 5 |
| exit:134 | 1 |

### By category

| category | count |
|---|---:|
| 04-language-expressions | 558 |
| 09-staging | 304 |
| 05-language-statements | 283 |
| 03-builtins-remaining | 184 |
| 07-annexb | 164 |
| 08-intl402 | 100 |
| 06-language-other | 82 |
| 10-harness | 36 |
| 02-typedarray-constructors | 4 |
| 01-temporal | 1 |

### By path area

| area | count |
|---|---:|
| test/language | 923 |
| test/staging | 304 |
| test/built-ins | 189 |
| test/annexB | 164 |
| test/intl402 | 100 |
| test/harness | 36 |

The bucket is dominated by `test/language` (923) and `test/staging` (304); the coarse classifier had no rule for most language-level assertion and parser failures.

## 3. New families

Ordered, mutually exclusive detail/path rules; each row is assigned to the first matching family.

| new family | count | share% | inferred cause | suggested workstream |
|---|---:|---:|---|---|
| samevalue-value-mismatch | 919 | 53.55 | assert.sameValue observed a different actual value: uninitialized/missing bindings, object identity, function/class name metadata and operator results. | Values / bindings / operators |
| test262-assert-helper | 348 | 20.28 | Failures raised inside Test262 assertion helpers other than the standard "Expected X but got / was not thrown" pattern: scope/property content, legacy #N narratives, isConstructor. | Harness / object enumeration / coercion |
| assert-property-or-flag | 114 | 6.64 | assert failed: on own-property presence / configurability / side-effect counts whose detail omits the word "descriptor", so the coarse descriptor rule missed them. | Object model / descriptors |
| residual-other | 83 | 4.84 | Heterogeneous long-tail: assert.notSameValue, Proxy ownKeys, doubly-wrapped exceptions, thrown objects. Needs per-path triage. | Triage backlog |
| object-api-type-error | 65 | 3.79 | Object.getOwnPropertyDescriptor / Object.defineProperty / Object.getPrototypeOf applied to undefined or null; missing spec ToObject guard. | Object model / ToObject guards |
| private-field-property-key | 37 | 2.16 | Invalid property keys, Symbol to string conversion, set/delete property on primitives and private members on non-objects. | Property keys / private elements |
| harness-category | 36 | 2.10 | Failures in test/harness assert-* self-tests; harness assertion semantics themselves are exercised. | Harness |
| timeout-or-crash | 33 | 1.92 | 32 timeouts plus one exit:134, concentrated in spread/call/new iterator error paths; a possible non-terminating abrupt-completion path. | Runtime stability / iterators |
| constructor-instanceof | 29 | 1.69 | Reflect.construct target not a constructor, instanceof RHS not callable, isConstructor on non-function. | Functions / constructors |
| parser-early-missed | 23 | 1.34 | Early errors not covered by the coarse "未対応" rule: new.target outside a function, undefined labels, unexpected identifier in strict code. | Parser / early errors |
| toobject-coercion | 11 | 0.64 | ToPrimitive @@toPrimitive abrupt completion, BigInt serialization, and ToObject on non-object targets. | Coercion / ToObject |
| super-context | 9 | 0.52 | super() in a non-derived constructor and super property access across arrow/eval boundaries. | Classes / super |
| negative-expected-error | 5 | 0.29 | negative:expected-error records with empty detail in switch lexical-scope tests; policy/negative-validation residue. | Harness / negative validation |
| thrown-misc | 4 | 0.23 | Thrown non-Error values ([object Object], ex1) escaping to the runner. | Triage backlog |

### Top new families in detail

#### samevalue-value-mismatch (919, 53.55%)

- inferred cause: assert.sameValue observed a different actual value: uninitialized/missing bindings, object identity, function/class name metadata and operator results.
- suggested workstream: Values / bindings / operators
- top details:
  - `bang error: assert.sameValue failed: 0 !== 1 ()` (66)
  - `bang error: assert.sameValue failed: function !== 123 (value is not updated following evaluation)` (56)
  - `bang error: assert.sameValue failed: undefined !== 23 ()` (51)
  - `bang error: assert.sameValue failed: 3 !== 42 ()` (51)
  - `bang error: assert.sameValue failed: 4 !== undefined ()` (51)
- representative paths:
  - `test/built-ins/Temporal/prop-desc.js`
  - `test/built-ins/TypedArrayConstructors/internals/Set/key-is-out-of-bounds-receiver-is-proto.js`
  - `test/built-ins/AggregateError/errors-iterabletolist.js`
  - `test/built-ins/AggregateError/is-a-constructor.js`
  - `test/built-ins/AggregateError/message-undefined-no-prop.js`

#### test262-assert-helper (348, 20.28%)

- inferred cause: Failures raised inside Test262 assertion helpers other than the standard "Expected X but got / was not thrown" pattern: scope/property content, legacy #N narratives, isConstructor.
- suggested workstream: Harness / object enumeration / coercion
- top details:
  - `bang error: 捕捉されなかった例外: Test262Error: isConstructor invoked with a non-function value` (18)
  - `bang error: 捕捉されなかった例外: Test262Error: Actual ["a", "b", "constructor"] and expected ["constructor", "a", "b"] should have the same contents` (12)
  - `bang error: 捕捉されなかった例外: Test262Error: ` (11)
  - `bang error: 捕捉されなかった例外: Test262Error: #1: scope.x === 2. Actual: undefined` (6)
  - `bang error: 捕捉されなかった例外: Test262Error: Actual ["a", "accessor", "b"] and expected ["accessor", "a", "b"] should have the same contents` (6)
- representative paths:
  - `test/built-ins/Error/constructor.js`
  - `test/built-ins/Error/prototype/toString/15.11.4.4-8-2.js`
  - `test/built-ins/GeneratorPrototype/next/not-a-constructor.js`
  - `test/built-ins/GeneratorPrototype/return/not-a-constructor.js`
  - `test/built-ins/GeneratorPrototype/throw/not-a-constructor.js`

#### assert-property-or-flag (114, 6.64%)

- inferred cause: assert failed: on own-property presence / configurability / side-effect counts whose detail omits the word "descriptor", so the coarse descriptor rule missed them.
- suggested workstream: Object model / descriptors
- top details:
  - `bang error: assert failed: ` (32)
  - `bang error: assert failed: static configurability mismatch` (4)
  - `bang error: assert failed: Symbol(Symbol.toStringTag) should be an own property` (4)
  - `bang error: assert failed: length configurability mismatch` (3)
  - `bang error: assert failed: 2 should be an own property` (2)
- representative paths:
  - `test/built-ins/TypedArrayConstructors/BigInt64Array/prop-desc.js`
  - `test/built-ins/TypedArrayConstructors/BigUint64Array/prop-desc.js`
  - `test/built-ins/TypedArrayConstructors/internals/Set/key-is-out-of-bounds-receiver-is-not-object.js`
  - `test/built-ins/AggregateError/prop-desc.js`
  - `test/built-ins/Boolean/S15.6.3_A2.js`

#### residual-other (83, 4.84%)

- inferred cause: Heterogeneous long-tail: assert.notSameValue, Proxy ownKeys, doubly-wrapped exceptions, thrown objects. Needs per-path triage.
- suggested workstream: Triage backlog
- top details:
  - `bang error: 捕捉されなかった例外: TypeError: Assignment to constant variable 'C'` (5)
  - `bang error: 捕捉されなかった例外: ReferenceError: Cannot access 'arguments' before initialization` (2)
  - `bang error: 捕捉されなかった例外: RangeError: Numeric option out of range` (2)
  - `bang error: await は async function の外では使えない` (2)
  - `bang error: 捕捉されなかった例外: TypeError: Function.prototype method called on a non-callable` (2)
- representative paths:
  - `test/built-ins/GeneratorPrototype/throw/from-state-completed.js`
  - `test/built-ins/Infinity/S15.1.1.2_A2_T2.js`
  - `test/built-ins/Infinity/S15.1.1.2_A4.js`
  - `test/built-ins/JSON/parse/reviver-array-delete-err.js`
  - `test/built-ins/JSON/parse/reviver-object-own-keys-err.js`

#### object-api-type-error (65, 3.79%)

- inferred cause: Object.getOwnPropertyDescriptor / Object.defineProperty / Object.getPrototypeOf applied to undefined or null; missing spec ToObject guard.
- suggested workstream: Object model / ToObject guards
- top details:
  - `bang error: 捕捉されなかった例外: TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object` (47)
  - `bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed` (16)
  - `bang error: 捕捉されなかった例外: TypeError: Object.getPrototypeOf: Cannot convert undefined or null to object` (1)
  - `bang error: 捕捉されなかった例外: TypeError: 捕捉されなかった例外: TypeError: Object.defineProperty failed` (1)
- representative paths:
  - `test/built-ins/AsyncFunction/AsyncFunction-is-subclass.js`
  - `test/built-ins/AsyncFunction/AsyncFunction-length.js`
  - `test/built-ins/AsyncFunction/AsyncFunction-name.js`
  - `test/built-ins/AsyncFunction/AsyncFunction-prototype.js`
  - `test/built-ins/AsyncGeneratorPrototype/Symbol.toStringTag.js`

#### private-field-property-key (37, 2.16%)

- inferred cause: Invalid property keys, Symbol to string conversion, set/delete property on primitives and private members on non-objects.
- suggested workstream: Property keys / private elements
- top details:
  - `bang error: TypeError: Cannot delete property` (6)
  - `bang error: ToPropertyKey: non-primitive Symbol(100)` (4)
  - `bang error: 捕捉されなかった例外: TypeError: Cannot add private member #f to a non-object` (3)
  - `bang error: 捕捉されなかった例外: TypeError: Cannot set property on Undefined` (2)
  - `bang error: TypeError: Cannot convert a Symbol value to a string` (2)
- representative paths:
  - `test/built-ins/AsyncFunction/AsyncFunction-is-extensible.js`
  - `test/built-ins/Boolean/prototype/S15.6.3.1_A3.js`
  - `test/built-ins/JSON/stringify/replacer-array-string-object.js`
  - `test/built-ins/JSON/stringify/space-string-object.js`
  - `test/built-ins/JSON/stringify/value-string-object.js`

## 4. Drill-down: `samevalue-value-mismatch` (919)

| sub-family | count | share of parent% | share of bucket% | suggested workstream |
|---|---:|---:|---:|---|
| samevalue::sv-undefined-binding | 239 | 26.01 | 13.93 | Bindings / global object |
| samevalue::sv-numeric-primitive | 185 | 20.13 | 10.78 | Operators / arithmetic |
| samevalue::sv-object-identity | 106 | 11.53 | 6.18 | Object model / prototypes |
| samevalue::sv-boolean | 101 | 10.99 | 5.89 | Comparisons / flags |
| samevalue::sv-function-class-name | 96 | 10.45 | 5.59 | Function / class metadata |
| samevalue::sv-other-value | 95 | 10.34 | 5.54 | Triage backlog |
| samevalue::sv-scope-binding | 68 | 7.40 | 3.96 | Lexical environments |
| samevalue::sv-bigint-bitops | 24 | 2.61 | 1.40 | BigInt operators |
| samevalue::sv-sideeffect-count | 5 | 0.54 | 0.29 | Call semantics |

Notable: `sv-bigint-bitops` (24) shows BigInt bitwise/shift results collapsing to zero (`0b101n & 0b011n` observed as 0), a small but sharply actionable operator bug. `sv-undefined-binding` (239) points to bindings or properties that are never installed/initialized.

## 5. Drill-down: `test262-assert-helper` (348)

| sub-family | count | share of parent% | share of bucket% | suggested workstream |
|---|---:|---:|---:|---|
| test262helper::th-scope-actual-undefined | 134 | 38.51 | 7.81 | Lexical environments |
| test262helper::th-actual-vs-expected-array | 73 | 20.98 | 4.25 | Object enumeration |
| test262helper::th-legacy-comparison | 58 | 16.67 | 3.38 | Coercion / comparisons |
| test262helper::th-legacy-other | 27 | 7.76 | 1.57 | Triage backlog |
| test262helper::th-isconstructor | 18 | 5.17 | 1.05 | Functions / constructors |
| test262helper::th-urierror-narrative | 18 | 5.17 | 1.05 | URI handling |
| test262helper::th-empty-message | 11 | 3.16 | 0.64 | Harness |
| test262helper::th-dontenum-attribute | 8 | 2.30 | 0.47 | Object enumeration |
| test262helper::th-expected-string-mismatch | 1 | 0.29 | 0.06 | Harness |

`th-actual-vs-expected-array` (73) is dominated by own-property key-order mismatches; `th-legacy-comparison` (58) by ES5-style abstract/relational comparison narratives.

## 6. Limitations

- Families are heuristic groups derived from runner detail strings and paths, not source-level proofs.
- The 1,716 rows come from the 9,556-fail coverage-wave1 snapshot (commit 1bd4e7ff). A later re-run at HEAD reports 12,581 fails; counts here are not a current pass/fail claim.
- ES2022 conformance is not claimed.
- Sub-family rules are ordered and mutually exclusive; a row matching several patterns is assigned to the first rule.
- No Cargo build, Test262 execution, or engine change was performed.

## 7. Machine-readable artifact

`agents/docs/uncategorized-fail-deep-dive.json` contains the verification evidence, composition, all new families and drill-downs with examples and representative paths, and the full row-level assignment for all 1,716 uncategorized fails.
