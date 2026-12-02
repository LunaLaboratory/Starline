# Test262 skip breakdown — Wave 3 (post-integration re-run, 2026/12/02)

Source: `dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/` (`skip-reasons.tsv`, `coverage-summary.json` / `.md`, `wave-skip-paths.txt`, `raw/*.tsv`).
Wave 3 artifacts: commit `1efac01f`, branch-local head `27b89d2c86295edf1e05a34bca7de2dfefea4f16`, generated `2026/12/02/(utc+9)/08/03/09`. The artifact directory is still named `coverage-wave1`; it is the **third** coverage wave, re-run after the crash32-06/07/08 integration and the harness-include embedding change (`eb546cf3`). The commit message calls this the "v2 harness policy"; the artifacts themselves still label `starail-test262-prelude-v1` with embedded harness includes enabled.
Corpus: `D:\test262` @ `2a1ade303f72d3de80565c921d685222405c32ce`. Wave manifest SHA-256: `f2cf3112654e1953761c5e33667bd612d10bbb4f324683f5d39f8e7935269e9e`. Binary SHA-256: `843ddd72cafc85b093913074a18dec039b7da88aaa569bcf7a9cfa1a1a25bdb8`.
Comparison baseline: Wave 2 breakdown `agents/docs/test262-skip-breakdown-coverage.md` (same 29,886-path wave manifest, 7,524 skips, pre-embedding).

## Overview

- Total evaluated rows: **29886**
- Pass: 12143 (40.63%)
- Fail: 12581 (42.1%)
- Skip: **5162** (17.27% of rows)
- Unique skip reasons: 26

## Change from Wave 2

| metric | Wave 2 | Wave 3 | delta |
|---|---:|---:|---:|
| evaluated rows | 29886 | 29886 | 0 |
| pass | 12806 | 12143 | -663 |
| fail | 9556 | 12581 | 3025 |
| skip | 7524 | 5162 | -2362 |
| unique reasons | 31 | 26 | -5 |

Reason families fully removed by embedding supported includes:

| reason | Wave 2 | Wave 3 | delta |
|---|---:|---:|---:|
| `harness:unsupported-include:temporalHelpers.js` | 1606 | 0 | -1606 |
| `harness:unsupported-include:testTypedArray.js` | 618 | 0 | -618 |
| `harness:unsupported-include:fnGlobalObject.js` | 111 | 0 | -111 |
| `harness:unsupported-include:asyncHelpers.js` | 96 | 0 | -96 |
| `harness:unsupported-include:deepEqual.js` | 44 | 0 | -44 |

Changed surviving reasons:

| reason | Wave 2 | Wave 3 | delta |
|---|---:|---:|---:|
| `flag:async` | 4568 | 4680 | +112 |
| `flag:module;async` | 42 | 43 | +1 |

Net: -2475 (embedded includes) +113 (reclassified surviving flags) = -2362 skips. The `flag:async` increase is consistent with tests previously skipped earlier on an unsupported include now reaching the async-flag policy check.

## Classification totals

| classification | skips | % of skips |
|---|---:|---:|
| Harness policy | 4943 | 95.76% |
| Proposal/host semantics | 94 | 1.82% |
| Runtime/engine gap | 125 | 2.42% |

Of the harness-policy skips, **18** (0.35% of all skips) are v2-candidate vendored helpers still not embedded in this runner; they need no engine change.

## Top skip reasons

| rank | reason | count | % of skips |
|---:|---|---:|---:|
| 1 | `flag:async` | 4680 | 90.66% |
| 2 | `harness:unsupported-include:testIntl.js` | 94 | 1.82% |
| 3 | `harness:unsupported-include:decimalToHexString.js` | 82 | 1.59% |
| 4 | `harness:unsupported-include:sm/non262-TypedArray-shell.js` | 52 | 1.01% |
| 5 | `flag:module;async` | 43 | 0.83% |
| 6 | `harness:unsupported-include:tcoHelper.js` | 35 | 0.68% |
| 7 | `harness:unsupported-include:sm/non262-strict-shell.js` | 35 | 0.68% |
| 8 | `flag:module` | 34 | 0.66% |
| 9 | `harness:unsupported-include:sm/assertThrowsValue.js` | 25 | 0.48% |
| 10 | `harness:unsupported-include:sm/non262-Math-shell.js` | 15 | 0.29% |
| 11 | `harness:unsupported-include:sm/non262-Date-shell.js` | 8 | 0.15% |
| 12 | `harness:unsupported-include:sm/non262-JSON-shell.js` | 7 | 0.14% |
| 13 | `harness:unsupported-include:sm/non262-Set-shell.js` | 7 | 0.14% |
| 14 | `harness:unsupported-include:sm/non262-expressions-shell.js` | 6 | 0.12% |
| 15 | `harness:unsupported-include:nans.js` | 5 | 0.1% |

