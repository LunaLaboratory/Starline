# Starail fresh Test262 ES2022 scope audit

- generated: 2026/11/30/(utc+9)/19/07/20
- engine source: `integration-round2` @ `e6b30c1c51887bb693eff40621c21f8c5ebbfe39`
- corpus: `D:\test262` @ `2a1ade303f72d3de80565c921d685222405c32ce`
- manifest SHA-256: `f2cf3112654e1953761c5e33667bd612d10bbb4f324683f5d39f8e7935269e9e`
- harness policy: `starail-test262-prelude-v1`
- negative policy in this fresh run: **approximate** (`T262_STRICT_NEGATIVE` unset); any error counts as pass, so phase/error-class remain unvalidated.
- fixture policy: the current runners execute `*_FIXTURE.js` as standalone tests. They are counted in raw totals and shown separately because standard Test262 treats them as fixtures, not tests.
- duplicate category paths are deduplicated in the union total (notably Atomics, also included in TypedArray).

## Raw category results

| group | category | pass | fail | skip | total |
|---|---|---:|---:|---:|---:|
| core11 | Symbol | 60 | 38 | 0 | 98 |
| core11 | Reflect | 100 | 53 | 0 | 153 |
| core11 | BigInt | 56 | 21 | 0 | 77 |
| core11 | Proxy | 227 | 78 | 6 | 311 |
| core11 | Modules | 498 | 205 | 52 | 755 |
| core11 | Iterator | 102 | 566 | 16 | 684 |
| core11 | Promise | 89 | 219 | 424 | 732 |
| core11 | RegExp | 745 | 550 | 584 | 1879 |
| core11 | String | 873 | 348 | 2 | 1223 |
| core11 | TypedArray | 520 | 519 | 1688 | 2727 |
| core11 | Object | 2164 | 1235 | 12 | 3411 |
| extras | Array | 1560 | 1284 | 266 | 3110 |
| extras | Function | 244 | 195 | 70 | 509 |
| extras | Collection | 524 | 365 | 0 | 889 |
| extras | Number/Math | 541 | 125 | 1 | 667 |
| extras | Date | 276 | 324 | 10 | 610 |
| extras | Atomics | 60 | 90 | 239 | 389 |
| extras | LanguageStrict | 260 | 75 | 0 | 335 |
| extras | LanguageEval | 76 | 219 | 52 | 347 |
| extras | LanguageWith | 123 | 52 | 6 | 181 |
| extras | LanguageClass | 338 | 88 | 4 | 430 |
| extras | LanguageGenerator | 375 | 181 | 0 | 556 |
| extras | LanguageIterationEnv | 343 | 65 | 1 | 409 |

## ES2022 in-scope results

| group | category | in-scope total | pass | fail | skip | pass/total | skip rate | fixture failures | negative executed | negative passes unvalidated |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| core11 | Symbol | 92 | 54 | 38 | 0 | 58.70% | 0.00% | 0 | 0 | 0 |
| core11 | Reflect | 153 | 100 | 53 | 0 | 65.36% | 0.00% | 0 | 0 | 0 |
| core11 | BigInt | 77 | 56 | 21 | 0 | 72.73% | 0.00% | 0 | 0 | 0 |
| core11 | Proxy | 311 | 227 | 78 | 6 | 72.99% | 1.93% | 0 | 0 | 0 |
| core11 | Modules | 735 | 485 | 202 | 48 | 65.99% | 6.53% | 55 | 193 | 192 |
| core11 | Iterator | 5 | 0 | 5 | 0 | 0.00% | 0.00% | 0 | 0 | 0 |
| core11 | Promise | 622 | 83 | 175 | 364 | 13.34% | 58.52% | 0 | 0 | 0 |
| core11 | RegExp | 1530 | 549 | 518 | 463 | 35.88% | 30.26% | 0 | 142 | 142 |
| core11 | String | 1202 | 868 | 332 | 2 | 72.21% | 0.17% | 0 | 0 | 0 |
| core11 | TypedArray | 2018 | 400 | 321 | 1297 | 19.82% | 64.27% | 0 | 0 | 0 |
| core11 | Object | 3388 | 2162 | 1219 | 7 | 63.81% | 0.21% | 0 | 0 | 0 |
| extras | Array | 2802 | 1539 | 1258 | 5 | 54.93% | 0.18% | 0 | 0 | 0 |
| extras | Function | 508 | 244 | 195 | 69 | 48.03% | 13.58% | 0 | 0 | 0 |
| extras | Collection | 617 | 464 | 153 | 0 | 75.20% | 0.00% | 0 | 0 | 0 |
| extras | Number/Math | 652 | 541 | 111 | 0 | 82.98% | 0.00% | 0 | 0 | 0 |
| extras | Date | 610 | 276 | 324 | 10 | 45.25% | 1.64% | 0 | 0 | 0 |
| extras | Atomics | 270 | 45 | 64 | 161 | 16.67% | 59.63% | 0 | 0 | 0 |
| extras | LanguageStrict | 335 | 260 | 75 | 0 | 77.61% | 0.00% | 0 | 28 | 26 |
| extras | LanguageEval | 347 | 76 | 219 | 52 | 21.90% | 14.99% | 0 | 3 | 1 |
| extras | LanguageWith | 181 | 123 | 52 | 6 | 67.96% | 3.31% | 0 | 16 | 16 |
| extras | LanguageClass | 428 | 337 | 87 | 4 | 78.74% | 0.93% | 0 | 241 | 241 |
| extras | LanguageGenerator | 556 | 375 | 181 | 0 | 67.45% | 0.00% | 0 | 73 | 73 |
| extras | LanguageIterationEnv | 408 | 343 | 65 | 0 | 84.07% | 0.00% | 0 | 193 | 193 |

## Deduplicated union of evaluated categories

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
| negative tests executed | 889 |
| negative failures | 5 |
| negative passes without strict phase/class validation | 884 |
| module runner artifacts (not deducted) | 22 |
| runner/spec skip mismatches | 1 |

### Runner/spec skip mismatches

- `test/built-ins/Function/prototype/toString/line-terminator-normalisation-CR.js` (Function)

## Gate assessment

- PASS: Manifest hash / corpus / policy match — frozen inputs match.
- PASS: Full Cargo regression — 0 failures; harness 12/12, lib 449/449, all integration targets green.
- BLOCKED: ES2022 pass/total >= 95% — 54.40%.
- BLOCKED: ES2022 skip rate <= 5% — 13.27%.
- BLOCKED: Strict negative phase/error-class validation — fresh run used approximate negative policy.
- BLOCKED: Runner-attributable failures zero — module runner artifacts and standalone fixture failures require correction/classification.
- BLOCKED: Final two-agent audit approval — pending.

**ES2022 is not claimed.**
