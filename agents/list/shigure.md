# shigure (v1)

- 固有名: shigure (v1)
- 役割: Bang! Runtime Generator throw()/finally 実装担当。
- 作業領域: projects/software/bang-runtime/ (worktree fix-gen-throw-finally)。
- 初期セットアップ: 2026/10/26 (JST)。
- 方針: .throw() を実装、.return() で finally 実行、pending_return で値注入。Test262 1107/128/485 維持、cargo 182 green。