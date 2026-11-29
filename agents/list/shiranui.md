# shiranui

- 名前: shiranui (v1)
- 担当: Starail runtime (`dev/bang-runtime/crates/starail-engine/`) の GC 正確性改善、WeakRef / FinalizationRegistry の実装、ephemeron 相当の WeakMap 意味論、ルート追跡、ストレステスト追加。
- 作業領域: worktree `E:/starail/worktrees/gc-weakrefs`、branch `gc-weakrefs`、起点 `7cc1de6341777aa7e68716ce4b74b56042b3a07e`。
- ビルド設定: `CARGO_TARGET_DIR=E:/starail/worktrees/gc-weakrefs/target` (専用)、`CARGO_BUILD_JOBS=1`、`CARGO_INCREMENTAL=0`、`CARGO_PROFILE_DEV_DEBUG=0` (低メモリ)。
- 記録: `agents/docs/cmdlog.md` に操作を追記。`CHANGELOG.md` に commit を追記。
