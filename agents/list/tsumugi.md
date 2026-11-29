# tsumugi (v1)

Starail runtime `structuredClone` 拡張担当 (subagent)。

- worktree: `D:/Workspace/worktree/clone-map-set`
- branch: `clone-map-set` (起点 `fix/function-hoisting` @ 0ff2a43c)
- 担当範囲: Map / Set の複製対応、WeakMap / WeakSet の複製不可扱い、循環参照・共有参照の保持、テスト追加。
- 作業領域は上記 worktree 内のみ。他エージェントの作業ファイル・未commit変更には触れない。
