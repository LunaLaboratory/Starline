# crash31-06

- Identity: `crash31-06` (v1)
- Role: Starail runtime crash31 String Test262 conformance subagent (task 06).
- Worktree: `E:/starail/worktrees/crash31-06-string-t262`
- Branch: `crash31/06-string-t262`, base `crash30/16-string-utf16` @ `9a179c62`.
- Unique cargo target: `/mnt/e/starail-target-crash31-06-string-t262`.
- Scope: run Test262 `test/built-ins/String` subset, classify ES2022 failures, fix
  UTF-16 code-unit / coercion / descriptor / prototype semantics, add Rust regressions.
  ES2024 `isWellFormed` / `toWellFormed` are explicitly out of scope.
- All cargo/rustc/go commands go through
  `bash /mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh`.
- No push. Shared logs are append-only. Work only in this worktree.
