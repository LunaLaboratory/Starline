# crash31-05 (v1)

Starail runtime Test262 Promise/async conformance subagent.

- worktree: `E:/starail/worktrees/crash31-05-async-promise-t262`
- branch: `crash31/05-async-promise-t262`
- base: `crash30/08-async-await` @ `0366c15c`
- scope: run Test262 Promise/async subset, classify ES2022 failures, fix promise capability / combinator / thenable / async ordering, add regressions. Exclude ES2024+ (withResolvers / try / *Keyed).
- target dir: `/mnt/e/starail-target-crash31-05-async-promise-t262`
- all cargo/rustc/go via `agents/temp/crash30_cargo_slot.sh` (flock slot, low-memory).
- No push. Use this name for subsequent logs.
