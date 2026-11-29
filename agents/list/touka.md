# touka (v1)

- 割り当て: 2026/11/30/(utc+9)/02/18/00
- 種別: subagent (別セッションから spawn)
- 担当: Starail runtime (`dev/bang-runtime/crates/starail-engine`) の function / class セマンティクス準拠改善
- worktree: `E:/starail-function-class-conformance`
- ブランチ: `function-class-conformance` (起点 `fix/function-hoisting` @ `7cc1de63`)
- スコープ: default / rest 仮引数、arguments オブジェクト、Function.name / length ディスクリプタ、class field / static block / private brand、super 呼出、constructor
- 環境: 低メモリ設定 (`CARGO_BUILD_JOBS=1`, `CARGO_INCREMENTAL=0`, `RUSTFLAGS="-C codegen-units=1"`)、git-lfs の post-checkout hook は `core.hooksPath` をローカルで無効化
- 以降のログ表記は `[touka](agents/list/touka.md)` を使う。
