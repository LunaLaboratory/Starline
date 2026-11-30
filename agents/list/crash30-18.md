# crash30-18 (v1)

Starail runtime (`dev/bang-runtime/crates/starail-engine`) の async generator 改善担当 (subagent, crash30 並列試験)。

- worktree: `E:/starail/worktrees/crash30-18-async-generator`
- branch: `crash30/18-async-generator`
- 起点: `integration-round2` @ `f986fe23`
- 担当領域: async generator の `yield*` over async iterables、yield 値の auto-await、`next`/`return`/`throw` Promise protocol の維持、および焦点を絞った回帰テスト。
- ビルド: `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh <command>`、`CARGO_TARGET_DIR=/mnt/e/starail-target-crash30-18-async-generator`。

以降この名で記録する。
