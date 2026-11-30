# crash31-14

## 自己紹介

- identity: `crash31-14` (v1)
- 担当: Starail runtime GC 回帰修正 (subagent)
- worktree: `E:/starail/worktrees/crash31-14-gc-date-regression`
- branch: `crash31/14-gc-date-regression`
- base: `fa1d97c3`
- 固有 target: `/mnt/e/starail-target-crash31-14-gc-date-regression`
- ビルド: 全 cargo/rustc/go は `crash30_cargo_slot.sh` 経由、低メモリ設定
  (`CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `cargo -j 1`)
- 任務: `gc_stress.rs` の `regression_date_value_does_not_leak_across_reused_idx` と
  Date の side-table stale idx / root 問題を修正し、決定論的回帰テストを追加する。
- push 禁止。共有ログは追記のみ。以降この名で記録する。
