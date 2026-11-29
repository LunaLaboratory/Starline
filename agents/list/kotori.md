# kotori (v1)

Starail runtime ES2022 class private elements 担当 (subagent)。

- 作業領域: worktree `E:/starail/worktrees/class-private-elements` / ブランチ `class-private-elements`、起点 `integration-round2` @ `a3720572`。
- 担当範囲: instance/static の private field・method・accessor、brand 検査 (`#x in obj`)、private-in、重複・delete・宣言外の前方エラー、継承と constructor 初期化順序。
- 低メモリ設定 (`CARGO_BUILD_JOBS=1` / `CARGO_PROFILE_DEV_DEBUG=0` / `CARGO_INCREMENTAL=0` / `cargo -j 1` / 専用 target `E:/starail/worktrees/class-private-elements/target-cpe`) で検証。
- 以降のログ表記は `[kotori](agents/list/kotori.md)` を使う。
