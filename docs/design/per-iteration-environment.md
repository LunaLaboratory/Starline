# Per-Iteration Environment Design

> This document is the central design for Phase 10B. It references three companion documents:
> - `environment-lifecycle.md` — Environment creation/restoration/ownership
> - `completion-unwind.md` — Completion and Environment unwind
> - `loop-bytecode.md` — LoopContext and opcode responsibilities


## 1. ECMAScript Specification Correspondence

### 1.1 `for` with lexical declaration (`for (let/const …; …; …)`)

- `ForLoopEvaluation` (lexical production) creates `loopEnv = NewDeclarativeEnvironment(oldEnv)`.
- Bound names are registered in `loopEnv` (CreateMutableBinding / CreateImmutableBinding).
- Initializer evaluated in `loopEnv`.
- `perIterationLets` = bound names (only for `let`, empty for `const`).
- `ForBodyEvaluation` calls `CreatePerIterationEnvironment(perIterationBindings)`:
  - Before first test, and after body but before increment.
  - On `continue`: step 5 (CreatePerIterationEnvironment) still runs, copying current value into fresh env, then step 6 (increment) runs in that fresh env.
  - On `break`/`return`/`throw`: no per-iteration env created, no increment; abrupt completion propagates.
- `CreatePerIterationEnvironment`: new declarative env whose `[[OuterEnv]]` is the **outer of the previous iteration env** (not the previous env itself). New binding initialized from `lastIterationEnv.GetBindingValue(name, true)`.

### 1.2 `for-in` / `for-of`

- Each iteration creates a fresh `iterationEnv` from `oldEnv` (not from previous iteration).
- `ForDeclarationBindingInstantiation` creates bindings in `iterationEnv`.
- Body evaluated in `iterationEnv`.
- On abrupt completion, `LexicalEnvironment` restored to `oldEnv`.
- `for-await-of` uses same per-iteration env, preserved across await suspension.

### 1.3 Differences

| Construct | Per-iteration env? | Shared binding? |
|---|---|---|
| `for (let x; …; …)` | yes (mutable copy) | no |
| `for (const x; …; …)` | no (single loopEnv binding) | yes (loopEnv) |
| `for (var x; …; …)` | no | yes (function/global env) |
| `for (let/const x in/of …)` | yes (fresh each iteration) | no |
| `for (var x in/of …)` | no | yes |

### 1.4 TDZ

- `loopEnv` bindings created before initializer evaluation (TDZ window).
- `CreatePerIterationEnvironment` calls `CreateMutableBinding` + `InitializeBinding` (immediate, no TDZ window in per-iteration env).
- Closures capturing per-iteration env observe initialized binding.

## 2. Current VM Execution Model

- `EnvRef = Rc<RefCell<Environment>>`, `Environment { parent, bindings, is_block }`.
- `Frame.env` = innermost env; `Frame.parents` = captured lexical chain (function/global).
- `resolve_binding`: searches frame.env → frame.parents → each env.parent chain → globals.
- `create_binding`, `initialize_binding`, `get_binding_value`, `set_mutable_binding` (9A-2.2).
- `EnterBlock`/`ExitBlock`: push/pop child env on frame.env.
- Generator yield: clones Frame (env + parents) → preserved on resume.
- GC: must traverse Environment.parent chains (currently a gap — prerequisite for per-iteration envs).

## 3. Environment Lifecycle

- **Created**: per-iteration (EnterBlock-like), block (EnterBlock), function call (new_env).
- **Retained**: if a closure captures it (Rc refcount > 0), or if a generator is suspended in it.
- **Discarded**: on normal completion, break, continue, return, throw (ExitBlock restores parent; Rc may drop).
- **GC**: Environment is Rc-managed, not GC-managed. GC marks Values inside bindings and must traverse parent chains.

## 4. Bytecode / Opcode Design

New opcodes needed:
- `CreateIterationEnv { bindings: Vec<(String, BindingKind)> }` — creates fresh env with parent = current, declares+initializes from current value.
- No new exit opcode needed (ExitBlock handles restoration).

For `for (let x)`:
```
init (in outer env)
loop:
  LoadVar(x)           // current value
  EnterBlock           // new env, parent = current
  DeclareLexical { x, is_const }
  InitializeBinding(x) // from loaded value
  body (in new env)
  // update runs in new env
  update; Pop
  // next iteration: LoadVar reads from current (new env) — but we need to
  // create another new env. Current env is still the per-iteration env.
  // → Need ExitBlock before next EnterBlock? Or keep current env?
```

