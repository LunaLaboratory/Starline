# crash31-05: Test262 Promise/async ES2022 failure classification

Scope: `test/built-ins/Promise` (ES2022), run on branch `crash31/05-async-promise-t262`
(base `crash30/08-async-await` @ `0366c15c`), 2026-11-30.

Same-harness baseline (original `vm.rs` from HEAD, harness-compat active):
`reports/crash31-05-async-promise-baseline/test262-promise.md` — pass 56 / fail 208 / skip 468.

After fixes: `reports/crash31-05-async-promise/test262-promise.md` —
pass 77 / fail 187 / skip 468 (**+21 pass / -21 fail**, skip unchanged;
21 tests FAIL->PASS, 0 regressions).

An older snapshot with a different harness policy (`reports/reeval-20261130/test262-promise.md`,
14 / 142 / 576) exists but is not directly comparable (assert.throws tests were skipped there).

## ES2022 failure families

### 1. Promise capability (`this` / NewPromiseCapability)
- Tests: `all/ctx-ctor.js`, `race/ctx-ctor.js`, `any/ctx-ctor.js`,
  `allSettled/ctx-ctor.js`, `prototype/then/ctor-custom.js`, `*/species-get-error.js`.
- Symptom: combinators / `then` returned a native pending promise instead of the
  `this` constructor's instance; subclass constructor not invoked or invoked twice.
- Root cause: `promise_builtin` used `new_pending_promise()` for combinators.
- Fix: `NewPromiseCapability(this)` for all four combinators; keep `species` path for `then`.

### 2. Combinator element invocation
- Tests: `all/invoke-then.js`, `*/invoke-resolve*.js`, `*/resolve-element-function-*.js`.
- Symptom: `then` invoked 0 times on elements with overridden `then`; resolve/reject
  element function `length` observed as 0 instead of 1.
- Root cause: each element was converted to an internal promise + reaction, so the
  element's own `then` was never invoked.
- Fix: `Invoke(item, "then", «resolveElement, rejectElement»)` synchronously per element;
  correct builtin arities (`PromiseResolveFn`/`PromiseRejectFn`/`PromiseCombinator` = 1,
  `PromiseCapabilityExecutor` = 2, `PromiseThen` = 2).

### 3. Thenable protocol
- Tests: `resolve/resolve-prms-cstm-then.js`, `get-then-once` variants,
  `prototype/finally/this-value-thenable.js`.
- Symptom: overridden `then` on a Promise object ignored by `get_member`; `then` getter
  evaluated twice (once in the check, once in the job).
- Root cause: builtin `then/catch/finally` special-case ran before own-field lookup;
  `Microtask::Thenable` re-fetched `then` in the job.
- Fix: prefer own properties for Promise methods; capture `thenAction` at enqueue time
  (ES2022 `PromiseResolveThenableJob`) and include it in GC roots.

### 4. Async / microtask ordering
- Tests: `*/resolve-before-loop-exit*.js`, async/await interleaving tests.
- Symptom: ordering inversion when thenable adoption and async resumptions share the queue.
- State: engine already uses a single FIFO `VecDeque<Microtask>`; ordering is locked in by
  the regression `await_resume_uses_single_fifo_microtask_queue`.

## Measured delta detail (final)

21 tests changed FAIL -> PASS, 0 regressions. Representative fixes:
`all|race|any|allSettled/ctx-ctor.js`, `*/ctx-non-ctor.js`,
`*/invoke-then.js`, `*/new-resolve-function.js`, `*/new-reject-function.js`,
`*/same-resolve-function.js`, `*/same-reject-function.js`,
`all/S25.4.4.1_A4.1_T1.js`, `race/S25.4.4.3_A3.1_T1/T2.js`,
`exec-args.js`, `executor-function-extensible.js`,
`resolve/resolve-prms-cstm-then.js`.

An intermediate revision regressed 8 `*-element-function-extensible.js` /
`*-nonconstructor.js` tests because `NewPromiseCapability` rejected constructors
that do not return a Promise. The final fix accepts the capability when the
executor received callable resolve/reject (ES2022), and re-checks callability,
so those tests remain green along with the `capability-executor-not-callable.js` pair.

## Excluded (ES2024+, intentionally not implemented)
- `Promise.withResolvers/*`
- `Promise/try/*`
- `Promise/allKeyed/*`, `raceKeyed/*`, `anyKeyed/*`, `allSettledKeyed/*`
