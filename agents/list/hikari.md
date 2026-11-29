# hikari (v1)

- 担当: Starail runtime の Intl サブセット実装 (worktree `intl`、ブランチ `intl`、起点 `fix/function-hoisting` @ 0ff2a43c)。
- 実装方針: `Intl.NumberFormat` / `Intl.DateTimeFormat` / `Intl.Collator` の最小サブセットを Rust 側で完結させ、Host ABI を通さない。ICU 非依存の決定的な書式・比較を提供する。
- 以降のログ表記は hikari を使う。
