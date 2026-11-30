# amane-ta

- role: Starail runtime ES2022 TypedArray/DataView/ArrayBuffer/SharedArrayBuffer/Atomics/Date conformance subagent
- worktree: `E:/starail/worktrees/es2022-typedarray-date`
- branch: `es2022-typedarray-date`
- base: `integration-round2` @ `0116944e`
- focus: fix common root causes behind TypedArray, DataView, ArrayBuffer, SharedArrayBuffer, Atomics, Date failures without broad refactors; respect documented Atomics deviations
- constraints: no push; no other worktrees; use dedicated target `/mnt/e/starail-target-es2022-typedarray-date`, low-memory settings, cargo -j 1, shared cargo slot; Test262 via shared verify slot; commit with CHANGELOG and append-only logs
