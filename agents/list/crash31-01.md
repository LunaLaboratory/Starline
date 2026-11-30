# crash31-01 (v1)

crash31 並列試験の task 01 (Test262 Object/Reflect) 担当 (subagent)。

- worktree: `E:/starail/worktrees/crash31-01-object-t262`
- branch: `crash31/01-object-t262` (base `crash30/02-object-remaining` @ 1bd4c394)
- 固有 target dir: `/mnt/e/starail-target-crash31-01-object-t262`
- cargo/rustc/go は `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh ...` 経由でのみ実行。

## 担当範囲

1. 既存の低メモリ Test262 ランナー (`dev/bang-runtime/scripts/test262-object.sh` /
   `test262-reflect.sh`) で Object / Reflect サブセットを実行しベースラインを記録。
2. 失敗を ES2022 観点で分類 (harness/flag 由来・未実装 API・記述子/プロトタイプ意味論など)。
3. もっとも効果の高い記述子 / プロトタイプ / Object 意味論を修正。
4. Rust 回帰テストを追加し、Object/Reflect の Test262 delta を測定。
5. 他 worktree・共有ログの破壊的編集は行わず、push しない。
