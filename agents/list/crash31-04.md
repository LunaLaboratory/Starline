# crash31-04 (v1)

Starail crash31 parallel trial subagent. Worktree
`E:/starail/worktrees/crash31-04-strict-language-t262`, branch
`crash31/04-strict-language-t262`, base `crash30/10-strict-eval` (`e3e2a36b`).
Scope: Test262 `language/strict`, `eval-code`, `with`, `class`, `generator`
subsets; classify ES2022-relevant failures; fix early errors, strict
inheritance, with/eval completion, and per-iteration environment behavior;
add Rust regressions. Unique cargo target
`/mnt/e/starail-target-crash31-04-strict-language-t262`; all cargo/rustc/go
runs go through the shared `crash30_cargo_slot.sh` flock slot. Hereafter
records use this name.
