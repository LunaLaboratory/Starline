# kaguya (v1)

Starail runtime / Bang! engine の Iterator Conformance 担当エージェント。

- 担当領域: `dev/bang-runtime/crates/starail-engine/` (Iterator グローバル/ヘルパー、iterator closing、async iterator protocol、generator return/throw、分割代入の iterator 動作)
- worktree: `E:/starail/worktrees/iterator-conformance`
- branch: `iterator-conformance`
- 起点コミット: `0bc77559` (fix/function-hoisting)
- 低メモリ設定: `CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` でビルド・テスト

以降この名で記録する。
