# Agent B Design: VM Execution Model for Per-Iteration Environment

Status: design only (no vm.rs / compiler.rs / gc.rs edits in this step).  
Scope: design the VM-level execution model needed to give each loop iteration its own lexical environment (`CreatePerIterationEnvironment`), so closures created in loop bodies capture distinct iteration values. Builds on Phase 9A-2 Environment/EnvRef, 9A-2.3 EnterBlock/ExitBlock, and Phase 9C audit.

## 1. Current VM model (investigated)

### 1.1 Environment / EnvRef

- `pub type EnvRef = Rc<RefCell<Environment>>;` (`Env = EnvRef`).
- `Environment { parent: Option<EnvRef>, bindings: HashMap<String, Binding>, is_block: bool }`.
- `Binding { kind: BindingKind, state: BindingState (Uninitialized | Initialized(Value)), mutable: bool }`.
- Environments are Rust-reference-counted, not GC heap objects. `Rc` keeps them alive as long as any frame, parent chain, or closure references them.

### 1.2 Frame.env management

- `Frame { code, ip, env: Env, parents: Vec<Env>, handlers, ... }`.
- `Frame.env` is the innermost environment for that frame.
- `Frame.parents` is the captured lexical scope chain (function outer scopes), used because function env's `Environment.parent` is usually `None` (dual representation).
- `resolve_binding(name)` searches `frame.env` then each `frame.parents` env, walking `Environment.parent` inside each. Globals are searched last.
- `create_binding(env, name, kind, mutable)` inserts an `Uninitialized` binding into a specific env.
- `initialize_binding(name, value)` resolves and sets `Initialized(value)`; if not found, walks up block envs (`is_block == true`) to the nearest non-block env and creates a `Var` binding there.
- `set_mutable_binding(name, v)` resolves; undeclared creates a `Var` binding in the innermost (possibly block) env.
- `get_binding_value(name)` resolves and enforces TDZ (`Uninitialized` -> ReferenceError).

### 1.3 EnterBlock / ExitBlock

- `Op::EnterBlock`: `cur = current frame.env (or globals)`; `new_env = Environment { parent: Some(cur), bindings: {}, is_block: true }`; `frame.env = new_env`.
- `Op::ExitBlock`: `frame.env = frame.env.borrow().parent` (if present).
- Block scoping therefore works by pushing/popping child environments on `Frame.env`, while the previous env remains reachable through `Environment.parent`.

### 1.4 Generator suspend / resume

- `Op::Yield` clones the current `Frame` (including `env` and `parents`) into `GeneratorState.frame`, pops frames to `resume_frames`, and stores the value-stack segment.
- On `.next()`, the saved `Frame` is restored (pushed back), so `env`/`parents` are restored exactly.
- Consequently, any per-iteration environment captured in `Frame.env` at yield time survives suspension and is visible on resume. No special handling is needed beyond preserving `Frame.env` (already done).

### 1.5 Current gap (Phase 9C)

- No `CreatePerIterationEnvironment` exists.
- `Stmt::For/ForIn/ForOf` compile the body in the same env across iterations; lexical loop variables are treated as assignments (`StoreVar`/`compile_destructure(..., false)`), so closures capture the shared binding and observe the final value.
- `decl` kind is discarded in `ForIn`/`ForOf` codegen, so lexical vs `var` distinction is lost.
- GC does not traverse `Environment.parent` chains (gap noted in 9C section 6); per-iteration envs would amplify dangling risk.

## 2. Design goals

1. Each iteration of a `for (let/const ...)`, `for (let/const ... in ...)`, `for (let/const ... of ...)` creates a fresh lexical environment.
2. Closures created in the body capture that iteration's environment and observe distinct values.
3. `var` loop variables remain shared (no per-iteration env), matching spec.
4. break/continue/return/throw restore environments correctly (no leaks, no stale inner env).
5. Generator yield inside a loop preserves the iteration env.
6. Performance: avoid allocating ~200k environments when no closure can observe iteration differences (or when the loop variable is not captured).

## 3. Proposed opcodes

Add to `Op`:

```rust
/// Create a fresh per-iteration environment whose parent is the current env.
/// Inserts one Uninitialized binding per (name, kind) into the new env.
/// Sets frame.env = new_env. Does NOT initialize values; use InitializeBinding
/// (or CopyBinding) afterwards.
CreateIterationEnv { bindings: Vec<(String, BindingKind)> },

/// Copy the current value/state of `name` from the nearest OUTER environment
/// (parent chain / Frame.parents, excluding the current env) into a binding
/// of the same name in the CURRENT env. If no outer binding exists, creates
/// a mutable Var binding initialized to the provided stack value? (see §5)
/// Stack: ... -> ...  (no stack change; value is resolved from outer env)
CopyBinding { name: String },

/// Optional fast path: like CopyBinding but reads the value from the stack top
/// instead of resolving an outer binding. Used when the iteration value has
/// just been computed (for-in key / for-of value).
InitIterationBinding { name: String },
```

