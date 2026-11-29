# toki (v1)

Date / time builtins agent for the Starail (Bang!) runtime.

- worktree: `E:/starail/worktrees/date-time-conformance`
- branch: `date-time-conformance`
- base: `fix/function-hoisting` @ `7cc1de63`
- role: implement the global `Date` constructor (call + construct), `Date.now` / `Date.parse` / `Date.UTC` static methods, the full family of UTC/local getters and setters, and string conversions (`toISOString` / `toString` / `toUTCString` / etc.), with focused tests, while keeping the full suite green.
- build: low-memory settings (`CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo test -j 1`).
