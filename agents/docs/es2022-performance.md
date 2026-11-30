# Starail runtime / Test262 performance baseline

Status: in progress. This document reports measurements only; it is **not** an ES2022 conformance claim.

## Environment

- Worktree: `E:/starail/worktrees/es2022-performance`, branch `es2022-performance`, base `integration-round2` @ `0116944e`.
- Host: Windows 11; measurements run inside WSL (Ubuntu).
- Crate: `dev/bang-runtime/crates/starail-engine` (the `perf_bench` and `run_file` examples live here).
- Dedicated target: `CARGO_TARGET_DIR=/mnt/e/starail-target-es2022-performance`.
- Controlled build variables: `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`.
- Every Cargo command runs through `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh`.
- Every Test262 command runs through `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/es2022_verify_slot.sh`.
- `perf`, `valgrind`, and `hyperfine` are not installed, so evidence is wall-clock timing plus code-path analysis. `-j` must follow the Cargo subcommand (`cargo build -j 1`); `cargo -j 1 <subcommand>` is rejected by this toolchain.

## Corpus and commands

The corpus is in `dev/bang-runtime/benchmarks/` and documented in its `README.md`. Cases: parse/compile, property access, function calls, arrays/strings, RegExp, Promise/microtasks, allocation-heavy GC, Test262-style startup, and the existing shell Test262 runner startup. The Rust runner uses two warmups and nine samples per case, with fresh VMs outside the timed region; parse/compile times five parse+compile iterations per sample.

```bash
export CARGO_TARGET_DIR=/mnt/e/starail-target-es2022-performance
export CARGO_BUILD_JOBS=1
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_INCREMENTAL=0

cd /mnt/e/starail/worktrees/es2022-performance/dev/bang-runtime/crates/starail-engine
bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh \
  cargo build -j 1 --example perf_bench --example run_file

cd /mnt/e/starail/worktrees/es2022-performance
/mnt/e/starail-target-es2022-performance/debug/examples/perf_bench \
  --samples 9 --warmup 2 --out agents/temp/amane-perf/baseline-runtime.jsonl
bash /mnt/e/starail/worktrees/integration-round2/agents/temp/es2022_verify_slot.sh \
  python3 dev/bang-runtime/scripts/perf_test262_startup.py \
  --mode all --samples 31 --warmup 5 \
  --out agents/temp/amane-perf/baseline-test262-startup.jsonl
```

Raw baseline samples are retained in `agents/temp/amane-perf/baseline-*.jsonl` (regenerable, not committed).

## Baseline (before optimization)

Median milliseconds, 9 samples / 2 warmups for runtime cases; 31 samples / 5 warmups for startup cases.

| Case | Median | Mean | Stdev | Min–Max |
|---|---:|---:|---:|---:|
| parse_compile | 0.738 ms | 0.742 | 0.070 | 0.662–0.865 |
| property_access | 1777.398 ms | 1785.551 | 70.133 | 1691.959–1901.147 |
| function_calls | 1835.292 ms | 1868.086 | 80.447 | 1781.977–2029.686 |
| arrays_strings | 2632.712 ms | 2623.146 | 151.183 | 2441.642–2877.987 |
| regexp | 144.086 ms | 146.692 | 7.217 | 141.277–166.719 |
| promise_microtasks | 161.119 ms | 192.702 | 61.314 | 132.963–309.801 |
| gc | 407.135 ms | 417.927 | 26.984 | 391.604–478.221 |
| Test262 binary startup | 100.877 ms | 102.535 | 9.073 | 88.203–122.891 |
| Test262 shell-runner startup | 659.725 ms | 664.401 | 40.281 | 608.719–766.189 |

## After measurements

Same commands, sample counts, target directory, and environment as the baseline.

