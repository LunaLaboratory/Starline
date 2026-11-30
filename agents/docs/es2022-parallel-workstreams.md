# ES2022 parallel workstreams (2026/11/30)

- Coordinator: [amane](agents/list/amane.md)(v1)
- Base: `integration-round2` @ `0116944e`
- Current gate: ES2022 in-scope evaluated union 9,562 pass / 5,682 fail / 2,333 skip; pass/total 54.40%; skip 13.27%; manifest coverage 37.03%.
- Policy: independent worktrees/targets; Cargo and Test262 are serialized through shared slots; parent integrates serially; no push.

## Workstreams

| Worktree | Agent name | Scope | Deliverable |
|---|---|---|---|
| `es2022-coverage` | `amane-cov` | Unevaluated ES2022 manifest paths and additional Test262 categories | New category scripts/reports, evaluated-path manifest, coverage delta |
| `es2022-skip-harness` | `amane-skip` | Skip reasons, strict/flags/frontmatter/fixture/include harness gaps | Harness/runner fixes, tests, candidate policy v2 + skip delta |
| `es2022-fail-classify` | `amane-classify` | Deduplicated ES2022 failure classification | Feature/root-cause/priority report + JSON |
| `es2022-object-array` | `amane-obj` | Object/Array/Function/Reflect/Proxy/Symbol/BigInt/Collection common causes | Scoped runtime fixes + regression tests |
| `es2022-regexp-string` | `amane-regex` | RegExp/String common causes | Scoped runtime fixes + regression tests |
| `es2022-typedarray-date` | `amane-ta` | TypedArray/DataView/ArrayBuffer/SAB/Atomics/Date common causes | Scoped runtime fixes + regression tests |
| `es2022-promise-language` | `amane-promise` | Promise/Modules/Language common causes | Scoped runtime fixes + regression tests |
| `es2022-regression` | `amane-regress` | Regression matrix, full-suite reproducibility, integration verification | Test matrix/scripts + full regression evidence |
| `es2022-performance` | `amane-perf` | Runtime/runner performance baseline and low-risk optimization | Before/after measurements + tested optimizations |

## Shared constraints

1. Read `AGENTS.md`; register the assigned unique agent name, create `agents/list/<name>.md`, and initialize `tools memory <name>`.
2. Work only in the assigned worktree and branch. Do not modify `integration-round2` or another worktree.
3. Keep runtime/CLI naming as Starail / `starail`.
4. Build settings: `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `cargo -j 1`.
5. Use a dedicated target: `/mnt/e/starail-target-<worktree>`.
6. Every Cargo command goes through `/mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh`.
7. Every Test262 command goes through `/mnt/e/starail/worktrees/integration-round2/agents/temp/es2022_verify_slot.sh` so it cannot overlap Cargo.
8. No push, no destructive git operation, no sudo, no credential storage.
9. Append command/progress logs and `CHANGELOG.md`; commit at least once before reporting.
10. Add focused regression tests for runtime changes. Do not claim ES2022 or treat branch-local Test262 deltas as an integrated baseline.

## Dispatch order

- Wave 1: coverage, skip/harness, fail classification, performance.
- Wave 2: object/array, regexp/string, typedarray/date, promise/language, regression.
- Coordinator merges Wave 2 branches serially into `integration-round2`, runs focused and full regression after each merge, then performs a fresh same-policy Test262 run.
