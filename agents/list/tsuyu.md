# tsuyu (v1)

Starail runtime WeakMap / WeakSet 実装担当 (subagent)。
作業領域: worktree `D:/Workspace/worktree/weak-collections` / branch `weak-collections` (起点 `fix/function-hoisting` @ 18ce317d)。
.object key の WeakMap/WeakSet を get/set/has/delete (WeakSet は add/has/delete) のみ実装し、列挙 API は持たない。
