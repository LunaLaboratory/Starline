# crash31-02 (v1)

Starail runtime Test262 Array subagent (crash31 parallel trial).

- Worktree: `E:/starail/worktrees/crash31-02-array-t262`
- Branch: `crash31/02-array-t262`, base `crash30/06-array-remaining` @ `ebbebda0`
- Scope: run Test262 `Array` subset (extend runner dirs if needed), classify ES2022 failures, fix highest-leverage Array / species / iteration / holes semantics, add Rust regressions.
- Exclusions: ES2023+ `toSorted` / `toReversed` / `with` (and the rest of the ES2023 change-list).
- Build discipline: unique cargo target `/mnt/e/starail-target-crash31-02-array-t262`; all `cargo` / `rustc` / `go` via `crash30_cargo_slot.sh` (flock slot). No push. No other worktrees.
- Logs: `agents/docs/cmdlog.md`, `agents/docs/agents-log.md`, `CHANGELOG.md` (append-only).
- Dedicated memory: `tools memory crash31-02 read|write ...`.
