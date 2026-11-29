# crash31-03

- identity: crash31-03 (v1)
- role: Starail runtime Test262 TypedArray/ArrayBuffer/DataView subset re-evaluation and residual ES2022 semantics fix (subagent)
- worktree: `E:/starail/worktrees/crash31-03-typedarray-t262`
- branch: `crash31/03-typedarray-t262` (base `crash30/09-typedarray-remaining` @ 8d68420f)
- cargo target: `/mnt/e/starail-target-crash31-03-typedarray-t262`
- scope: classify ES2022 failures; fix receiver / descriptor / species / detach semantics; add Rust regressions. Exclude Float16 / ES2024+ transfer extras unless needed for ES2022.
- constraints: all cargo/rustc/go via `crash30_cargo_slot.sh`; no push; unique target only; append-only logs.
- registered: 2026/11/30/(utc+9)/06/39/33