## Top skip families (sm/* collapsed)

| rank | family | count | % of skips | classification |
|---:|---|---:|---:|---|
| 1 | `flag:async` | 4680 | 90.66% | Harness policy |
| 2 | `harness:unsupported-include:sm/* (all SpiderMonkey shell helpers)` | 162 | 3.14% | Harness policy |
| 3 | `harness:unsupported-include:testIntl.js` | 94 | 1.82% | Proposal/host semantics |
| 4 | `harness:unsupported-include:decimalToHexString.js` | 82 | 1.59% | Runtime/engine gap |
| 5 | `flag:module;async` | 43 | 0.83% | Harness policy |
| 6 | `harness:unsupported-include:tcoHelper.js` | 35 | 0.68% | Runtime/engine gap |
| 7 | `flag:module` | 34 | 0.66% | Harness policy |
| 8 | `harness:unsupported-include:nans.js` | 5 | 0.1% | Harness policy |
| 9 | `harness:unsupported-include:wellKnownIntrinsicObjects.js` | 5 | 0.1% | Runtime/engine gap |
| 10 | `harness:unsupported-include:byteConversionValues.js` | 4 | 0.08% | Harness policy |
| 11 | `harness:unsupported-include:nativeErrors.js` | 4 | 0.08% | Harness policy |
| 12 | `harness:unsupported-include:compareIterator.js` | 3 | 0.06% | Harness policy |
| 13 | `harness:unsupported-include:dateConstants.js` | 3 | 0.06% | Harness policy |
| 14 | `harness:unsupported-include:nativeFunctionMatcher.js` | 3 | 0.06% | Runtime/engine gap |
| 15 | `harness:unsupported-include:promiseHelper.js` | 2 | 0.04% | Harness policy |

## Skip by category

| category | skips | % of skips | top reason |
|---|---:|---:|---|
| 02-typedarray-constructors | 6 | 0.12% | `harness:unsupported-include:nans.js` (3) |
| 03-builtins-remaining | 168 | 3.25% | `harness:unsupported-include:decimalToHexString.js` (80) |
| 04-language-expressions | 2170 | 42.04% | `flag:async` (2093) |
| 05-language-statements | 2457 | 47.6% | `flag:async` (2431) |
| 06-language-other | 69 | 1.34% | `flag:async` (60) |
| 07-annexb | 1 | 0.02% | `flag:async` (1) |
| 08-intl402 | 95 | 1.84% | `harness:unsupported-include:testIntl.js` (93) |
| 09-staging | 167 | 3.24% | `harness:unsupported-include:sm/non262-TypedArray-shell.js` (52) |
| 10-harness | 29 | 0.56% | `flag:async` (17) |
| **total** | **5162** | **100%** | |

## All skip reasons with classification

