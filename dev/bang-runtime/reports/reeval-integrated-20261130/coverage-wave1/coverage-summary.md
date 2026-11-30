# ES2022 Test262 coverage wave1

- generated: 2026/12/01/(utc+9)/01/14/59
- branch-local head: `e8d8f94fe118a8fb63a8e00b5a915403f5101a3e`
- published integrated baseline head: `e6b30c1c51887bb693eff40621c21f8c5ebbfe39`
- run_file SHA-256: `f09435272ef728f8104743c747efbc016cbf5391731389508e399da6cfe8bd55`
- corpus: `D:\test262` @ `2a1ade303f72d3de80565c921d685222405c32ce`
- manifest SHA-256: `f2cf3112654e1953761c5e33667bd612d10bbb4f324683f5d39f8e7935269e9e`
- harness policy: `starail-test262-prelude-v1`
- negative policy: approximate (any nonzero exit passes; strict phase/class not validated)
- timeout: 10 seconds per executed file

> [!warning]
> This is a coverage inventory, not an ES2022 conformance claim. The union
> combines the published integrated baseline with this branch-local wave;
> it is not a merged-branch result or a same-binary pass/fail delta.

## ES2022 in-scope totals

| metric | count |
|---|---:|
| frozen manifest | 47463 |
| integrated baseline evaluated (deduplicated) | 17577 |
| baseline coverage | 37.03% |
| wave1 evaluated (deduplicated, disjoint) | 29886 |
| new union evaluated | 47463 |
| new union coverage | 100.00% |
| remaining uncovered | 0 |

## Raw status (kept separate)

| run | pass | fail | skip | total |
|---|---:|---:|---:|---:|
| integrated baseline | 9562 | 5682 | 2333 | 17577 |
| branch-local wave1 | 12697 | 9665 | 7524 | 29886 |

## Wave1 categories

| category | pass | fail | skip | total |
|---|---:|---:|---:|---:|
| 01-temporal | 0 | 3130 | 1476 | 4606 |
| 02-typedarray-constructors | 73 | 37 | 618 | 728 |
| 03-builtins-remaining | 421 | 420 | 168 | 1009 |
| 04-language-expressions | 5736 | 2558 | 2171 | 10465 |
| 05-language-statements | 4054 | 1541 | 2457 | 8052 |
| 06-language-other | 1410 | 196 | 69 | 1675 |
| 07-annexb | 448 | 522 | 90 | 1060 |
| 08-intl402 | 96 | 608 | 228 | 932 |
| 09-staging | 430 | 609 | 203 | 1242 |
| 10-harness | 29 | 44 | 44 | 117 |

## Wave1 skip reasons

| reason | count |
|---|---:|
| `flag:async` | 4568 |
| `flag:module` | 34 |
| `flag:module;async` | 42 |
| `harness:unsupported-include:assertRelativeDateMs.js` | 1 |
| `harness:unsupported-include:asyncHelpers.js` | 96 |
| `harness:unsupported-include:byteConversionValues.js` | 4 |
| `harness:unsupported-include:compareIterator.js` | 3 |
| `harness:unsupported-include:dateConstants.js` | 3 |
| `harness:unsupported-include:decimalToHexString.js` | 82 |
| `harness:unsupported-include:deepEqual.js` | 44 |
| `harness:unsupported-include:fnGlobalObject.js` | 111 |
| `harness:unsupported-include:nans.js` | 5 |
| `harness:unsupported-include:nativeErrors.js` | 4 |
| `harness:unsupported-include:nativeFunctionMatcher.js` | 3 |
| `harness:unsupported-include:promiseHelper.js` | 2 |
| `harness:unsupported-include:proxyTrapsHelper.js` | 2 |
| `harness:unsupported-include:sm/assertThrowsValue.js` | 25 |
| `harness:unsupported-include:sm/non262-Date-shell.js` | 8 |
| `harness:unsupported-include:sm/non262-JSON-shell.js` | 7 |
| `harness:unsupported-include:sm/non262-Math-shell.js` | 15 |
| `harness:unsupported-include:sm/non262-Reflect-shell.js` | 2 |
| `harness:unsupported-include:sm/non262-Set-shell.js` | 7 |
| `harness:unsupported-include:sm/non262-TypedArray-shell.js` | 52 |
| `harness:unsupported-include:sm/non262-expressions-shell.js` | 6 |
| `harness:unsupported-include:sm/non262-generators-shell.js` | 5 |
| `harness:unsupported-include:sm/non262-strict-shell.js` | 35 |
| `harness:unsupported-include:tcoHelper.js` | 35 |
| `harness:unsupported-include:temporalHelpers.js` | 1606 |
| `harness:unsupported-include:testIntl.js` | 94 |
| `harness:unsupported-include:testTypedArray.js` | 618 |
| `harness:unsupported-include:wellKnownIntrinsicObjects.js` | 5 |

## In-scope inventory by top-level directory

| directory | baseline | wave1 | union |
|---|---:|---:|---:|
| built-ins | 14587 | 6343 | 20930 |
| language | 2990 | 20192 | 23182 |
| annexB | 0 | 1060 | 1060 |
| intl402 | 0 | 932 | 932 |
| staging | 0 | 1242 | 1242 |
| harness | 0 | 117 | 117 |

## Policy and blockers

- Negative approximate passes in wave1: 3357.
- Executed-file timeouts in wave1 (including approximate negative passes): 33.
- Published baseline fixture failures: 55.
- Published baseline runner artifacts: 22.
- Published baseline negative passes without strict validation: 884.
- Unsupported harness includes and module/async flags remain skips.
- Raw failures/skips remain; 100% evaluated coverage does not mean 100% pass.
- Strict negative phase/error-class validation remains unverified.
- This branch-local wave is not merged into `integration-round2`.
- **ES2022 is not claimed.**

## Artifacts

- `baseline-evaluated-paths.txt`: exact 17,577-path integrated baseline union.
- `remaining-paths.txt`: exact 29,886-path pre-wave remainder.
- `categories/*.txt`: deterministic, disjoint wave1 path lists.
- `raw/*.tsv`: per-path raw pass/fail/skip, reason, exit code, first output line.
- `wave-evaluated-paths.txt`: exact 29,886-path wave1 manifest.
- `union-evaluated-paths.txt`: exact 47,463-path coverage union.
- `remaining-uncovered-paths.txt`: empty after this wave.
- `wave-{pass,fail,skip}-paths.txt`: status-specific path manifests.
- `skip-reasons.tsv`, `failure-reasons.tsv`: machine-readable reason counts.
- `coverage-summary.json`: validated totals, hashes, categories, and caveats.

<!-- generated by amane-cov 2026/11/30 -->