Notes:
- `CreateIterationEnv` reuses the existing `Environment { parent: Some(cur), is_block: true }` shape; the only new concept is that it is emitted once per iteration and its bindings are treated as the loop variable's home for that iteration.
- `ExitBlock` already restores `frame.env` to `parent`, so no new exit opcode is needed.
- `CopyBinding` is the mechanism for propagating a loop variable's updated value into the next iteration's fresh env (see §5). It resolves the source in the outer (non-iteration) env so the new env does not shadow itself.

## 4. Binding resolution and Frame.env (unchanged core)

- `resolve_binding` continues to walk `frame.env` then `frame.parents`, and `Environment.parent` within each. Because a per-iteration env's `parent` is the outer function/block env, outer variables remain reachable.
- `CreateBinding`/`DeclareLexical` for non-loop lexical decls still target the current (possibly block) env; per-iteration envs are just block envs created at a specific point.
- `is_block = true` for iteration envs, so `initialize_binding`'s walk-up-to-non-block logic treats them as block scopes (correct: loop variables are block/iteration scoped, not function hoisted).

## 5. Compile strategy

### 5.1 `for (let/const x = init; cond; update)`

Target shape (lexical head only):

```
// outer env
{ let x = init; }   // init binding lives in outer env (function/block)
loop:
  CreateIterationEnv { [(x, Let/Const)] }   // new env, x uninitialized
  CopyBinding { x }                        // x = outer x (current value)
  // condition uses x (iteration env)
  if !cond: exit
  body (compiled in iteration env)
  // update uses x (iteration env)
  update expr; pop
  // propagate updated value back to outer env for next iteration's copy
  CopyBindingOut { x }?   // see below
  ExitBlock                                 // leave iteration env
  jump loop
exit:
  ExitBlock? (outer block for init) ...
```

To avoid a separate `CopyBindingOut`, we can instead make `CopyBinding` bidirectional by convention: at the top of the next iteration, copy from the outer env. Therefore the updated value must be written to the outer env at end of iteration. Add:

- `SyncBinding { name }`: resolve `name` in current env (iteration) and in parent (outer); if both exist, set outer binding's state to current binding's state. This propagates the update.

So the end-of-iteration sequence is `SyncBinding { x }` then `ExitBlock`.

For `var` heads: keep current behavior (no `CreateIterationEnv`, `StoreVar` in function env, shared).

### 5.2 `for (let/const x in obj)` / `for (let/const x of it)`

Propagate `decl` kind from AST into codegen (currently discarded). For lexical decl:

```
ForInInit / ForOfInit
loop:
  ForInNext / ForOfNext
  if done: exit
  CreateIterationEnv { [(x, Let/Const)] }   // (and all destructure names)
  InitIterationBinding { x }                 // x = computed key/value (stack top)
  // or: CreateIterationEnv then InitializeBinding(name) popping stack
  body (iteration env)
  SyncBinding?  // not needed: x is reassigned by next iteration's init
  ExitBlock
  jump loop
exit: ...
```

Because the head value is recomputed each iteration, no sync is needed; the iteration env is discarded and a new one created next iteration. Destructuring patterns (`for (const {a,b} of ...)`) create all names in the same `CreateIterationEnv` and initialize them from the destructuring result.

For `var`/assignment heads: keep existing `StoreVar` path (no iteration env, shared binding).

### 5.3 Nested blocks inside body

- Body statements already emit their own `EnterBlock`/`ExitBlock` (for `Stmt::Block`).
- `loop_ctx.blocks` tracks entered blocks. break/continue/return emit `ExitBlock` `loop_ctx.blocks` times. This already includes the iteration env if the compiler increments `blocks` when entering the iteration env.
- Design: when compiling a lexical loop, after `CreateIterationEnv`, increment `inner.blocks` by 1 (representing the iteration env) so break/continue/return exit it automatically. The explicit `ExitBlock` at the bottom is only for the normal fallthrough path; break/continue/return must NOT double-exit. Therefore:
  - Normal path: emit `SyncBinding` + `ExitBlock` at bottom.
  - break/continue/return: compiler's existing `ExitBlock` * blocks count includes the iteration env, so it exits the iteration env; do NOT emit an extra `ExitBlock` for the iteration env on those paths. The bottom `ExitBlock` is only on the fallthrough path.
  - This matches how body block scopes are already handled.

## 6. Environment restoration on break / continue / return / throw

### 6.1 break / continue / return

- Existing compiler emits `for _ in 0..loop_ctx.blocks { ExitBlock }` before `Jump`/`Return`. With iteration env counted in `blocks`, restoration is automatic.
- `return` inside a generator: `Return` handling saves/completes generator; env restoration already occurs via ExitBlock emission before `Return`. Good.
- `return` outside loops: function return does not need ExitBlock for function env (function env is popped with the frame). Block envs entered in the function body must be exited; existing code emits ExitBlock for `loop_ctx.blocks` only (0 outside loops). Risk: block envs in straight-line code rely on `ExitBlock` from `Stmt::Block` compilation, which is already emitted. Good. Ensure `Stmt::Block` compiles `EnterBlock ... ExitBlock` unconditionally (already does).

### 6.2 throw

