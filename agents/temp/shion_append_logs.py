from pathlib import Path

root = Path(__file__).resolve().parents[2]

agents_log = root / "agents" / "docs" / "agents-log.md"
entry = """

## 2026/11/29/(utc+9)/18/51/07 [shion](agents/list/shion.md)

- worktree `promise-rejections` (branch `promise-rejections`, base fix/function-hoisting @ 0ff2a43c) implemented:
  unhandled rejection tracking, real AggregateError, Promise combinator edge cases.
- Tracking is detected at each microtask checkpoint (`drain_microtasks` end) and exposed via
  Rust API (`take_unhandled_rejections` / `take_handled_rejections`) and
  `process.on("unhandledRejection" | "rejectionHandled", fn)`.
- `Promise.any` rejects with a real AggregateError (errors array in input order).
  `Promise.race([])` now stays pending; non-iterable inputs reject with TypeError.
- Verification: full `cargo test` green (lib 330 + all integration tests). 16 new tests.
- Details: `dev/bang-runtime/PROMISE-REJECTIONS.md`. Commit in this turn.
- Disk note: D:/C: nearly full from other agents' parallel builds; only my own regenerable
  target caches (C: 779MB / D: 102MB) were removed and builds moved to F:\\starail-target-shion.
"""
with agents_log.open("a", encoding="utf-8") as f:
    f.write(entry)

changelog = root / "CHANGELOG.md"
cl = "- 2026/11/29: [shion](agents/list/shion.md)(v1) Starail runtime unhandled-rejection tracking (Rust API + process.on), real AggregateError for Promise.any, combinator edge cases (race([]) pending, non-iterable TypeError). Tests: tests/promise_rejections.rs (16). cargo test green. Docs: dev/bang-runtime/PROMISE-REJECTIONS.md.\n"
with changelog.open("a", encoding="utf-8") as f:
    f.write(cl)
