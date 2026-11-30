# Starail performance corpus

This is a small deterministic corpus for runtime and Test262-runner comparisons. It is a measurement tool, not an ES2022 conformance claim.

## Cases

| Case | Coverage | Timing boundary |
|---|---|---|
| `parse_compile.js` | parser and compiler | parse + compile only |
| `property_access.js` | object property reads/writes | VM execution; intrinsic setup excluded |
| `function_calls.js` | direct calls and argument ordering | VM execution |
| `arrays_strings.js` | array index/length access and string operations | VM execution |
| `regexp.js` | RegExp construction/use and `lastIndex` | VM execution |
| `promise_microtasks.js` | Promise reactions and microtask draining | VM execution |
| `gc.js` | allocation-heavy garbage collection | VM execution |
| `test262_startup.js` | representative harness preprocessing and assertions | whole `run_file --test262` process |
| `test262-mini/` | existing shell Test262 runner | whole `test262.sh` invocation, build skipped |

The Rust runner uses two warmups and nine samples by default. Every execution sample uses a fresh VM, created outside the timed region. Parse/compile samples time five parse+compile iterations. Raw samples, median, mean, min, max, and population standard deviation are emitted as JSONL.

## Build and run

Run from `/mnt/e/starail/worktrees/es2022-performance` inside WSL. Every Cargo command must use the assigned slot and the environment below.

```bash
export CARGO_TARGET_DIR=/mnt/e/starail-target-es2022-performance
export CARGO_BUILD_JOBS=1
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_INCREMENTAL=0

bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh \
  cargo -j 1 build --example perf_bench --example run_file

/mnt/e/starail-target-es2022-performance/debug/examples/perf_bench \
  --samples 9 --warmup 2 \
  --out agents/temp/amane-perf/baseline-runtime.jsonl

bash /mnt/e/starail/worktrees/integration-round2/agents/temp/es2022_verify_slot.sh \
  python3 dev/bang-runtime/scripts/perf_test262_startup.py \
  --mode all --samples 31 --warmup 5 \
  --out agents/temp/amane-perf/baseline-test262-startup.jsonl
```

Use a single selected case with `perf_bench --case arrays_strings`. The startup script also accepts `--mode binary` or `--mode runner`.

## Comparison rules

- Keep the corpus, sample counts, environment, target directory, and machine load conditions fixed.
- Run Cargo and Test262 work serially through the assigned slot scripts.
- Record raw samples and variance; do not compare a single timing.
- Treat sub-noise differences as inconclusive.
- Runtime changes require focused semantic regression tests and the full Cargo suite.
- Test262 result counts and performance timings are separate measurements; neither establishes ES2022 conformance.
