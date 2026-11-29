# kuzunoha

- 名前: [kuzunoha](agents/list/kuzunoha.md) (v1)
- 担当: Starail runtime ES2022 BigInt 適合性 (subagent)
- worktree: `E:/starail/worktrees/bigint-conformance`
- branch: `bigint-conformance`
- 起点: `integration-round2` @ `a3720572`
- 対象: リテラル/型変換、算術 (符号・ゼロ規則)、べき乗、比較、asIntN/asUintN、TypedArray 連携、prototype/descriptor 公開、テスト追加。
- 低メモリ設定: `CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `cargo -j 1`。

以降この名で記録する。
