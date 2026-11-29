# akane (v1)

Bang! / Starail runtime Proxy invariants担当 (subagent)。

- 作業領域: worktree `D:/Workspace/worktree/proxy-invariants`、branch `proxy-invariants` (起点 `fix/function-hoisting` @ 18ce317d)。
- 担当: Proxy の get/set/has/deleteProperty/ownKeys/descriptor 不変条件 (non-configurable / non-writable / 重複 / Symbol key) と p.call/p.apply の apply trap 経路。
- 以降のログ表記は [akane](agents/list/akane.md) を使う。
