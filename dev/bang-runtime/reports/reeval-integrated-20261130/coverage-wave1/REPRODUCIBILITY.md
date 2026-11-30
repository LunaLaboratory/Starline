# ES2022 Test262 coverage wave1 reproducibility

- branch: `es2022-coverage`
- base: `integration-round2` @ `0116944e3017cb1e5b5da3c11a995a638542f2b4`
- runner checkpoint: `e8d8f94f`
- worktree: `E:/starail/worktrees/es2022-coverage`
- corpus: `/mnt/d/test262` @ `2a1ade303f72d3de80565c921d685222405c32ce`
- frozen manifest: `dev/bang-runtime/test262-es2022-manifest.json`
- harness policy: `starail-test262-prelude-v1`
- negative policy: approximate; any nonzero exit passes a negative test
- timeout: 10 seconds per executed file
- runtime semantics changed: no
- frozen manifest changed: no
- pushed: no

## 1. Build once through the Cargo slot

```bash
wsl -d Ubuntu-26.04 -- bash -lc \
  'export CARGO_TARGET_DIR=/mnt/e/starail-target-es2022-coverage CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0; bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh cargo build -j 1 --manifest-path /mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/crates/starail-engine/Cargo.toml --example run_file'
```

Result: `Finished dev profile [unoptimized] target(s) in 1m 11s`; 27 existing
warnings. Binary:
`/mnt/e/starail-target-es2022-coverage/debug/examples/run_file`, SHA-256
`f09435272ef728f8104743c747efbc016cbf5391731389508e399da6cfe8bd55`.

An earlier `cargo -j 1 build` attempt failed with `unexpected argument '-j'`;
the successful command above uses `cargo build -j 1`.

## 2. Reconstruct and partition the frozen manifest

```bash
python dev/bang-runtime/scripts/test262-coverage-plan.py \
  --manifest dev/bang-runtime/test262-es2022-manifest.json \
  --corpus D:/test262 \
  --baseline-dir dev/bang-runtime/reports/reeval-integrated-20261130 \
  --output dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1
```

Validated result: 47,463 unique manifest paths; exact deduplicated baseline
17,577; exact remainder 29,886; ten disjoint category lists.

| category | paths |
|---|---:|
| 01-temporal | 4,606 |
| 02-typedarray-constructors | 728 |
| 03-builtins-remaining | 1,009 |
| 04-language-expressions | 10,465 |
| 05-language-statements | 8,052 |
| 06-language-other | 1,675 |
| 07-annexb | 1,060 |
| 08-intl402 | 932 |
| 09-staging | 1,242 |
| 10-harness | 117 |
| **total** | **29,886** |

## 3. Run all categories sequentially

```bash
wsl -d Ubuntu-26.04 -- bash -lc \
  'set -o pipefail; export TEST262_DIR=/mnt/d/test262 T262_NO_BUILD=1 T262_RUN=/mnt/e/starail-target-es2022-coverage/debug/examples/run_file T262_COVERAGE_DIR=/mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1 T262_VERIFY_SLOT=/mnt/e/starail/worktrees/integration-round2/agents/temp/es2022_verify_slot.sh T262_TIMEOUT=10; bash /mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/scripts/test262-coverage-wave1.sh 2>&1 | tee /mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/run.log'
```

Each category call is wrapped independently by `es2022_verify_slot.sh`, which
uses the same lock as `crash30_cargo_slot.sh`. Categories never overlap each
other or Cargo. Raw TSV rows are resumed without duplication after interruption.
The 117-path harness smoke test produced 29 pass / 44 fail / 44 skip before the
full sequential run.

### Resume after mid-run script edit

The first full run stopped at the end of `04-language-expressions` with
`test262-coverage-run.sh: line 179: unexpected EOF while looking for matching
quote`. The cause was editing the runner script while bash was still executing
it. All 10,465 rows for that category had already been written before the
final trailing `printf` failed, so no evaluated path was lost. Raw rows were
verified complete for 01/02/03/04/10 (16,925 rows, no duplicates or missing
paths), no wave process remained, and the run_file SHA-256 was unchanged.

The wave was resumed **without editing any script**, using the same slot and
append-only log:

```bash
wsl -d Ubuntu-26.04 -- bash -lc \
  'set -o pipefail; export TEST262_DIR=/mnt/d/test262 T262_NO_BUILD=1 T262_RUN=/mnt/e/starail-target-es2022-coverage/debug/examples/run_file T262_COVERAGE_DIR=/mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1 T262_VERIFY_SLOT=/mnt/e/starail/worktrees/integration-round2/agents/temp/es2022_verify_slot.sh T262_TIMEOUT=10; bash /mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/scripts/test262-coverage-wave1.sh 2>&1 | tee -a /mnt/e/starail/worktrees/es2022-coverage/dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/run-resume.log'
```

Each category re-reads its raw TSV and skips rows already recorded, so only
the 12,961 paths in categories 05-09 are executed on the resume. The original
`run.log` remains as the first-attempt record; `run-resume.log` records the
continuation.

## 4. Validate and aggregate

```bash
python dev/bang-runtime/scripts/test262-coverage-report.py \
  --plan dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/coverage-plan.json \
  --scope-audit dev/bang-runtime/reports/reeval-integrated-20261130/test262-scope-audit.json \
  --raw-dir dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/raw \
  --output dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1 \
  --repo . \
  --binary /mnt/e/starail-target-es2022-coverage/debug/examples/run_file
```

The aggregator refuses missing categories, duplicate paths, out-of-plan rows,
invalid statuses, or an incomplete 29,886-path wave. Final validated totals are
in `coverage-summary.json` and `coverage-summary.md`; raw rows are in `raw/*.tsv`.

## Interpretation

Evaluated coverage counts pass, fail, and policy skip equally as visited paths.
It is not a pass rate or conformance claim. The published integrated baseline
and this branch-local wave remain separate; their path union is not a
merged-branch result or a same-binary pass/fail delta. Strict negative
phase/error-class validation remains disabled. **ES2022 is not claimed.**

<!-- generated by amane-cov 2026/11/30 -->
