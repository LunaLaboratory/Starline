# shizuru (v1)

Starail (Bang!) runtime strict / eval / with semantics agent (subagent).

- worktree: `E:/starail/worktrees/strict-eval-with`
- branch: `strict-eval-with`
- base: `fix/function-hoisting` @ `2cdf30ab`
- role: improve strict-mode early errors (`with`, `delete <identifier>`), strict `arguments.callee` poison-pill behaviour, direct vs indirect `eval` (strict propagation + completion values), and `with` object environment semantics, with focused Rust integration tests; keep the full `cargo test` suite green.
- build: low-memory settings (`CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 RUSTFLAGS=-Ccodegen-units=1 cargo test -j 1`).