| reason | count | % skips | classification | fixability note | representative paths |
|---|---:|---:|---|---|---|
| `flag:async` | 4680 | 90.66% | Harness policy | Async-flag tests are not executed by the single-file runner; needs async harness integration. | `test/annexB/language/statements/for-await-of/iterator-close-return-emulates-undefined-throws-when-called.js`; `test/built-ins/AsyncFromSyncIteratorPrototype/next/absent-value-not-passed.js`; `test/built-ins/AsyncFromSyncIteratorPrototype/next/for-await-iterator-next-rejected-promise-close.js` |
| `harness:unsupported-include:testIntl.js` | 94 | 1.82% | Proposal/host semantics | Intl host semantics; not ES2022 core runtime scope. | `test/harness/testIntl-getLocaleBaseName.js`; `test/intl402/BigInt/prototype/toLocaleString/taint-Intl-NumberFormat.js`; `test/intl402/Collator/ignore-invalid-unicode-ext-values.js` |
| `harness:unsupported-include:decimalToHexString.js` | 82 | 1.59% | Runtime/engine gap | Uses >>>= and reaches the unhandled UShr arm in Vm::apply_bin. | `test/built-ins/decodeURI/S15.1.3.1_A1.13_T1.js`; `test/built-ins/decodeURI/S15.1.3.1_A1.13_T2.js`; `test/built-ins/decodeURI/S15.1.3.1_A1.14_T1.js` |
| `harness:unsupported-include:sm/non262-TypedArray-shell.js` | 52 | 1.01% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/TypedArray/Tconstructor-fromTypedArray-byteLength.js`; `test/staging/sm/TypedArray/at.js`; `test/staging/sm/TypedArray/bug1526838.js` |
| `flag:module;async` | 43 | 0.83% | Harness policy | Module+async flags: neither runner path executes these tests. | `test/language/expressions/class/cpn-class-expr-accessors-computed-property-name-from-await-expression.js`; `test/language/expressions/class/cpn-class-expr-computed-property-name-from-await-expression.js`; `test/language/expressions/class/cpn-class-expr-fields-computed-property-name-from-await-expression.js` |
| `harness:unsupported-include:tcoHelper.js` | 35 | 0.68% | Runtime/engine gap | Tail-call optimization helper; engine tail-call support gap. | `test/harness/tcoHelper.js`; `test/language/expressions/call/tco-call-args.js`; `test/language/expressions/call/tco-member-args.js` |
| `harness:unsupported-include:sm/non262-strict-shell.js` | 35 | 0.68% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/strict/10.4.2.js`; `test/staging/sm/strict/10.6.js`; `test/staging/sm/strict/11.1.5.js` |
| `flag:module` | 34 | 0.66% | Harness policy | Module-flag tests are not executed by the single-file runner; separate module runner handles them. | `test/language/export/escaped-as-export-specifier.js`; `test/language/export/escaped-default.js`; `test/language/export/escaped-from.js` |
| `harness:unsupported-include:sm/assertThrowsValue.js` | 25 | 0.48% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/Array/from_errors.js`; `test/staging/sm/Array/to-length.js`; `test/staging/sm/Function/function-constructor-toString-arguments-before-parsing-params.js` |
| `harness:unsupported-include:sm/non262-Math-shell.js` | 15 | 0.29% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/Math/acosh-approx.js`; `test/staging/sm/Math/acosh-exact.js`; `test/staging/sm/Math/asinh-approx.js` |
| `harness:unsupported-include:sm/non262-Date-shell.js` | 8 | 0.15% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/Date/dst-offset-caching-1-of-8.js`; `test/staging/sm/Date/dst-offset-caching-2-of-8.js`; `test/staging/sm/Date/dst-offset-caching-3-of-8.js` |
| `harness:unsupported-include:sm/non262-JSON-shell.js` | 7 | 0.14% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/JSON/parse-number-syntax.js`; `test/staging/sm/JSON/parse-octal-syntax-error.js`; `test/staging/sm/JSON/parse-syntax-errors-01.js` |
| `harness:unsupported-include:sm/non262-Set-shell.js` | 7 | 0.14% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/Set/difference.js`; `test/staging/sm/Set/intersection.js`; `test/staging/sm/Set/is-disjoint-from.js` |
| `harness:unsupported-include:sm/non262-expressions-shell.js` | 6 | 0.12% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/expressions/destructuring-array-default-call.js`; `test/staging/sm/expressions/destructuring-array-default-class.js`; `test/staging/sm/expressions/destructuring-array-default-function-nested.js` |
| `harness:unsupported-include:nans.js` | 5 | 0.1% | Harness policy | V2-candidate vendored helper, still not embedded in this runner; no engine change required. | `test/built-ins/TypedArrayConstructors/ctors/object-arg/conversion-operation-consistent-nan.js`; `test/built-ins/TypedArrayConstructors/internals/DefineOwnProperty/conversion-operation-consistent-nan.js`; `test/built-ins/TypedArrayConstructors/internals/Set/conversion-operation-consistent-nan.js` |
| `harness:unsupported-include:wellKnownIntrinsicObjects.js` | 5 | 0.1% | Runtime/engine gap | Requires exposing well-known intrinsic objects. | `test/built-ins/AsyncFunction/is-a-constructor.js`; `test/built-ins/AsyncGeneratorFunction/is-a-constructor.js`; `test/built-ins/GeneratorFunction/is-a-constructor.js` |
| `harness:unsupported-include:sm/non262-generators-shell.js` | 5 | 0.1% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/generators/delegating-yield-12.js`; `test/staging/sm/generators/delegating-yield-3.js`; `test/staging/sm/generators/delegating-yield-4.js` |
| `harness:unsupported-include:byteConversionValues.js` | 4 | 0.08% | Harness policy | V2-candidate vendored helper, still not embedded in this runner; no engine change required. | `test/built-ins/TypedArrayConstructors/ctors/object-arg/conversion-operation.js`; `test/built-ins/TypedArrayConstructors/internals/DefineOwnProperty/conversion-operation.js`; `test/built-ins/TypedArrayConstructors/internals/Set/conversion-operation.js` |
| `harness:unsupported-include:nativeErrors.js` | 4 | 0.08% | Harness policy | V2-candidate vendored helper, still not embedded in this runner; no engine change required. | `test/built-ins/NativeErrors/cause_property_native_error.js`; `test/built-ins/NativeErrors/message_property_native_error.js`; `test/staging/sm/Function/builtin-no-construct.js` |
| `harness:unsupported-include:compareIterator.js` | 3 | 0.06% | Harness policy | V2-candidate vendored helper, still not embedded in this runner; no engine change required. | `test/built-ins/RegExpStringIteratorPrototype/next/custom-regexpexec-not-callable.js`; `test/built-ins/RegExpStringIteratorPrototype/next/next-iteration-global.js`; `test/built-ins/RegExpStringIteratorPrototype/next/next-iteration.js` |
| `harness:unsupported-include:dateConstants.js` | 3 | 0.06% | Harness policy | Date test helper not vendored in the starail harness. | `test/harness/dateConstants.js`; `test/intl402/DateTimeFormat/prototype/format/time-clip-near-time-boundaries.js`; `test/intl402/DateTimeFormat/prototype/formatToParts/time-clip-near-time-boundaries.js` |
| `harness:unsupported-include:nativeFunctionMatcher.js` | 3 | 0.06% | Runtime/engine gap | Requires [native code] function source text. | `test/harness/nativeFunctionMatcher.js`; `test/staging/sm/Function/function-bind.js`; `test/staging/sm/Function/function-toString-builtin.js` |
| `harness:unsupported-include:promiseHelper.js` | 2 | 0.04% | Harness policy | Promise test helper; host/promise semantics not faked. | `test/built-ins/AggregateError/order-of-args-evaluation.js`; `test/harness/promiseHelper.js` |
| `harness:unsupported-include:sm/non262-Reflect-shell.js` | 2 | 0.04% | Harness policy | SpiderMonkey non262 shell helper; not vendored in the starail harness. | `test/staging/sm/Reflect/construct.js`; `test/staging/sm/Reflect/target.js` |
| `harness:unsupported-include:proxyTrapsHelper.js` | 2 | 0.04% | Harness policy | V2-candidate vendored helper, still not embedded in this runner; no engine change required. | `test/harness/proxytrapshelper-default.js`; `test/harness/proxytrapshelper-overrides.js` |
| `harness:unsupported-include:assertRelativeDateMs.js` | 1 | 0.02% | Harness policy | Date test helper not vendored in the starail harness. | `test/harness/assertRelativeDateMs.js` |

## Category x reason matrix (counts)

| category | `async` | `testIntl.js` | `decimalToHexString.js` | `sm/non262-TypedArray-shell.js` | `module;async` | `tcoHelper.js` | `sm/non262-strict-shell.js` | `module` | `sm/assertThrowsValue.js` | `sm/non262-Math-shell.js` | `sm/non262-Date-shell.js` | `sm/non262-JSON-shell.js` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 02-typedarray-constructors | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 03-builtins-remaining | 78 | 0 | 80 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 04-language-expressions | 2093 | 0 | 0 | 0 | 38 | 16 | 0 | 22 | 0 | 0 | 0 | 0 |
| 05-language-statements | 2431 | 0 | 0 | 0 | 4 | 18 | 0 | 4 | 0 | 0 | 0 | 0 |
| 06-language-other | 60 | 0 | 1 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 |
| 07-annexb | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 08-intl402 | 0 | 93 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 09-staging | 0 | 0 | 0 | 52 | 1 | 0 | 35 | 0 | 25 | 15 | 8 | 7 |
| 10-harness | 17 | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |

Columns are the 12 most frequent skip reasons; full per-reason category breakdown is in the JSON file.

## Notes

- `flag:async` remains the dominant skip family (4680, 90.66% of skips) and is a runner policy decision, not an engine failure.
- Inline/embedded harness includes removed all 1,606 Temporal helper skips and the 618 `testTypedArray.js`, 111 `fnGlobalObject.js`, 96 `asyncHelpers.js`, and 44 `deepEqual.js` skips seen in Wave 2.
- `harness:unsupported-include:testIntl.js` (94) is Intl host semantics; Temporal is now fully absent from Wave 3 skip reasons.
- Runtime/engine gaps are unchanged from previous waves: `decimalToHexString.js` (UShr), `tcoHelper.js` (tail calls), `nativeFunctionMatcher.js` ([native code]), and `wellKnownIntrinsicObjects.js` (5).
- `sm/*` shell helpers total 162 and remain a harness-vendoring policy item, all in 09-staging.
- This is a skip inventory only. Raw failures (12581) remain; evaluated coverage is not conformance, negative policy is approximate, and no ES2022 claim is made.

