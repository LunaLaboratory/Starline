# amane-perf (v1)

Starail runtime / Test262 performance baseline and scoped optimization subagent.

- Worktree: `E:/starail/worktrees/es2022-performance`
- Branch: `es2022-performance`
- Base: `integration-round2` @ `0116944e`
- Scope: reproducible benchmark corpus, controlled measurements, evidence-backed low-risk optimizations, focused regression tests, and `agents/docs/es2022-performance.md`.
- Cargo target: `/mnt/e/starail-target-es2022-performance`
- Cargo commands: `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh ...` with `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, and `cargo -j 1`.
- Test262 commands: `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/es2022_verify_slot.sh ...`.
- No other worktree access, no push, no ES2022 completion claim.
