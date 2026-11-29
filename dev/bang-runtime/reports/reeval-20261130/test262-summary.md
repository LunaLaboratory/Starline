# Starail Test262 re-evaluation summary (2026/11/30)

- generated: 2026/11/30/(utc+9)/tsukikaze
- engine: starail-engine `run_file --test262`, WSL, `CARGO_TARGET_DIR=/mnt/e/starail-t262-target-reeval20261130`
- test262: `/mnt/d/test262` @ `2a1ade3` (2026-11-20), re-eval; prior: `~/test262` @ `4e4505c` (2026-11-27), 2026/11/29 19:05
- caveat: corpus revisions and engine builds differ from the prior run, so deltas reflect both corpus/engine drift and any real change; no runtime source was edited for this re-eval.
- policy unchanged: negative = error expected (phase approx); harness assert.js/sta.js builtin; skip assert.throws / module / async; timeout 10s/file
- runner fixes in this branch: low-memory cargo defaults (JOBS=1 / DEV_DEBUG=0 / INCREMENTAL=0) and U+FFFD sanitisation in failure details; no runtime source edited.
- runtime semantics (`src/`) NOT changed; execution + reporting only

## Category counts and delta vs. prior

| category | prior pass/fail/skip | new pass/fail/skip | delta pass | delta fail | new pass rate | prior pass rate |
|----------|----------------------|--------------------|-----------:|-----------:|--------------:|----------------:|
| Symbol | 10/32/56 | 10/32/56 | +0 | +0 | 23.8% | 23.8% |
| Reflect | 9/32/112 | 16/25/112 | +7 | -7 | 39.0% | 22.0% |
| BigInt | 6/24/47 | 6/24/47 | +0 | +0 | 20.0% | 20.0% |
| Proxy | 71/56/184 | 80/47/184 | +9 | -9 | 63.0% | 55.9% |
| Modules | 50/107/598 | 50/107/598 | +0 | +0 | 31.8% | 31.8% |
| Iterator | 0/244/440 | 0/244/440 | +0 | +0 | 0.0% | 0.0% |
| Promise | 14/142/576 | 14/142/576 | +0 | +0 | 9.0% | 9.0% |
| RegExp | 408/449/1022 | 421/436/1022 | +13 | -13 | 49.1% | 47.6% |
| String | 315/568/340 | 326/557/340 | +11 | -11 | 36.9% | 35.7% |
| TypedArray | 102/169/2456 | 105/166/2456 | +3 | -3 | 38.7% | 37.6% |
| Object | 447/1659/1305 | 480/1626/1305 | +33 | -33 | 22.8% | 21.2% |
| **total** | **1432/3482/7136** | **1508/3406/7136** | **+76** | **-76** | **30.7%** | **29.1%** |

Skip breakdown (new) is in `run-all.log` / per-category reports (throws / harness / flag).

