# kuzunoha memory

- 2026/11/30: BigInt 適合性 subagent。worktree `E:/starail/worktrees/bigint-conformance`、branch `bigint-conformance`、起点 `integration-round2` @ `a3720572`。
- 既存 `bigint` worktree (5046cafb) は他人の領域。触らない。
- ビルドは低メモリ: `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `cargo -j 1`。
- push 禁止。各ターンで commit + CHANGELOG/cmdlog/agents-log 追記。
