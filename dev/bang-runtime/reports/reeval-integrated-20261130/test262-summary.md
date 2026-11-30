# Starail integrated Test262 re-evaluation (2026/11/30)

- generated: 2026/11/30/(utc+9)/19/10/19
- engine source: `integration-round2` @ `e6b30c1c51887bb693eff40621c21f8c5ebbfe39`
- test262 corpus: `/mnt/d/test262` @ `2a1ade303f72d3de80565c921d685222405c32ce`
- runner: current `dev/bang-runtime/scripts/test262-<cat>.sh` + `test262-common.sh`
- policy: generated harness prelude; unsupported includes/module/async skips; module-aware runner where available; negative = error expected (phase approx); timeout 10s/file.
- core11 preserves the round2 category set. Additional ES2022 categories are reported separately and are not added to the core11 total.
- comparison caveat: the current harness includes `isConstructor.js`, module fixture execution, and later compatibility changes, so raw core11 deltas vs round2 are indicative rather than a strict same-binary control.

## core11

| category | pass | fail | skip | round2 pass | delta pass |
|---|---:|---:|---:|---:|---:|
| Symbol | 60 | 38 | 0 | 31 | +29 |
| Reflect | 100 | 53 | 0 | 32 | +68 |
| BigInt | 56 | 21 | 0 | 9 | +47 |
| Proxy | 227 | 78 | 6 | 203 | +24 |
| Modules | 498 | 205 | 52 | 50 | +448 |
| Iterator | 102 | 566 | 16 | 88 | +14 |
| Promise | 89 | 219 | 424 | 47 | +42 |
| RegExp | 745 | 550 | 584 | 624 | +121 |
| String | 873 | 348 | 2 | 503 | +370 |
| TypedArray | 520 | 519 | 1688 | 308 | +212 |
| Object | 2164 | 1235 | 12 | 1387 | +777 |
| **total** | **5434** | **3832** | **2784** | **3282** | **+2152** |

## additional ES2022 categories

| category | pass | fail | skip |
|---|---:|---:|---:|
| Array | 1560 | 1284 | 266 |
| Function | 244 | 195 | 70 |
| Collection | 524 | 365 | 0 |
| Number/Math | 541 | 125 | 1 |
| Date | 276 | 324 | 10 |
| Atomics | 60 | 90 | 239 |
| LanguageStrict | 260 | 75 | 0 |
| LanguageEval | 76 | 219 | 52 |
| LanguageWith | 123 | 52 | 6 |
| LanguageClass | 338 | 88 | 4 |
| LanguageGenerator | 375 | 181 | 0 |
| LanguageIterationEnv | 343 | 65 | 1 |
| **total** | **4720** | **3063** | **649** |

## ES2022 in-scope gate

| metric | value |
|---|---:|
| frozen manifest ES2022 in-scope total | 47463 |
| evaluated category union (deduplicated) | 17577 |
| manifest coverage | 37.03% |
| not evaluated by these categories | 29886 |
| pass | 9562 |
| fail | 5682 |
| skip | 2333 |
| pass/total | 54.40% |
| skip rate | 13.27% |
| fixture failures included in fail | 55 |
| negative passes without strict phase/class validation | 884 |

## gate status

- Full Cargo regression: 0 failures (1,283 passed across 70 test-result entries, including the separate harness run; harness 12/12, lib 449/449).
- BLOCKED: ES2022 pass/total >= 95% and skip rate <= 5% are not met.
- BLOCKED: fresh run used approximate negative validation; strict phase/error-class remains unverified.
- BLOCKED: runner artifacts, standalone fixture failures, strict-directive/prelude handling, onlyStrict injection, and multiline flags parsing require correction.
- ES2022 is **not claimed**.
