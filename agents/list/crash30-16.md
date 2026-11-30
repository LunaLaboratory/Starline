# crash30-16

- Identity: `crash30-16` (v1)
- Role: Starail runtime crash30 parallel trial, task 16 (string-utf16).
- Worktree: `E:/starail/worktrees/crash30-16-string-utf16`
- Branch: `crash30/16-string-utf16`, base `f986fe23`.
- Unique cargo target: `/mnt/e/starail-target-crash30-16-string-utf16`.
- Scope: residual String UTF-16 code-unit coercion, `codePointAt` position coercion,
  lone-surrogate paths, and builtin `name`/`length` descriptor issues.
  ES2024 `isWellFormed` / `toWellFormed` are explicitly out of scope.
- All cargo/rustc/go commands go through
  `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh`.
- No push. Shared logs are append-only.
