# crash30-08

- Identity: crash30-08 (v1)
- Role: Starail runtime async/await merge-preview subagent
- Worktree: `E:/starail/worktrees/crash30-08-async-await`
- Branch: `crash30/08-async-await`
- Base: `f986fe23`
- Scope: merge-preview `async-await-remaining` while preserving `generator-async-conformance` changes; run targeted async/promise/generator tests and the full Cargo suite when possible.
- Cargo target: `/mnt/e/starail-target-crash30-08-async-await`
- Constraint: all Cargo/Rust/Go commands go through the shared `crash30_cargo_slot.sh` wrapper. No push; no changes outside this worktree.

## 2026/11/30/(utc+9)/04/59/00 setup

- Existing partial identity (v1) preserved; this section appended only.
- Dedicated memory created via `tools memory crash30-08 write`.
- Merge-base of `f986fe23` and `async-await-remaining` is `a3720572` (not a fast-forward); generator-async conformance is already an ancestor of `f986fe23` and must survive the merge.
