# kagutsuchi (v1)

- 役割: Starail runtime RegExp エンジン (regress wrapper) の意味論改善サブエージェント。
- 作業領域: worktree `E:/starail/worktrees/regexp-engine-deep`、branch `regexp-engine-deep`、起点 `0bc77559`。
- 担当範囲: global/sticky lastIndex、空一致 (zero-length match) 進行、Unicode sets (`v`) / property escapes、named groups / match indices (`d`)、replace / split / matchAll 連携、backtracking エッジケース。
- ビルド設定 (低メモリ): `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo -j 1`、専用 `CARGO_TARGET_DIR=E:/starail/target-regexp-engine-deep`。
- 以降この名で記録する。
