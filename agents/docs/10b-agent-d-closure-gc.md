# Agent D Design — Closure / GC / Performance for Per-Iteration Environment

Scope: design (docs only) for reintroducing per-iteration environments in Bang! loops
without reintroducing the continue-hang regression, while keeping closure capture,
GC reachability, Rc cycle safety, and 200k-iteration performance acceptable.

References:
- `dev/bang-runtime/crates/bang-engine/src/vm.rs` (`Environment`, `EnvRef`, `Frame`, `MakeFunction`, `VM::gc`, loops)
- `dev/bang-runtime/crates/bang-engine/src/compiler.rs` (`Stmt::For/ForIn/ForOf`, block scope, break/continue)
- `dev/bang-runtime/crates/bang-engine/src/gc.rs` (`Heap::mark_value`, sweep)
- `agents/docs/phase9b-lifetime-audit.md`, `agents/docs/phase9c-audit.md`

## 1. Current closure capture mechanism

Closures capture scope by `Rc` clone, not by copy.

- `EnvRef = Rc<RefCell<Environment>>`.
- `Frame.env` is the innermost environment of the current frame.
- `Frame.parents: Vec<Env>` is the captured lexical chain (innermost→outer) used for
  function/global scope resolution. `Environment.parent` is used only for block envs.
- `Op::MakeFunction` builds `parents = frame.parents.clone()` then pushes
  `frame.env.clone()`. `FuncData.env = parents`. `Heap::alloc_func` stores it.
- On call, a fresh env is created for parameters; `Frame.parents = data.env.clone()`,
  so the closure observes the exact `Rc` environments that existed at definition time.
- Therefore any value stored in a captured env is shared mutably between the closure
  and the defining scope until that env is dropped. This is the mechanism that makes
  per-iteration envs necessary: without a fresh env per iteration, every closure
  created in a loop shares one binding and observes the final value.

## 2. Retention vs discard of per-iteration envs

A per-iteration env is a block-scoped lexical env created fresh each iteration for
lexical loop heads (`let`/`const`), analogous to `EnterBlock` but owned by the loop.

- **Discarded path:** if no closure is created during that iteration, the per-iteration
  env is released at `ExitBlock` (normal completion, `break`, `continue`, `return`).
  Rust `Rc` refcount reaches 0 and the `Environment` is dropped immediately. No GC
  involvement is required for the env itself.
- **Retained path:** if `MakeFunction` executes during the iteration, it pushes the
  current `frame.env` (the per-iteration env) into the new function's `parents`.
  The closure keeps that `Rc` alive even after `ExitBlock` runs, so the per-iteration
  binding survives with the value it had when the closure was created.
- **Child envs:** a block statement inside the loop body creates its own child env
  whose `parent` points at the per-iteration env. Such a child is dropped on
  `ExitBlock` unless a closure captured it; if captured, the parent chain keeps the
  per-iteration env alive transitively.
- **var heads:** `var` loop variables do NOT get a per-iteration env. They use
  `StoreVar` against the function/global env, so all iterations and closures share
  one binding (spec-correct for `var`).

## 3. GC reachability of per-iteration envs

Environments are `Rc`-managed, not GC-managed. GC only sees the `Value`s stored in
their bindings. This creates an execution-time vs GC-time mismatch that becomes
more severe once per-iteration envs exist.

Required prerequisite (must land before or with per-iteration envs):

- Add `mark_env(heap, env: EnvRef)` that marks every `BindingState::Initialized(v)`
  in `env` and recurses into `env.borrow().parent`.
- Use it in `VM::gc` for every frame env, generator frame env, and `globals`,
  replacing the current single-level binding extraction.
- Use it in `Heap::mark_value` for `Cell::Func`: for each captured env in
  `f.env`, call `mark_env` instead of reading only direct bindings. This closes
  the parent-chain gap for closure-captured per-iteration envs.

Reachability rules after this change:

- A live closure marks its captured per-iteration env's bindings and all ancestors.
- A frame executing inside a loop marks the current per-iteration env and ancestors.
- An unreachable closure is swept by `Heap::sweep`; dropping `Rc<FuncData>` releases
  the captured envs, which may then drop if no child/parent keeps them.
- Values in a per-iteration env that are not reachable from any GC root are swept
  normally; their indices are not referenced afterward because the env is dropped
  together with any closure that could observe them.

## 4. Rc reference cycles

The cycle is:

```
Environment E
  -- binding f: Initialized(Value::Func(C)) -->
     Heap cell C (Cell::Func)
       -- FuncData.env contains E (Rc) -->
          E
```

- Rust `Rc` cannot collect this cycle by itself.
- The cycle is broken by GC when the closure becomes unreachable: sweep drops
  `Cell::Func(C)`, releasing `Rc<FuncData>`, releasing the captured `EnvRef`s.
- If the closure is reachable, the cycle persists legitimately.
- Risk: a per-iteration env retained only through a child env's `parent` while its
  heap values are swept would leave stale indices. `mark_env` (section 3) prevents
  this by marking the parent chain whenever the child is reachable.
- Additional hygiene: clean up completed generator entries in `self.generators`
  during `VM::gc` so suspended frames do not keep per-iteration envs alive forever.

## 5. Performance: 200k iterations without closures

Requirement: a loop of 200k iterations that creates no closure must not allocate
200k environment objects.

Design:

