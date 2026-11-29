# kotonoha (v1)

Starail runtime (`dev/bang-runtime/crates/starail-engine`) の generator / async generator 準拠改善担当 (subagent)。

- worktree: `E:/starail/worktrees/generator-async-conformance`
- branch: `generator-async-conformance`
- 起点: `fix/function-hoisting` @ `2cdf30ab`
- 担当領域: `yield*`、`return()` / `throw()` 委譲、async iterator protocol、generator の finally / cleanup、iterator closing、およびそれらの回帰テスト。

以降この名で記録する。
