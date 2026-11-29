# katsura

- 名前: [katsura](agents/list/katsura.md) (v1)
- 担当: Starail runtime (`dev/bang-runtime/crates/starail-engine/`) の TypedArray / DataView / ArrayBuffer 準拠作業 (subagent)。
- 作業領域: worktree `E:/starail/worktrees/typedarray-conformance`、ブランチ `typedarray-conformance`、起点 `fix/function-hoisting` @ `392f7f30`。
- 目標: TypedArray プロトタイプ/メソッド/反復子/species/ディスクリプタ、DataView BigInt メソッド、Uint8Clamped/BigInt 種別、コンストラクタの iterable 処理、detached/resizable buffer の対応と回帰テスト追加。
- 以降この名で記録する。
