# suzume (v1)

- 担当: Starail runtime の `Atomics.wait` / `Atomics.notify` / `Atomics.waitAsync` 意味論実装・検証・制約文書化。
- 作業領域: worktree `D:/Workspace/worktree/atomics-wait`、ブランチ `atomics-wait` (起点 `fix/function-hoisting` @ ec51ca4e)。
- 方針: シングルスレッド VM で決定的に観測可能な範囲のみ実装し、実現不能な並行 Wake 経路は文書で明示する。
- 以降のログ表記は `suzume` を使う。
