# Generator / async generator conformance (Starail)

Branch: `generator-async-conformance` (worktree `E:/starail/worktrees/generator-async-conformance`),
base `fix/function-hoisting` @ `2cdf30ab`.

## What changed

### `yield*` full delegation (`src/compiler.rs`, `src/vm.rs`)

- The `yield*` lowering now calls `%it.next(sent)` instead of `%it.next()`: the value
  passed to the outer generator's `.next(v)` is forwarded to the inner iterator.
- A new `Op::YieldStarEnd` clears the delegation state when `yield*` completes, so
  later `yield`s in the same generator are ordinary yields again.
- `GeneratorState.delegated_iter` records the active `yield*` target. While it is
  set:
  - `.throw(e)` is forwarded to the inner iterator's `.throw(e)`. A yielded value
    is returned directly to the caller (delegation continues); a `done` result
    completes the outer generator through the existing `finally` path.
  - `.return(v)` first closes the inner iterator via its `.return(v)` before the
    outer generator's abrupt-resume / `finally` handling runs.
- `make_iter_state` now accepts any object with `Symbol.iterator`: the returned
  iterator is wrapped in a new `GenBody::ForeignIter` whose `next/return/throw`
  are synchronously delegated to the user iterator. Arrays/strings still use the
  fast `Items` body and generators are passed through unchanged.

### Generator iterator protocol (`src/vm.rs`)

- Generator objects expose `[Symbol.iterator]() === this` and
  `[Symbol.toStringTag] === "Generator"` (both the `Value::Symbol(n)` and
  string-key access paths were updated).

### Async generators (`src/vm.rs`)

- `async function*` is now distinguished from plain `async function` at call time
  and returns a lazy async-iterator object instead of being eagerly started as a
  Promise.
- `.next(v)` / `.return(v)` / `.throw(e)` return Promises resolving to
  `{ value, done }`. Completion and abrupt completion (`finally`) resolve the
  pending Promise through `Op::Yield`, `Op::Return` and `abrupt_finally_end`.
- The object exposes `[Symbol.asyncIterator]() === this`,
  `[Symbol.toStringTag] === "AsyncGenerator"`, and can be consumed by
  `for await...of`. Values passed to `.next(v)` are available to the body's
  `yield` expressions; `await` inside the body works through the existing
  microtask resumption machinery.

## Tests

`crates/starail-engine/tests/generator_async_conformance.rs` — 8 integration tests:

1. `yield*` forwards sent values to an inner generator.
2. `yield*` throw delegation into the inner generator's `try/catch`.
3. `yield*` over a custom `Symbol.iterator` iterable (next/throw/return forwarding).
4. `.return()` closes the delegated iterator and runs the outer `finally`.
5. Generator `[Symbol.iterator]` / `toStringTag` and spread.
6. Async generator Promise results, sent values and async-iterator protocol.
7. Async generator `.return()` with `finally`.
8. `for await...of` over an async generator containing `await`.

## Verification

Low-memory settings (WSL, zig `cc` wrapper on PATH):

```
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo test -j 1
```

- `cargo test -j 1 --test generator_async_conformance`: 8 passed / 0 failed.
- Full suite: all green except three pre-existing failures also present at the
  base commit (`array_conformance::sort_is_stable_coerces_comparator_and_moves_missing_to_end`,
  `intl_conformance::number_format_to_parts_and_resolved_options`,
  `test262_harness::host_262_create_realm_exposes_intrinsics`).
- `tests/local/*.js` regression suite: same failures as the base commit; no new
  regressions.

## Known limitations

- A value yielded by an async generator is not automatically `await`ed before
  the iterator-result Promise resolves (a `yield await p` form works).
- `.then()` chains that mix several awaited async functions have a pre-existing
  ordering bug in this engine (reproducible without generators), so tests drive
  async generators with `async function` + `await`.
- No `yield*` over an async iterator from inside an async generator yet.
