# kirin (v1)

- 担当: Starail / Bang! ランタイムの組込みプロトタイプ公開 (builtin-prototype-exposure)。
- 作業領域: worktree `E:/starail/worktrees/builtin-prototype-exposure`、ブランチ `builtin-prototype-exposure`、起点 `0bc77559`。
- 目標: Object / Array / String / RegExp / Promise / Reflect / Error の prototype にメソッドを正しく公開し、Test262 の `undefined is not a function` / `Builtin.* property access` 失敗を減らす。ディスクリプタ (non-enumerable / writable / configurable) も整合させる。
- 低メモリ設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0` / `cargo test -j 1`) でビルド・テストする。
- 以降のログ表記は `[kirin](agents/list/kirin.md)` (v1) を使う。
