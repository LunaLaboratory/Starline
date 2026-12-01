# Test262 skip breakdown (coverage wave1)

Source: `dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/raw/*.tsv` (10 category TSVs).
Raw runs were executed under harness policy `starail-test262-prelude-v1`.

## Overview

- Total evaluated rows: **29886**
- Pass: 12806 (42.85%)
- Fail: 9556 (31.97%)
- Skip: **7524** (25.18% of rows)
- Unique skip reasons: 31

## Classification totals

| classification | skips | % of skips |
|---|---:|---:|
| Harness policy (incl. v2-candidate-supported helpers) | 5697 | 75.72% |
| Runtime/engine gap | 125 | 1.66% |
| Proposal/host semantics (Temporal/Intl/Atomics) | 1702 | 22.62% |

Of the harness-policy skips, **791** (10.51% of all skips) are already supported by the v2 candidate policy (vendored helpers) and require no engine change.

## Top skip reasons

| rank | reason | count | % of skips |
|---:|---|---:|---:|
| 1 | `flag:async` | 4568 | 60.71% |
| 2 | `harness:unsupported-include:temporalHelpers.js` | 1606 | 21.35% |
| 3 | `harness:unsupported-include:testTypedArray.js` | 618 | 8.21% |
| 4 | `harness:unsupported-include:fnGlobalObject.js` | 111 | 1.48% |
| 5 | `harness:unsupported-include:asyncHelpers.js` | 96 | 1.28% |
| 6 | `harness:unsupported-include:testIntl.js` | 94 | 1.25% |
| 7 | `harness:unsupported-include:decimalToHexString.js` | 82 | 1.09% |
| 8 | `harness:unsupported-include:sm/non262-TypedArray-shell.js` | 52 | 0.69% |
| 9 | `harness:unsupported-include:deepEqual.js` | 44 | 0.58% |
| 10 | `flag:module;async` | 42 | 0.56% |
| 11 | `harness:unsupported-include:tcoHelper.js` | 35 | 0.47% |
| 12 | `harness:unsupported-include:sm/non262-strict-shell.js` | 35 | 0.47% |
| 13 | `flag:module` | 34 | 0.45% |
| 14 | `harness:unsupported-include:sm/assertThrowsValue.js` | 25 | 0.33% |
| 15 | `harness:unsupported-include:sm/non262-Math-shell.js` | 15 | 0.2% |

## Top skip families (sm/* collapsed)

| rank | family | count | % of skips | classification |
|---:|---|---:|---:|---|
| 1 | `flag:async` | 4568 | 60.71% | Harness policy |
| 2 | `harness:unsupported-include:temporalHelpers.js` | 1606 | 21.35% | Proposal/host semantics |
| 3 | `harness:unsupported-include:testTypedArray.js` | 618 | 8.21% | Harness policy (v2 candidate already supports) |
| 4 | `harness:unsupported-include:sm/* (all SpiderMonkey shell helpers)` | 162 | 2.15% | Harness policy |
| 5 | `harness:unsupported-include:fnGlobalObject.js` | 111 | 1.48% | Harness policy (v2 candidate already supports) |
| 6 | `harness:unsupported-include:asyncHelpers.js` | 96 | 1.28% | Harness policy |
| 7 | `harness:unsupported-include:testIntl.js` | 94 | 1.25% | Proposal/host semantics |
| 8 | `harness:unsupported-include:decimalToHexString.js` | 82 | 1.09% | Runtime/engine gap |
| 9 | `harness:unsupported-include:deepEqual.js` | 44 | 0.58% | Harness policy (v2 candidate already supports) |
| 10 | `flag:module;async` | 42 | 0.56% | Harness policy |
| 11 | `harness:unsupported-include:tcoHelper.js` | 35 | 0.47% | Runtime/engine gap |
| 12 | `flag:module` | 34 | 0.45% | Harness policy |
| 13 | `harness:unsupported-include:nans.js` | 5 | 0.07% | Harness policy (v2 candidate already supports) |
| 14 | `harness:unsupported-include:wellKnownIntrinsicObjects.js` | 5 | 0.07% | Runtime/engine gap |
| 15 | `harness:unsupported-include:byteConversionValues.js` | 4 | 0.05% | Harness policy (v2 candidate already supports) |

## Skip by category