- `Op::Throw` only sets `self.exception`; it does not unwind env.
- Problem: if an exception propagates out of a block/iteration env, `Frame.env` may remain pointing at the inner env, leaking bindings and causing stale-env reads if a catch in an outer scope runs in the same frame.
- Design: add `env: Env` to `Handler` (recorded at try-entry). When dispatching to a catch/finally:
  - restore `frame.env = handler.env` (the env at try entry) before running catch/finally.
  - For finally with abrupt completion, keep restoration consistent.
- Additionally, when unwinding frames (exception escapes a function), the frame is popped, so its env goes with it; no stale env persists in a caller's frame because each frame has its own `env`.
- For generator throw (`.throw()`), the same handler dispatch applies within the generator frame.

### 6.3 Generator yield

- `Yield` clones `Frame` including `env`/`parents`, so iteration env is preserved across suspension.
- On resume, the saved frame is restored; no additional env handling.
- If a generator is suspended inside an iteration env and later `.return()` is called, abrupt resume runs finally blocks; those emit ExitBlock as compiled. The saved frame's env is the iteration env, consistent.

## 7. Performance: avoid 200k env allocations when no closures

Per-iteration env allocation is `Rc<RefCell<Environment>>` with a fresh `HashMap`. For a 200k-iteration loop with no closure capturing the loop variable, this is wasteful and (per 9C) only observable through closures/eval.

### 7.1 Static gating (`needs_per_iteration_env`)

- Compiler pass over the loop body (and update expression) determines whether any construct could observe iteration-distinct environments:
  - function declarations/expressions, arrow functions,
  - `eval` / `new Function`,
  - nested loops that themselves need per-iteration envs,
  - `yield` (generator) inside body.
- If none of the above appear, compile the lexical loop WITHOUT `CreateIterationEnv` (current behavior: shared binding, mutations visible, no closure capture issue because no closure exists). This eliminates allocations for the common numeric loop case.
- Conservative: if unsure, allocate (correctness over performance).

### 7.2 Allocation-lite envs

- For loops that do need per-iteration envs, allocate a minimal env containing only the loop variable binding(s), with `parent = outer env`. Do not clone the outer bindings into it.
- Use `HashMap::with_capacity(bindings.len())` to avoid rehashing.
- Reuse a thread-local/VM-level pool of `Environment` shells? Because `Rc<RefCell<...>>` ownership makes pooling awkward; instead, consider representing a per-iteration env as a small `Vec<(String, Binding)>` behind `Rc` only when captured. Advanced: "lazy env" where the env object is created on first function definition evaluation in the body. But keep simple first.

### 7.3 CopyBinding cost

- `CopyBinding` resolves outer binding and clones a `Binding` (cheap: kind/state/mutable; `Value` clone is `Rc`-backed for objects). One clone per iteration per variable. Acceptable.
- `SyncBinding` similarly one write per iteration per variable.

### 7.4 GC interaction (prerequisite)

- Before/alongside implementing per-iteration envs, fix GC to traverse `Environment.parent` chains when marking from `Frame.env`, `Frame.parents`, captured envs, and generator frames. Otherwise closures capturing iteration envs may have outer values swept (9C section 6).
- Also mark captured environments of reachable closures; add per-iteration envs reachable from closures to roots.

## 8. Interaction with existing systems

- Function hoisting (Phase 10A): `var` hoisting to function env is separate; per-iteration envs only for lexical heads. `var` loop variables never get per-iteration envs.
- Closure capture (9B): closures capture `Frame.env` (which may be an iteration env) and `Frame.parents`. Because envs are `Rc`, the captured iteration env stays alive as long as the closure. Memory reclamation relies on GC + Rc drop.
- Try/catch/finally: handler records env at try entry (§6.2) to restore on catch/finally.

## 9. Risks and open questions

1. Continue semantics with iteration env: update must run in iteration env, then sync to outer before exit. Getting block counts wrong causes double-exit or env leak. Needs careful compiler changes and tests.
2. `SyncBinding` direction and timing must be verified for `break` (no sync needed? Actually if break exits iteration env without sync, outer loop variable retains pre-iteration value, but break leaves loop anyway, so no need). For normal and continue paths, sync required.
3. Performance gating heuristic may miss dynamic capture via `eval`; conservative allocation when `eval` present.
4. GC parent-chain fix is a prerequisite; without it, per-iteration envs introduce dangling references.

## 10. Implementation order (suggested)

1. GC: traverse `Environment.parent` chains (prerequisite).
2. Add opcodes `CreateIterationEnv`, `CopyBinding`, `SyncBinding`, `InitIterationBinding`; implement handlers.
3. Propagate `decl` kind in `ForIn`/`ForOf` codegen.
4. Implement lexical per-iteration env for `ForOf` first (simplest: value provided each iteration), with gating.
5. Extend to `ForIn`.
6. Extend to `For` (numeric) with sync propagation.
7. Add tests: closures capturing iteration variable observe distinct values; break/continue/return/throw/generator yield in loops; GC stress.
8. Benchmark; tune gating threshold.

Docs only; no code changes in this step.
