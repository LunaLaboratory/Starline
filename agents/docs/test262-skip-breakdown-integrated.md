# Test262 skip breakdown — integrated re-evaluation (2026/11/30)

Source reports: `dev/bang-runtime/reports/reeval-integrated-20261130/` (category markdown/JSON + scope audit).  
Engine source: `integration-round2` @ `e6b30c1c51887bb693eff40621c21f8c5ebbfe39`.  
Corpus: `/mnt/d/test262` @ `2a1ade303f72d3de80565c921d685222405c32ce`.  
Harness policy for this run: `starail-test262-prelude-v1` (frozen).  
Scope: 23 evaluated categories, 17,577 deduplicated in-scope tests.

## Totals

| metric | value |
|---|---:|
| total skips (integrated) | 3,433 |
| core11 skips | 2,784 |
| additional ES2022 skips | 649 |
| harness unsupported include | 2,925 |
| flag (async/module) | 419 |
| exclude (category) | 89 |
| throws | 0 |
| runner artifacts (module) | 22 |
| standalone fixture failures | 55 |
| negative tests executed | 889 |
| negative failures | 5 |
| negative passes unvalidated | 884 |
| runner/spec skip mismatches | 1 |

## Skips by category

| category | group | skip | harness | flag | exclude |
|---|---|---:|---:|---:|---:|
| Symbol | core11 | 0 | 0 | 0 | 0 |
| Reflect | core11 | 0 | 0 | 0 | 0 |
| BigInt | core11 | 0 | 0 | 0 | 0 |
| Proxy | core11 | 6 | 5 | 1 | 0 |
| Modules | core11 | 52 | 23 | 29 | 0 |
| Iterator | core11 | 16 | 16 | 0 | 0 |
| Promise | core11 | 424 | 113 | 311 | 0 |
| RegExp | core11 | 584 | 584 | 0 | 0 |
| String | core11 | 2 | 2 | 0 | 0 |
| TypedArray | core11 | 1,688 | 1,676 | 12 | 0 |
| Object | core11 | 12 | 12 | 0 | 0 |
| Array | extras | 266 | 177 | 0 | 89 |
| Function | extras | 70 | 70 | 0 | 0 |
| Collection | extras | 0 | 0 | 0 | 0 |
| Number/Math | extras | 1 | 1 | 0 | 0 |
| Date | extras | 10 | 10 | 0 | 0 |
| Atomics | extras | 239 | 227 | 12 | 0 |
| LanguageStrict | extras | 0 | 0 | 0 | 0 |
| LanguageEval | extras | 52 | 0 | 52 | 0 |
| LanguageWith | extras | 6 | 6 | 0 | 0 |
| LanguageClass | extras | 4 | 2 | 2 | 0 |
| LanguageGenerator | extras | 0 | 0 | 0 | 0 |
| LanguageIterationEnv | extras | 1 | 1 | 0 | 0 |
| **total** | | **3,433** | **2,925** | **419** | **89** |

Notes:
- Modules flags are reported as `async-flag=29` in the category report; included in the 419 flag total.
- `throws=0` in every integrated category report (no skip due to thrown harness errors).

## Harness include skips (v1 policy)

Under v1, only `assert.js`, `sta.js`, `compareArray.js`, `propertyHelper.js`, `detachArrayBuffer.js` are supported. The v2 candidate adds 10 helpers and reduces skip rows by 3,027. Top unsupported includes (frozen v1 manifest, 17,560 skip rows total):

| include | v1 skip rows |
|---|---:|
| testTypedArray.js | 1,761 |
| temporalHelpers.js | 1,606 |
| isConstructor.js | 530 |
| regExpUtils.js | 453 |
| testIntl.js | 94 |
| asyncHelpers.js (with async flag) | 93 |
| fnGlobalObject.js | 90 |
| decimalToHexString.js | 82 |
| nativeFunctionMatcher.js | 69 |
| atomicsHelper.js | 59 |
| deepEqual.js | 46 |

Sm-shell helpers and combined-include rows account for the remainder.

## Flag skips

- `flag:async`: 4,923 v1 manifest rows (dominant); 29 visible in integrated Modules skips.
- `flag:module`: 580 v1 manifest rows; handled by a separate module-aware runner where available (22 module runner artifacts remain).
- In integrated evaluated categories, flag skips total 419 (390 `flag` + 29 `async-flag`).

## Exclude skips

- 89 skips come from category-level `T262_EXCLUDE` patterns (all in Array in this run).

## Fixtures

- Runner excludes `*_FIXTURE.js` before counting; 55 standalone fixture failures still appear in fail totals (Modules dominates).
- v1 manifest counted 294 fixtures as entries; v2 candidate moves them to `excluded_fixtures`.

## Module/async policy and runner artifacts

- Module tests use the module-aware runner; 22 module runner artifacts remain (not deducted from skips, counted in failures).
- Async tests remain runner skips (no async runner in this script runner).
- 1 runner/spec skip mismatch: `test/built-ins/Function/prototype/toString/line-terminator-normalisation-CR.js` (CR-only frontmatter; fixed by v2 CR normalization).

## Negative validation

- 889 negative tests executed; 5 failed (approximate policy: any error counts as pass).
- 884 passes are unvalidated for phase/error-class (requires `T262_STRICT_NEGATIVE=1`).

## Policy caps vs potentially actionable

**Policy caps (not engine bugs; no engine change expected):**
- Feature gates not in evaluated categories: Temporal, Intl, post-ES2022, proposals (~6,600+ v1 skip rows; 29,886 in-scope tests not evaluated by these categories).
- `flag:async` (4,923) and `flag:module` (580) are runner policy skips; engine may support the feature but runner does not execute flagged tests.
- Unsupported includes requiring host/proposal semantics: `temporalHelpers.js`, `testIntl.js`, `atomicsHelper.js`, `decimalToHexString.js` (UShr gap), `nativeFunctionMatcher.js` (`[native code]` source), `sm/*-shell.js`.

**Potentially actionable (runner/harness/engine gaps):**
- Vendored-but-not-embedded helpers: `decimalToHexString.js`, `nativeFunctionMatcher.js` (engine gaps: `UShr`, native code source text).
- `$262.detachArrayBuffer` marker-only semantics (`byteLength` not zero).
- Strict-mode assignment enforcement missing (negative phase unvalidated).
- 22 module runner artifacts and 55 standalone fixture failures (runner classification).
- 1 CR-only frontmatter skip mismatch (fixed in v2).
- Async runner not available; could reduce 4,923 async skips if implemented.
- Module runner artifacts could be corrected to reduce module failures.

## Top skip reasons and counts

1. harness:unsupported-include (total 2,925) — dominated by `testTypedArray.js` (1,761), `temporalHelpers.js` (1,606), `isConstructor.js` (530), `regExpUtils.js` (453).
2. flag:async/module (419 in integrated categories; 5,503 v1 manifest rows).
3. exclude:category (89, all Array).
4. (No throws skips.)
PY