| category | skips | % of skips | top reason |
|---|---:|---:|---|
| 01-temporal | 1476 | 19.62% | `harness:unsupported-include:temporalHelpers.js` (1476) |
| 02-typedarray-constructors | 618 | 8.21% | `harness:unsupported-include:testTypedArray.js` (612) |
| 03-builtins-remaining | 168 | 2.23% | `harness:unsupported-include:decimalToHexString.js` (80) |
| 04-language-expressions | 2171 | 28.85% | `flag:async` (2018) |
| 05-language-statements | 2457 | 32.66% | `flag:async` (2429) |
| 06-language-other | 69 | 0.92% | `flag:async` (60) |
| 07-annexb | 90 | 1.2% | `harness:unsupported-include:fnGlobalObject.js` (88) |
| 08-intl402 | 228 | 3.03% | `harness:unsupported-include:temporalHelpers.js` (130) |
| 09-staging | 203 | 2.7% | `harness:unsupported-include:sm/non262-TypedArray-shell.js` (52) |
| 10-harness | 44 | 0.58% | `harness:unsupported-include:asyncHelpers.js` (21) |

## All skip reasons with classification

| reason | count | % skips | classification | fixability note | representative paths |
|---|---:|---:|---|---|---|
| `flag:async` | 4568 | 60.71% | Harness policy | async-flag tests are not executed by the single-file runner; needs async test harness integration. | `test/annexB/language/statements/for-await-of/iterator-close-return-emulates-undefined-throws-when-called.js`; `test/built-ins/AsyncFromSyncIteratorPrototype/next/iterator-result-poisoned-done.js`; `test/built-ins/AsyncFromSyncIteratorPrototype/next/iterator-result-poisoned-value.js` |
| `harness:unsupported-include:temporalHelpers.js` | 1606 | 21.35% | Proposal/host semantics | Temporal proposal helpers; not ES2022 core runtime scope. | `test/built-ins/Temporal/Duration/basic.js`; `test/built-ins/Temporal/Duration/call-builtin.js`; `test/built-ins/Temporal/Duration/compare/calendar-temporal-object.js` |
| `harness:unsupported-include:testTypedArray.js` | 618 | 8.21% | Harness policy (v2 candidate already supports) | v2 candidate vendors this helper; no engine change required. | `test/annexB/built-ins/TypedArrayConstructors/from/iterator-method-emulates-undefined.js`; `test/built-ins/TypedArrayConstructors/BigInt64Array/proto.js`; `test/built-ins/TypedArrayConstructors/BigInt64Array/prototype/proto.js` |
| `harness:unsupported-include:fnGlobalObject.js` | 111 | 1.48% | Harness policy (v2 candidate already supports) | v2 candidate vendors this helper; no engine change required. | `test/annexB/language/eval-code/direct/global-block-decl-eval-global-existing-global-init.js`; `test/annexB/language/eval-code/direct/global-block-decl-eval-global-existing-global-update.js`; `test/annexB/language/eval-code/direct/global-block-decl-eval-global-existing-non-enumerable-global-init.js` |
| `harness:unsupported-include:asyncHelpers.js` | 96 | 1.28% | Harness policy | Async test helper tied to async-flag execution path. | `test/built-ins/AsyncFromSyncIteratorPrototype/next/absent-value-not-passed.js`; `test/built-ins/AsyncFromSyncIteratorPrototype/next/for-await-iterator-next-rejected-promise-close.js`; `test/built-ins/AsyncFromSyncIteratorPrototype/next/for-await-next-rejected-promise-close.js` |
| `harness:unsupported-include:testIntl.js` | 94 | 1.25% | Proposal/host semantics | Intl host semantics; not ES2022 core runtime scope. | `test/harness/testIntl-getLocaleBaseName.js`; `test/intl402/BigInt/prototype/toLocaleString/taint-Intl-NumberFormat.js`; `test/intl402/Collator/ignore-invalid-unicode-ext-values.js` |
| `harness:unsupported-include:decimalToHexString.js` | 82 | 1.09% | Runtime/engine gap | Uses >>>= and reaches unhandled UShr arm in Vm::apply_bin. | `test/built-ins/decodeURI/S15.1.3.1_A1.13_T1.js`; `test/built-ins/decodeURI/S15.1.3.1_A1.13_T2.js`; `test/built-ins/decodeURI/S15.1.3.1_A1.14_T1.js` |
| `harness:unsupported-include:sm/non262-TypedArray-shell.js` | 52 | 0.69% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/TypedArray/Tconstructor-fromTypedArray-byteLength.js`; `test/staging/sm/TypedArray/at.js`; `test/staging/sm/TypedArray/bug1526838.js` |
| `harness:unsupported-include:deepEqual.js` | 44 | 0.58% | Harness policy (v2 candidate already supports) | v2 candidate vendors this helper; no engine change required. | `test/harness/deepEqual-array.js`; `test/harness/deepEqual-circular.js`; `test/harness/deepEqual-deep.js` |
| `flag:module;async` | 42 | 0.56% | Harness policy | module+async flags: single-file runner does not execute module/async tests; module runner handles module tests separately. | `test/language/expressions/class/cpn-class-expr-accessors-computed-property-name-from-await-expression.js`; `test/language/expressions/class/cpn-class-expr-computed-property-name-from-await-expression.js`; `test/language/expressions/class/cpn-class-expr-fields-computed-property-name-from-await-expression.js` |
| `harness:unsupported-include:tcoHelper.js` | 35 | 0.47% | Runtime/engine gap | Tail-call optimization helper; engine tail-call support gap. | `test/harness/tcoHelper.js`; `test/language/expressions/call/tco-call-args.js`; `test/language/expressions/call/tco-member-args.js` |
| `harness:unsupported-include:sm/non262-strict-shell.js` | 35 | 0.47% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/strict/10.4.2.js`; `test/staging/sm/strict/10.6.js`; `test/staging/sm/strict/11.1.5.js` |
| `flag:module` | 34 | 0.45% | Harness policy | module-flag tests are not executed by the single-file runner; separate module-aware runner exists. | `test/language/export/escaped-as-export-specifier.js`; `test/language/export/escaped-default.js`; `test/language/export/escaped-from.js` |
| `harness:unsupported-include:sm/assertThrowsValue.js` | 25 | 0.33% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/Array/from_errors.js`; `test/staging/sm/Array/to-length.js`; `test/staging/sm/Function/function-constructor-toString-arguments-before-parsing-params.js` |
| `harness:unsupported-include:sm/non262-Math-shell.js` | 15 | 0.2% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/Math/acosh-approx.js`; `test/staging/sm/Math/acosh-exact.js`; `test/staging/sm/Math/asinh-approx.js` |
| `harness:unsupported-include:sm/non262-Date-shell.js` | 8 | 0.11% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/Date/dst-offset-caching-1-of-8.js`; `test/staging/sm/Date/dst-offset-caching-2-of-8.js`; `test/staging/sm/Date/dst-offset-caching-3-of-8.js` |
| `harness:unsupported-include:sm/non262-JSON-shell.js` | 7 | 0.09% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/JSON/parse-number-syntax.js`; `test/staging/sm/JSON/parse-octal-syntax-error.js`; `test/staging/sm/JSON/parse-syntax-errors-01.js` |
| `harness:unsupported-include:sm/non262-Set-shell.js` | 7 | 0.09% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/Set/difference.js`; `test/staging/sm/Set/intersection.js`; `test/staging/sm/Set/is-disjoint-from.js` |
| `harness:unsupported-include:sm/non262-expressions-shell.js` | 6 | 0.08% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/expressions/destructuring-array-default-call.js`; `test/staging/sm/expressions/destructuring-array-default-class.js`; `test/staging/sm/expressions/destructuring-array-default-function-nested.js` |
| `harness:unsupported-include:nans.js` | 5 | 0.07% | Harness policy (v2 candidate already supports) | v2 candidate vendors this helper; no engine change required. | `test/built-ins/TypedArrayConstructors/ctors/object-arg/conversion-operation-consistent-nan.js`; `test/built-ins/TypedArrayConstructors/internals/DefineOwnProperty/conversion-operation-consistent-nan.js`; `test/built-ins/TypedArrayConstructors/internals/Set/conversion-operation-consistent-nan.js` |
| `harness:unsupported-include:wellKnownIntrinsicObjects.js` | 5 | 0.07% | Runtime/engine gap | Requires exposing well-known intrinsic objects. | `test/built-ins/AsyncFunction/is-a-constructor.js`; `test/built-ins/AsyncGeneratorFunction/is-a-constructor.js`; `test/built-ins/GeneratorFunction/is-a-constructor.js` |
| `harness:unsupported-include:sm/non262-generators-shell.js` | 5 | 0.07% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/generators/delegating-yield-12.js`; `test/staging/sm/generators/delegating-yield-3.js`; `test/staging/sm/generators/delegating-yield-4.js` |
| `harness:unsupported-include:byteConversionValues.js` | 4 | 0.05% | Harness policy (v2 candidate already supports) | v2 candidate vendors this helper; no engine change required. | `test/built-ins/TypedArrayConstructors/ctors/object-arg/conversion-operation.js`; `test/built-ins/TypedArrayConstructors/internals/DefineOwnProperty/conversion-operation.js`; `test/built-ins/TypedArrayConstructors/internals/Set/conversion-operation.js` |
| `harness:unsupported-include:nativeErrors.js` | 4 | 0.05% | Harness policy (v2 candidate already supports) | v2 candidate vendors this helper; no engine change required. | `test/built-ins/NativeErrors/cause_property_native_error.js`; `test/built-ins/NativeErrors/message_property_native_error.js`; `test/staging/sm/Function/builtin-no-construct.js` |
| `harness:unsupported-include:compareIterator.js` | 3 | 0.04% | Harness policy (v2 candidate already supports) | v2 candidate vendors this helper; no engine change required. | `test/built-ins/RegExpStringIteratorPrototype/next/custom-regexpexec-not-callable.js`; `test/built-ins/RegExpStringIteratorPrototype/next/next-iteration-global.js`; `test/built-ins/RegExpStringIteratorPrototype/next/next-iteration.js` |
| `harness:unsupported-include:dateConstants.js` | 3 | 0.04% | Harness policy | Date test helper not vendored in starail harness. | `test/harness/dateConstants.js`; `test/intl402/DateTimeFormat/prototype/format/time-clip-near-time-boundaries.js`; `test/intl402/DateTimeFormat/prototype/formatToParts/time-clip-near-time-boundaries.js` |
| `harness:unsupported-include:nativeFunctionMatcher.js` | 3 | 0.04% | Runtime/engine gap | Requires [native code] function source text. | `test/harness/nativeFunctionMatcher.js`; `test/staging/sm/Function/function-bind.js`; `test/staging/sm/Function/function-toString-builtin.js` |
| `harness:unsupported-include:promiseHelper.js` | 2 | 0.03% | Proposal/host or harness gap | Promise test helper; host/promise semantics not faked. | `test/built-ins/AggregateError/order-of-args-evaluation.js`; `test/harness/promiseHelper.js` |
| `harness:unsupported-include:sm/non262-Reflect-shell.js` | 2 | 0.03% | Harness policy | SpiderMonkey non262 shell helper; not vendored in starail harness. | `test/staging/sm/Reflect/construct.js`; `test/staging/sm/Reflect/target.js` |
| `harness:unsupported-include:proxyTrapsHelper.js` | 2 | 0.03% | Harness policy (v2 candidate already supports) | v2 candidate vendors this helper; no engine change required. | `test/harness/proxytrapshelper-default.js`; `test/harness/proxytrapshelper-overrides.js` |
| `harness:unsupported-include:assertRelativeDateMs.js` | 1 | 0.01% | Harness policy | Date test helper not vendored in starail harness. | `test/harness/assertRelativeDateMs.js` |

## Category x reason matrix (counts)

| category | `async` | `temporalHelpers.js` | `testTypedArray.js` | `fnGlobalObject.js` | `asyncHelpers.js` | `testIntl.js` | `decimalToHexString.js` | `sm/non262-TypedArray-shell.js` | `deepEqual.js` | `module;async` | `tcoHelper.js` | `sm/non262-strict-shell.js` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 01-temporal | 0 | 1476 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 02-typedarray-constructors | 0 | 0 | 612 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 03-builtins-remaining | 60 | 0 | 0 | 0 | 18 | 0 | 80 | 0 | 0 | 0 | 0 | 0 |
| 04-language-expressions | 2018 | 0 | 0 | 22 | 55 | 0 | 0 | 0 | 0 | 37 | 16 | 0 |
| 05-language-statements | 2429 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 4 | 18 | 0 |
| 06-language-other | 60 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| 07-annexb | 1 | 0 | 1 | 88 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 08-intl402 | 0 | 130 | 1 | 0 | 0 | 93 | 0 | 0 | 2 | 0 | 0 | 0 |
| 09-staging | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 52 | 35 | 1 | 0 | 35 |
| 10-harness | 0 | 0 | 3 | 1 | 21 | 1 | 1 | 0 | 7 | 0 | 1 | 0 |

Columns are the 12 most frequent skip reasons; full per-reason category breakdown is in the JSON file.

## Notes

- `flag:async` is the dominant skip family (60.71% of skips) and is a harness/runner policy decision, not an engine test failure.
- `harness:unsupported-include:temporalHelpers.js` (21.35%) is Temporal-proposal scoped and is not expected to be fixed in the ES2022 runtime.
- `harness:unsupported-include:testTypedArray.js` (8.21%) and several small helpers are already supported by the v2 candidate harness policy; adopting v2 would remove them without engine changes.
- Runtime/engine gaps are concentrated in `decimalToHexString.js` (UShr), `tcoHelper.js` (tail calls), `nativeFunctionMatcher.js` (`[native code]`), and `wellKnownIntrinsicObjects.js`.
