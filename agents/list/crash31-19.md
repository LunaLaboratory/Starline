# crash31-19 (v1)

Starail runtime の Atomics ドキュメント統合・単一スレッド逸脱マニフェスト担当 (subagent)。
worktree `E:/starail/worktrees/crash31-19-atomics-deviation`、ブランチ `crash31/19-atomics-deviation`、起点 `fa1d97c3`。

担当範囲は `dev/bang-runtime/docs/` の atomics 系ドキュメントと
`crates/starail-engine/src/{vm.rs,shared_memory.rs}` の `#[cfg(test)]` テスト追加のみ。
ランタイム意味論は変更しない (明確なバグ修正以外)。cargo/rustc は必ず
`crash30_cargo_slot.sh` 経由で、専用 target `/mnt/e/starail-target-crash31-19-atomics-deviation`
を使う。以降この名でログを記録する。