Key insight: each iteration creates a NEW env. The current env at end of iteration is the per-iteration env. Next iteration: LoadVar reads from it, EnterBlock creates child (parent = per-iteration env). This chains envs infinitely. 

Better: after update, the next iteration should create a new env with parent = the ORIGINAL outer env (not the previous per-iteration env). So we need to track the "loop outer env" separately.

Solution: store the loop outer env. On each iteration:
- LoadVar(x) from current env
- EnterBlock with parent = loop_outer_env (not current env)
- DeclareLexical + InitializeBinding
- body + update
- (No ExitBlock — keep as current for closures; next iteration's EnterBlock parent is loop_outer_env)

But EnterBlock currently sets parent = current env. Need a variant: `EnterIterationEnv { parent: ... }` or store loop_outer_env in a frame slot.

Simpler: add `loop_outer_env: Option<EnvRef>` to Frame, set at loop entry. EnterBlock for iteration uses it as parent.

## 5. Loop Control Flow

- `continue`: jump to update (in current per-iteration env). Update runs. Jump to top. Top creates new env from current (LoadVar reads current i). No hang.
- `break`/`return`/`throw`: exit loop. Per-iteration env stays alive (closures). Frame.env reverts via ExitBlock for nested blocks.
- Nested blocks: increment inner.blocks. break/continue/return emit ExitBlock * inner.blocks.

## 6. Closure Capture

- Closures capture `frame.env` (Rc). Per-iteration env stays alive via Rc as long as closure exists.
- Multiple closures in same iteration share the same per-iteration env.
- Closures in different iterations capture different envs → distinct values.
- Parent chain: per-iteration env → loop outer env → function env → globals.

## 7. GC / Memory Management

- GC must traverse Environment.parent chains (currently a gap).
- mark_env: mark all Initialized values, recurse to parent.
- mark_value for Func: mark captured envs via mark_env.
- Rc cycles: closure → env → binding → closure. Broken by GC sweep dropping unreachable cells.
- Performance: only create per-iteration env when body contains function-creating construct (static gating). For non-capturing loops, use shared binding (no env allocation).

## 8. Performance Strategy

- Static gating: compiler pass detects function-creating constructs in loop body. If none, skip per-iteration env.
- Allocation-lite: `HashMap::with_capacity(bindings.len())`.
- Conformance mode: force per-iteration envs for all lexical loops (testing).

## 9. Test Plan

- Basic: `for (let i=0; i<3; i++) { f.push(() => i); }` → [0,1,2]
- Continue: `for (let i=0; i<3; i++) { if (i===1) continue; f.push(() => i); }` → [0,2]
- Break/return/throw in loop with per-iteration env
- Nested loops
- Generator + loop
- TDZ in per-iteration
- const in loop (no reassignment, TypeError on reassign)
- var in loop (shared [3,3,3])
- 200k iteration performance (no closures → no env allocation)
- GC stress: closures over per-iteration envs survive GC

## 10. Migration Plan

1. Land GC parent-chain traversal (prerequisite).
2. Add opcodes CreateIterationEnv, CopyBinding, etc.
3. Implement handlers.
4. Propagate decl kind in ForIn/ForOf.
5. Implement classic for per-iteration env.
6. Implement for-in/of per-iteration env.
7. Add static gating for performance.
8. Add tests and run Test262.
9. Verify no regression (1125 pass baseline).

No code changes in this design phase.


## Revision (2026/11/01) — Design Corrections

### Correction 1: No "copy back to outer" for continue

The original design proposed "copy back to outer" on continue, which risks infinite loops (as seen in the 9C regression). The correct spec-aligned approach:

- Each iteration creates a **new** env whose parent is the **loop outer env** (constant, not the previous per-iteration env).
- The value is propagated via `LoadVar` at the start of the next iteration (reading from the current per-iteration env before creating the new one).
- No "copy back" is needed. The previous per-iteration env stays alive for closures via `Rc`.
- `continue`: jump to update (in current per-iteration env). Update runs. Jump to top. Top: LoadVar reads current (updated) value, CreateIterationEnv creates fresh env. No hang.

### Correction 2: Static gating is insufficient for `eval`

Static gating based solely on syntax (function-creating constructs) is **insufficient** because:
- `eval()` can dynamically create functions that capture the loop variable.
- `new Function(...)` can do the same.
- Indirect eval bypasses static analysis.

Conservative approach: gate on the **ABSENCE** of:
- FunctionExpression, ArrowFunction, FunctionDeclaration
- `eval` / `new Function` (any identifier named `eval` or property access `...eval`)
- Nested loops (which may contain the above)
- `yield` / `await` in generator/async contexts

If ANY of these are present (or uncertain), **ALWAYS** create per-iteration envs. Only skip when the body is statically provable to contain no function-creating or eval construct.

Additionally, even for non-capturing loops, if the loop body contains a `break`/`continue`/`return`/`throw` that exits early, the env is created and immediately... no — if gating says skip, no env is created at all, and the loop variable uses the shared loopEnv binding (spec allows this for non-capturing code since binding identity is unobservable without closures).

Edge case: `eval` inside a loop that doesn't create functions but reads the loop variable — eval could observe the binding. Conservative: if `eval` is present, always create per-iteration envs.

### Correction 3: Parent chain for iteration envs

Each per-iteration env's parent is the **loop outer env** (constant), not the previous per-iteration env. This avoids infinite env chains and ensures outer variable access works correctly.

### Correction 4: No ExitBlock on normal path

On normal completion (no break/continue/return/throw), no ExitBlock is emitted for the per-iteration env. The env stays as `frame.env` for the next iteration's LoadVar. The env is retained for closures via Rc. This avoids the env chain growing.

On break/continue/return/throw: nested block ExitBlocks are emitted (via `loop_ctx.blocks`), which may include the per-iteration env if counted. The per-iteration env count should be tracked separately from nested blocks to avoid over-exit.

### Revision status

These corrections supersede the original "copy back to outer" and "static gating" sections. The design is now ready for implementation review.


## Execution Model Timeline (Revision 2)

This section specifies the exact sequence of environment operations across iterations,
addressing the concern that "copy back" semantics and value propagation must be verified
independently.

### Classic `for (let x = init; test; update) body`

Environment variables:
- `outer_env` = the env active when the loop is entered (function/block env).
- `loop_env` = created once at loop entry (lexical declarations registered here).
- `iter_env_N` = per-iteration env for iteration N (parent = loop_env's outer, i.e., `outer_env`).

#### Iteration 0 (first):

```
1. init evaluated in loop_env: x = init_value
   (loopEnv binding x = init_value, state = Initialized)
2. test evaluated in loop_env: x < n  (reads loopEnv.x)
3. [if false: exit loop, env = loop_env's parent (outer_env)]
4. CreateIterationEnv: 
     cur = loop_env
     outer = cur.parent (= outer_env)
     new_env = Environment { parent: Some(outer), bindings: { x: Uninitialized }, is_block: true }
     x_val = cur.get_binding_value(x)  // = init_value
     new_env.bindings[x] = Initialized(x_val)
     frame.env = new_env  (iter_env_0)
5. body executes in iter_env_0
   - x resolves to iter_env_0.x
   - closures created here capture iter_env_0 (Rc)
6. update executes in iter_env_0 (e.g., x++)
   - iter_env_0.x becomes updated value
7. Jump to step 2 (next iteration)
```

#### Iteration 1 (subsequent):

```
1. test evaluated in iter_env_0: x < n  (reads iter_env_0.x = updated value)
   [NOTE: current env is still iter_env_0 from previous iteration's update]
2. [if false: exit loop]
3. CreateIterationEnv:
     cur = iter_env_0  (current env)
     outer = cur.parent (= outer_env, NOT iter_env_0)
     new_env = Environment { parent: Some(outer), bindings: { x: Uninitialized }, is_block: true }
     x_val = cur.get_binding_value(x)  // = updated value from iter_env_0
     new_env.bindings[x] = Initialized(x_val)
     frame.env = new_env  (iter_env_1)
4. body executes in iter_env_1
5. update executes in iter_env_1
6. Jump to step 1 of next iteration
```

#### Key properties:

- **No "copy back"**: The previous per-iteration env (iter_env_0) is NOT modified. The value is READ from it at the start of the next iteration (step 3, `cur.get_binding_value`), then written into the new env. The old env retains its final value (for closures).
- **Closures capture distinct values**: A closure created in iteration 0 captures iter_env_0 (whose x = value at that time). Even if later iterations modify their own x, iter_env_0.x is never modified (each iteration has its own binding).
- **continue**: jumps to step 6 (update) of the current iteration. Update runs in iter_env_N. Jump to step 1 of next iteration. CreateIterationEnv reads from iter_env_N (current). No hang.
- **break**: exits loop. No CreateIterationEnv. frame.env remains iter_env_N (or reverts if nested blocks). The per-iteration env stays alive via Rc (closures) or is dropped.
- **return**: frame is popped. Per-iteration env retained by closures via Rc.
- **throw**: propagates. Per-iteration env retained by closures via Rc. Handler dispatch restores frame.env to try-entry env.

#### Critical distinction: value propagation vs binding identity

- **Value propagation**: iter_env_{N+1}.x = iter_env_N.x (after update). This is a VALUE copy, not a binding reference. The bindings are distinct.
- **Binding identity**: each iteration has its own Binding object in its own Environment. Closures capture the Environment (and thus the Binding), not the value.

### `for (let x in obj)` / `for (let x of iterable)`

Each iteration creates a fresh env from `oldEnv` (the loop's enclosing env), NOT from the previous iteration:

```
iter 0:
  CreateIterationEnv: parent = oldEnv, x = first_value
  body in iter_env_0
iter 1:
  CreateIterationEnv: parent = oldEnv, x = second_value
  body in iter_env_1
```

No value propagation between iterations (each iteration's value comes from the iterator). `continue` jumps to next iteration (which creates a fresh env). No copy needed.

### `for (const x of iterable)`

No per-iteration env needed (const binding is immutable, loopEnv binding suffices). But spec says fresh iterationEnv is created for const too. For simplicity and correctness, create per-iteration env for const as well (immutable binding). Performance impact is minimal for const (rare in hot loops).

Actually, per spec: `perIterationLets` is empty for const, so `CreatePerIterationEnvironment` does nothing (no bindings to copy). But a fresh env is still created? No — if perIterationBindings is empty, CreatePerIterationEnvironment returns immediately (step 1: "If perIterationBindings has any elements"). So no new env for const. The const binding stays in loopEnv. Good. We follow spec: only create iteration env if there are per-iteration bindings (let only).

## Static Gating (Performance)

Conservative approach: create per-iteration env UNLESS the loop body is statically proven to contain NO:
- FunctionExpression / ArrowFunction / FunctionDeclaration
- `eval` / `new Function` (identifier or property access)
- Nested loops
- `yield` / `await`

If ANY of these are present or uncertain → ALWAYS create per-iteration envs.
If NONE are present → skip per-iteration env (shared binding, spec-equivalent for non-capturing code).

This is an optimization, not a semantic requirement. The gate is conservative (false positives allocate, false negatives would be incorrect). When in doubt, allocate.

## Open Design Questions (for review)

1. Should `CreateIterationEnv` be a single opcode (with bindings list) or multiple ops (EnterBlock + DeclareLexical + InitializeBinding)?
   - Single opcode is cleaner and ensures atomicity.
   - Multiple ops allows reuse of existing infrastructure.
   - Recommendation: single opcode for clarity, but internally uses existing env creation.

2. How to handle the loop outer env reference?
   - Option A: Store in Frame (`loop_outer_env: Option<EnvRef>`).
   - Option B: Store in a VM-level stack.
   - Recommendation: Option A (frame-local, simpler).

3. Should per-iteration envs be created for `for-in`/`for-of` with `var` heads?
   - No (var is shared). Only lexical heads get iteration envs.

4. How to handle `for (let x = 0; x < n; x++)` where x is never captured?
   - Static gating skips env creation. x uses loopEnv binding (shared). Correct because binding identity is unobservable without closures.


## Execution Model (Revision 3 — Corrected CreateIterationEnv Placement)

### Corrected sequence for `for (let x = init; test; update) body`

```
INITIALIZATION (once):
  loopEnv = NewDeclarativeEnvironment(outer_env)
  init evaluated in loopEnv  (x = init_value)
  perIterationBindings = [x]  (let only; empty for const)

FIRST ITERATION ENV:
  CreateIterationEnv
    parent = loopEnv.[[OuterEnv]] (= outer_env)
    bindings = { x: loopEnv.GetBindingValue(x) }  (= init_value)
  frame.env = iter_env_0

LOOP:
  test evaluated in current env (iter_env_0 on first, iter_env_N on subsequent)
  if false: return iterationResult (restore env to outer_env)

  body evaluated in current env
    - closures capture current env (iter_env_N) with current x value
    - closures observe x = value at body execution time

  break / return / throw:
    normal abrupt completion (no CreateIterationEnv, no update)
    env restoration per control flow rules

  normal completion / continue:
    CreateIterationEnv
      parent = loopEnv.[[OuterEnv]] (= outer_env)
      bindings = { x: current_env.GetBindingValue(x) }  (= value after body/update)
    frame.env = iter_env_{N+1}

  update evaluated in iter_env_{N+1}
    - x++ modifies iter_env_{N+1}.x

  jump to LOOP (test in iter_env_{N+1})
```

### Value propagation trace

| Step | Environment | x value | Closure captures |
|------|-------------|---------|------------------|
| init | loopEnv | 0 | — |
| CreateIterationEnv (iter 0) | iter_env_0 | 0 (from loopEnv) | — |
| body (iter 0) | iter_env_0 | 0 | Env0 → x=0 |
| CreateIterationEnv (iter 1) | iter_env_1 | 0 (from iter_env_0, before update!) | — |
| update (iter 0) | iter_env_1 | 1 | — |
| body (iter 1) | iter_env_1 | 1 | Env1 → x=1 |
| CreateIterationEnv (iter 2) | iter_env_2 | 1 | — |
| update (iter 1) | iter_env_2 | 2 | — |
| body (iter 2) | iter_env_2 | 2 | Env2 → x=2 |
| CreateIterationEnv (iter 3) | iter_env_3 | 2 | — |
| update (iter 2) | iter_env_3 | 3 | — |
| test: 3 < 3 → false, exit | — | — | — |

Result: closures capture Env0 (x=0), Env1 (x=1), Env2 (x=2) → [0, 1, 2]. Correct.

### continue semantics

On `continue`:
1. LoopContinues(continue, labelSet) is true → do not return.
2. Step 5 (CreateIterationEnv) runs: new env created from current (updated by body).
3. Step 6 (update) runs in new env.
4. Next iteration: test in new env.

`continue` does NOT skip update. This matches spec.

### break / return / throw semantics

On `break`/`return`/`throw`:
1. LoopContinues is false → ForBodyEvaluation returns immediately.
2. No CreateIterationEnv, no update.
3. Abrupt completion propagates.
4. ForLoopEvaluation restores LexicalEnvironment to oldEnv.
5. Environment restoration: nested block ExitBlocks are emitted by compiler (loop_ctx.blocks count). Per-iteration env is retained via Rc for closures.

### Static Gating (conservative)

Per-iteration env is created UNLESS the loop body is statically proven to contain NONE of:
- FunctionExpression, ArrowFunction, FunctionDeclaration
- `eval` / `new Function` (identifier or property access)
- Nested loops
- `yield` / `await`

If ANY are present or uncertain → ALWAYS create per-iteration envs.
This is an optimization; correctness is preserved by always creating envs when uncertain.

### Open design questions (revised)

1. CreateIterationEnv as single opcode (recommended) vs multiple ops.
2. Loop outer env reference: store in Frame (recommended) vs VM stack.
3. For-in/of: each iteration creates fresh env from oldEnv (not from previous iteration). No value propagation between iterations.
4. GC: traverse Environment.parent chains (prerequisite). Mark all Initialized values.
5. 200k performance: static gating skips env allocation for non-capturing loops.


## Completion and Environment Restoration

### Completion Semantics

| Completion | CreateIterationEnv? | Update runs? | Environment restoration |
|------------|---------------------|--------------|------------------------|
| Normal (test false) | No (loop exits) | No | Frame.env reverts to loop outer env via ExitBlock |
| Normal (body completes) | Yes (before update) | Yes (in new env) | New env stays current for next iteration |
| Continue | Yes (before update) | Yes (in new env) | New env stays current for next iteration |
| Break | No | No | ExitBlock for nested blocks only; per-iteration env retained via Rc for closures |
| Return | No | No | Frame popped; per-iteration env retained via Rc for closures |
| Throw | No | No | Frame.env restored to try-entry env by handler dispatch; per-iteration env retained via Rc for closures |

### Environment Restoration Rules

1. **Normal completion (body finishes, test still true):**
   - CreateIterationEnv creates a new env (parent = loop outer env).
   - Body already ran in the previous env.
   - Update runs in the new env.
   - The new env becomes the current frame.env.
   - No ExitBlock emitted (env stays current for next iteration's LoadVar).

2. **Continue:**
   - The `continue` statement jumps to the update label.
   - Before jumping, ExitBlock is emitted for nested blocks only (not the per-iteration env).
   - Update runs in the current per-iteration env.
   - Jump to top. Top: LoadVar reads current value, CreateIterationEnv creates fresh env.
   - No hang because each iteration creates a NEW env; the previous env is retained via Rc.

3. **Break:**
   - ExitBlock is emitted for all nested blocks (including per-iteration env if counted).
   - Jump to loop end. No CreateIterationEnv, no update.
   - The per-iteration env stays alive via Rc (closures may reference it).
   - Frame.env reverts to the env at loop entry (or parent if ExitBlock ran).

4. **Return:**
   - ExitBlock emitted for nested blocks (including per-iteration env).
   - Op::Return executes. Frame is popped.
   - Per-iteration env retained via Rc for any closures that captured it.

5. **Throw:**
   - The thrown value propagates. Frame.env may remain as the per-iteration env.
   - Handler dispatch (try/catch) must restore frame.env to the env at try-entry.
   - If no handler, frame is popped (env goes with it; closures retain via Rc).

### Frame Environment Stack

Frame does not need a separate env stack. Environment restoration uses:
- `Environment.parent` chain (for block/per-iteration envs).
- `Frame.parents` (captured lexical chain for function/global scope).
- `ExitBlock` op: `frame.env = frame.env.borrow().parent.clone()` (if present).

For abrupt completions crossing multiple block levels, the compiler emits `ExitBlock` N times (where N = loop_ctx.blocks) before the jump. This includes per-iteration envs and nested block envs.

## Generator and GC Lifecycle

### Suspend (Yield)

1. `Op::Yield` clones the current Frame (including `env` and `parents`) into `GeneratorState.frame`.
2. Frames are popped to `resume_frames` level.
3. Value stack segment is saved.
4. The per-iteration env (if suspended inside one) is retained via Rc (frame.env clone).

### Resume

1. Saved Frame is restored (pushed back).
2. `env` and `parents` are restored exactly.
3. Execution continues from saved ip.
4. If suspended inside a per-iteration env, the same env is current.

### Critical: no double CreateIterationEnv on resume

- If yield occurs inside the body (after CreateIterationEnv), resume continues in the per-iteration env. No new CreateIterationEnv is emitted (it was already executed before yield).
- If yield occurs in the update expression, resume continues in the per-iteration env. The update completes, then jumps to top. Top: LoadVar reads current value, CreateIterationEnv creates fresh env.

### GC Reachability

Mark roots:
1. **Active frames**: mark `frame.env` and walk `Environment.parent` chain. Mark all `BindingState::Initialized(Value)` in each env.
2. **Suspended generators**: mark `gen.frame.env` and walk parent chain. Mark all bindings.
3. **Closures (Cell::Func)**: mark captured envs via `mark_env` (walk parent chain).
4. **Globals**: mark `globals` env and parent chain.

Rc vs GC:
- `Rc<RefCell<Environment>>` keeps environments alive at the Rust level as long as any reference exists (frames, closures, generators, parent chains).
- GC mark/sweep operates on heap Values, not on `Rc`-managed environments.
- When a closure becomes unreachable, GC sweep drops `Cell::Func`, releasing `Rc<FuncData>`, which releases captured `EnvRef`s. If no other reference exists, the Environment is dropped.
- `Rc` cycles (closure -> env -> binding -> closure) are broken by GC sweep (GC drops the cell, releasing the Rc).
- Risk: `Rc` may keep an environment alive even after GC considers it unreachable, if a Rust reference (e.g., in a suspended generator) still holds it. This is correct behavior (the generator is still reachable).

### Memory reclamation

- `Rc` drop frees the Environment when refcount reaches 0.
- GC sweep frees heap Values (including Func cells).
- Order: GC sweep may drop Func cells, releasing EnvRcs. Env drop frees bindings (Value clones decrement Rc for objects).
- Completed generators: should be cleaned up during GC to release their frames/envs. Currently `self.generators` retains completed entries; cleanup needed.

## Performance and Regression Validation

### 200k Iteration Test Plan

| Case | Condition | Measurement |
|------|-----------|-------------|
| A | `for (let i=0; i<200000; i++) { arr[i] = i*2; }` (no closure) | Environment allocation count, execution time, peak memory |
| B | `for (let i=0; i<200000; i++) { fns.push(() => i); }` (closure) | Environment allocation count, execution time, peak memory, GC count |
| C | Case B + retain all closures | Max memory, GC sweep behavior |
| D | Nested `for (let i) { for (let j) { ... } }` (1000x1000) | Environment chain depth, allocation count |
| E | `for (let i=0; i<200000; i++) { if (i===100000) continue; ... }` | Control flow overhead |
| F | Generator with `yield` inside loop (1000 iterations) | Suspend/resume cost, env retention |

Measurements:
- Execution time (ms)
- Environment allocation count (instrument `new_env` / `EnterBlock` / `CreateIterationEnv`)
- GC invocation count
- Peak memory (RSS or heap size)
- Comparison against baseline (current implementation without per-iteration envs)

Gate: Case A must not regress vs baseline (no env allocation when gated off). Case B allocation count = number of iterations where body contains function creation.

### Test262 Regression Validation

- Baseline: 1125 pass / 110 fail / 485 skip
- After implementation: run full Test262 suite
- Gate: pass count >= 1125, no new failures in existing pass set
- New pass count tracked (per-iteration env may fix some `for (let)` closure tests)

### Independent Tests (Agent E)

1. Basic closure capture: `for (let i=0; i<3; i++) { f.push(() => i); }` → [0,1,2]
2. Continue: `for (let i=0; i<5; i++) { if (i===2) continue; values.push(i); }` → [0,1,3,4]
3. Break: loop exits, no env leak
4. Return inside loop (in function) → env cleaned up
5. Throw inside loop → env restored by handler
6. Nested loops → distinct bindings
7. Generator + loop → suspend/resume preserves env
8. TDZ: `for (let i=0; i<3; i++) { console.log(i_before_decl); let j = i; }` → ReferenceError
9. const: `for (const i=0; i<3; i++)` → TypeError on reassign (or parse error)
10. var: `for (var i=0; i<3; i++) { f.push(() => i); }` → [3,3,3]


## Revision 4 — Loop Termination, GC/Rc Lifecycle, Static Gating Refinement

### 1. Loop Termination Environment Restoration

The Completion table must distinguish loop env restoration from nested block ExitBlock.

| Completion | CreateIterationEnv | Update runs? | Loop env restoration |
|------------|-------------------|--------------|---------------------|
| Normal (test false) | No | No | frame.env → loop outer env (explicit restoration) |
| Normal (body completes) | Yes (before update) | Yes (new env) | New env stays current |
| Continue | Yes (before update) | Yes (new env) | New env stays current |
| Break | No | No | frame.env → loop outer env (explicit restoration) |
| Return | No | No | Frame popped (env goes with frame) |
| Throw | No | No | Handler restores frame.env to try-entry env |

Critical distinction:
- Nested `Stmt::Block` emits its own EnterBlock/ExitBlock (tracked via `loop_ctx.blocks`).
- The loop's own env (loopEnv + per-iteration env) is restored SEPARATELY.
- On Break/Return/Throw, the compiler emits `ExitBlock` for `loop_ctx.blocks` (nested blocks + per-iteration env if counted).
- On normal loop exit (test false), an explicit `ExitBlock` (or env restoration) must be emitted to revert frame.env to loop outer env.
- On Return/Throw, the frame is popped, so frame.env goes with it. Closures retain per-iteration envs via Rc.

Implementation: after the loop's `end:` label, emit `ExitBlock` (or set frame.env = loop_outer_env) to ensure frame.env is restored. For Return/Throw, the frame pop handles cleanup.

### 2. GC / Rc Lifecycle

#### Mark Phase

GC roots (in order):
1. Active frames: frame.env + frame.parents (walk Environment.parent chain for each)
2. Suspended generators: gen.frame.env + gen.frame.parents (walk parent chain)
3. Globals: globals env + parent chain
4. Closures (Cell::Func): f.env (walk parent chain for each captured env)

mark_env(env):
  cur = env
  while cur is Some:
    for binding in cur.bindings:
      if binding.state == Initialized(v): mark_value(v)
    cur = cur.parent

#### Sweep Phase

- Sweep drops unreachable heap cells (including Func cells).
- Dropping Func cell releases Rc<FuncData>, which releases captured EnvRefs.
- If an Environment's refcount reaches 0, it is dropped (Rust Rc handles this).
- Binding values (Value clones) are dropped, decrementing Rc for objects.

#### Rc Cycle Handling

Cycle: Closure -> Env -> Binding -> Closure (via Rc)
- Rust Rc cannot collect this cycle.
- GC breaks the cycle: when the closure becomes unreachable, GC sweep drops the Func cell, releasing the captured EnvRef. If no other reference exists, the Environment drops.
- Prerequisite: mark_env must traverse parent chains (currently a gap). Without this, outer bindings captured only via parent may be swept while the env is still referenced.

#### Generator Suspend/Resume State

When a generator yields inside a per-iteration env:
- `Yield` clones the Frame (env + parents) into GeneratorState.frame.
- The per-iteration env is retained via Rc (frame.env clone).
- On resume: saved Frame is restored (pushed back), env/parents restored.
- The saved env must remain valid (not swept) while the generator is reachable.
- GC must mark suspended generator frames (gen.frame.env + parent chain).

Frame preservation (clone vs move):
- `Yield` clones the Frame (including env and parents) — the original frame stays on the stack until popped.
- On suspension, frames are popped to resume_frames level; the saved frame is in GeneratorState.
- On resume, the saved frame is pushed back. No ownership transfer; clone + restore.

#### Memory Reclamation

- Completed generators: clean up `self.generators` entries during GC to release frames/envs.
- Per-iteration envs without closures: dropped immediately on ExitBlock (Rc refcount 0).
- Per-iteration envs with closures: retained until closure becomes unreachable and GC sweeps it.

### 3. Static Gating Refinement

Static gating determines whether per-iteration envs are created. The analysis must cover:

Scope of analysis (all of these):
- init expression
- test expression
- body (including nested blocks, functions, try/catch/finally)
- update expression
- nested loops, if/else, switch

Constructs that force per-iteration env creation:
- FunctionExpression, ArrowFunction, FunctionDeclaration
- `eval` (direct or indirect) — conservative: any identifier named `eval` or property access `...eval`
- `new Function(...)` — conservative condition (note: new Function does not capture local lexical env per spec, but treated conservatively)
- Nested loops (which may contain the above)
- `yield` / `await` in generator/async contexts
- `with` statement (if supported)
- `debugger` (if it can observe bindings)

Safety rule: if ANY of the above are present OR analysis is inconclusive → ALWAYS create per-iteration envs. Only skip when the body is statically provable to contain none of these.

### 4. Binding Copy Specification

When CreateIterationEnv copies bindings from the previous env, the following must be preserved:

- Binding name
- Current value (Value clone)
- Mutable flag (let → mutable, const → immutable)
- Initialized state (always Initialized after copy; TDZ window only in loopEnv, not in per-iteration env)
- Binding kind (Let/Const)

For destructuring loop heads (`for (const {a,b} of ...)`), all bound names are created in the same per-iteration env and initialized from the destructuring result.

### 5. Implementation Order (finalized)

| Phase | Work | Completion criteria |
|-------|------|---------------------|
| 10B-1 | GC parent-chain traversal | Environment parent chain marked in gc.rs |
| 10B-2 | Environment / Frame foundation | Loop outer env + restoration ops |
| 10B-3 | CreateIterationEnv opcode | Binding attributes preserved on copy |
| 10B-4 | Classic `for (let)` | Closure / continue / break normal |
| 10B-5 | Generator integration | Suspend / Resume normal |
| 10B-6 | `for-in/of` | Lexical binding per-iteration env |
| 10B-7 | Static gating | Non-capturing case optimized |
| 10B-8 | Regression / Performance | Test262 + 200k benchmark |

### 6. Open Design Questions (resolved)

1. CreateIterationEnv: single opcode (confirmed).
2. Loop outer env: stored in Frame as `loop_outer_env: Option<EnvRef>` (confirmed).
3. For-in/of with var heads: no per-iteration env (var is shared) (confirmed).
4. GC parent-chain: prerequisite, must land first (confirmed).