| Case | Before median | After median | Delta | Before stdev | After stdev |
|---|---:|---:|---:|---:|---:|
| parse_compile | 0.738 ms | 0.634 ms | −14.09% | 0.070 | 0.027 |
| property_access | 1777.398 ms | 1692.067 ms | −4.80% | 70.133 | 55.311 |
| function_calls | 1835.292 ms | 1696.344 ms | −7.57% | 80.447 | 12.260 |
| arrays_strings | 2632.712 ms | 1875.534 ms | −28.76% | 151.183 | 51.175 |
| regexp | 144.086 ms | 146.594 ms | +1.74% | 7.217 | 22.670 |
| promise_microtasks | 161.119 ms | 106.489 ms | −33.91% | 61.314 | 6.401 |
| gc | 407.135 ms | 359.012 ms | −11.82% | 26.984 | 27.324 |
| Test262 binary startup | 100.877 ms | 82.967 ms | −17.75% | 9.073 | 7.744 |
| Test262 shell-runner startup | 659.725 ms | 598.583 ms | −9.27% | 40.281 | 31.265 |

## Hotspots and changes

Code inspection showed two allocation/clone-heavy paths with directly measurable cost:

1. `Heap::alloc` scanned `cells` linearly with `position(is_none)` for every allocation. In allocation-heavy loops this cost grows with heap size.
2. Several VM array reads called `Heap::as_array`, which clones the **entire** element vector for a single `length` or index read. `arrays_strings.js` performs roughly 192k indexed reads plus length checks, making this the clearest hotspot.

Changes (all confined to `crates/starail-engine`):

- `src/gc.rs`: added a `free_indices` LIFO stack. `sweep()` pushes freed indices in descending order so `alloc()` popping the stack returns the **lowest** free index, preserving the old `position(None)` reuse order and therefore cell-number/side-table behavior.
- `src/gc.rs`: added borrowed helpers `array_len()` and `array_get()` (single-element clone) alongside the existing `as_array()`.
- `src/vm.rs`: switched array `length`/index reads, `HasProperty`, array-like length, and spread/index helpers from whole-vector clone to the borrowed helpers. Hole handling and prototype fallback are unchanged (`Value::Hole` still routes through `array_proto_get_index`).
- `tests/performance_regressions.rs`: 3 focused regressions covering mutation visibility, hole/prototype resolution, and root survival under low-memory GC. All 3 pass.

Attribution: the `arrays_strings` improvement has a direct mechanism (single-element clone instead of whole-array clone) and the largest absolute gain; the `gc` improvement is consistent with replacing the allocation scan. The parse/compile, Promise, and startup deltas have no corresponding code change in this patch and are likely machine-load effects (the baseline Promise samples contained large outliers with stdev 61.3 ms), so they are **not** claimed as optimization wins.

## Verification

- Focused regression: `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh cargo test -j 1 --test performance_regressions` (from `dev/bang-runtime/crates/starail-engine`, same target/env) — **3 passed, 0 failed**.
- Full Cargo regression: `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh cargo test -j 1 --no-fail-fast` (same crate/target/env) — **70 suites, 1275 passed, 0 failed, 0 ignored**. Log: `agents/temp/amane-perf/full-regression.log` (regenerable, not committed).
- Encoding check for touched committed files: `python3 agents/temp/amane-perf/check_encoding.py <files>` — OK before commit.

## Variance and limitations

- Single machine, shared with other agents' Cargo/Test262 work; all builds/tests/startup measurements were serialized through the slot scripts, but the plain `perf_bench` process was not. Baseline and after runs occurred at different times, so absolute deltas include load drift.
- Nine samples per runtime case and 31 for startup cases; medians are reported rather than single runs. Differences smaller than the combined standard deviations are inconclusive (property access, function calls, RegExp).
- No `perf`, `valgrind`, or `hyperfine` is installed; evidence is wall-clock timing plus call-site inspection, not instruction-level profiling.
- Dev profile (`CARGO_PROFILE_DEV_DEBUG=0`), not release. Release-profile numbers may differ substantially.
- `cargo -j 1 <subcommand>` is rejected by the installed Cargo; the equivalent valid form `cargo <subcommand> -j 1` was used with `CARGO_BUILD_JOBS=1`.
- No ES2022 claim: these are performance measurements and focused semantic regressions only.

## Rollback

- Revert the two runtime files (`src/gc.rs`, `src/vm.rs`) and delete `tests/performance_regressions.rs`; the benchmark corpus, harnesses, raw JSONL, and this report are independent of the optimization and can be kept for repeat measurements.
- The GC free-list revert is a whole-file/whole-hunk revert; do not remove only `free_indices` while keeping borrowed accessors, or vice versa, without re-running the focused tests and the full Cargo regression.
- No push was performed from this worktree.