- Do not allocate a per-iteration env unconditionally at runtime for every lexical
  loop. Instead, gate per-iteration env creation on a static property of the loop
  body: whether it (transitively) contains any function-creating construct
  (`FunctionExpression`, `ArrowFunction`, `FunctionDeclaration`, or a construct that
  may create a function such as `class` methods evaluated in the body).
- If the body contains no such construct, compile the loop exactly as today:
  lexical loop variable uses the existing shared binding path; no `EnterBlock`/
  `ExitBlock` per iteration beyond what the body itself requires. This keeps
  allocation O(1) for the common non-capturing case.
- If the body contains a function-creating construct, emit per-iteration env code
  (section 6). Allocation is then proportional to iterations that actually execute
  `MakeFunction`; for loops where the function is behind a never-taken branch, no
  env is allocated at runtime beyond the lexical binding already required.

Rationale: for non-capturing code, binding identity across iterations is not
observable except through closures, so sharing the binding is behaviorally
equivalent for all non-closure semantics. TDZ within a single iteration is still
enforced by the body's own block envs and `DeclareLexical`/`InitializeBinding`.

Conformance mode (optional): test harnesses may force per-iteration envs for all
lexical loops to validate spec semantics, at the cost of allocation. Production
default uses the static gate.

## 6. Compiler changes for per-iteration envs (closure case)

For `Stmt::For` with a lexical init (`let`/`const`) binding a simple identifier:

1. Compile `init` once (creates the initial binding in the outer function env).
2. At `top` (condition), after the condition test, before body:
   - `Op::LoadVar(name)` (current iteration value)
   - `Op::EnterBlock`
   - `Op::DeclareLexical { name, is_const }`
   - `Op::InitializeBinding(name)`
   - Set `inner.blocks = 1` so break/continue/return emit the matching `ExitBlock`.
3. Compile body statements with `&mut inner`.
4. Immediately after the body loop and before capturing `cont`:
   - `Op::ExitBlock` (closes the per-iteration env on normal fallthrough)
5. `cont_target = ops.len()`; compile update; patch `cont` to `cont_target`.
   - Continue jumps to `cont_target` after the per-iteration env has already been
     exited, so the next iteration re-enters a fresh env. This ordering is what
     avoids the previous continue hang.
6. `break` statements already emit `loop_ctx.blocks` `ExitBlock`s before jumping
   to `end`, so they exit the per-iteration env exactly once.

For `Stmt::ForIn` / `Stmt::ForOf`:

- Propagate `decl: VarKind` (already in AST) into codegen instead of discarding it.
- If `decl` is lexical:
  - After `ForInNext`/`ForOfNext` and the `JumpIfFalse`, create a per-iteration
    env: `EnterBlock`, then compile the target with a new `lexical = true` flag so
    `compile_destructure` emits `DeclareLexical` + `InitializeBinding` for each
    name instead of `StoreVar`, then `inner.blocks = 1`.
  - Body compiled with `&mut inner`.
  - `ExitBlock` after body, before continue patch.
- If `decl` is `var` or an assignment target: keep the existing `StoreVar` path
  and no per-iteration env.

`compile_destructure` gains a `lexical: bool` parameter. When true, for each
identifier target it emits `DeclareLexical` + `InitializeBinding` (TDZ-correct,
fresh binding in the current env) instead of `StoreVar`.

Block accounting invariants:

- `inner.blocks` is set to 1 only when a per-iteration `EnterBlock` was emitted.
- Nested `EnterBlock` (body block statements, if/try blocks) increments and
  restores `loop_ctx.blocks` as it already does.
- `break`/`continue`/`return` emit exactly `loop_ctx.blocks` `ExitBlock`s.
- `throw` relies on the handler dispatch; the handler must restore `frame.env` to
  the env captured at try entry (see section 7).

## 7. Exception unwinding and env restoration

Current throw path does not emit `ExitBlock`. With per-iteration envs, an exception
thrown inside a loop body must not leave `frame.env` pointing at a per-iteration
env that is about to be dropped.

Design:

- On `Op::Throw`, before propagating, record the current `frame.env` as the
  "throw origin". Handler dispatch, when unwinding to a catch in an outer scope,
  resets `frame.env` to the env that was active at the corresponding try entry.
- Alternatively, catch entry emits `EnterBlock`/scope setup using the saved try-env
  rather than the (possibly inner) current env.
- Add tests: `throw` from inside a loop body with a per-iteration env, caught by
  an outer try, must not observe stale per-iteration bindings and must not panic.

## 8. Tests to add (regression)

- Closure in loop: `for (let i=0; i<3; i++) { f[i] = () => i; }` yields 0,1,2.
- for-in/of lexical closure: distinct per-iteration values.
- Non-capturing loop: 200k iterations completes without 200k env allocations
  (measure via allocation counter or time bound).
- GC: closure over outer binding survives GC inside nested block; per-iteration
  env parent chain marked.
- break/continue/return/throw from nested blocks with per-iteration env.
- var loop: shared binding across iterations (classic bug preserved for `var`).

## 9. Implementation order

1. Land `mark_env` in `gc.rs`/`vm.rs` (prerequisite).
2. Add static `body_contains_closure` helper in compiler.
3. Reintroduce per-iteration env for `For` (simple ident) behind the static gate.
4. Extend `compile_destructure` with `lexical` flag; update ForIn/ForOf.
5. Fix throw unwinding env restoration.
6. Add regression tests and run test262 subset.

No code changes were made by this design doc.
