# Phase 9C Audit — Lexical Block Scope, Loop Environments & Control Flow (Agent C, docs only)

Scope: audit ECMAScript lexical block scope semantics as implemented in Bang! runtime, focusing on `var` hoisting, function environment creation/independence, per-iteration environments, for-in/for-of lexical binding scope, control flow with loop environments, and GC reachability. No edits to `vm.rs` / `compiler.rs` / `gc.rs`.

References:
- `dev/bang-runtime/crates/bang-engine/src/vm.rs` (`Environment`, `Frame`, `EnterBlock`/`ExitBlock`, `MakeFunction`, `resolve_binding`, loops, GC)
- `dev/bang-runtime/crates/bang-engine/src/compiler.rs` (block/for compilation, break/continue, hoisting)
- `dev/bang-runtime/crates/bang-engine/src/gc.rs` (`Heap::mark_value`, sweep)
- `agents/docs/phase9b-lifetime-audit.md`, `agents/docs/phase9a2-5-audit.md`

## 1. ECMAScript `var` hoisting semantics vs current implementation

Spec intent:
- `var` declarations are function-scoped (or global-scoped). Their binding is created at function entry (hoisted) and initialized to `undefined` before any statement runs. Reads before the declaration observe `undefined` (not TDZ).
- `let`/`const`/`class` are block-scoped and TDZ: binding created at block entry, uninitialized until declaration executes.
- A `var` inside a block/function body belongs to the nearest function/global scope, not the block.

Current implementation:
- Lexical (`let`/`const`/`class`) bindings are lowered via `collect_lexical_decls` (compiler.rs) which emits `Op::DeclareLexical` at block entry (creating an `Uninitialized` binding in the current block env), then `InitializeBinding` at declaration site. This matches TDZ for the block env.
- `var` declarations are compiled as `Stmt::VarDecl { kind: Var }` → `compile_pattern_binding(..., initialize=false)` → `Op::StoreVar(name)`. `StoreVar` calls `set_mutable_binding`, which resolves an existing binding; if none exists it **creates a new `Var` binding in the innermost (possibly block) env** (vm.rs ~5181). There is no hoisting pass for `var`: no function-scope binding is pre-created, and no `undefined` initialization occurs before statements.
- Consequently:
  - A `var` declared in a block may be bound in that block env rather than the function env, so it can be invisible to closures that captured only the function env, and it may disappear after `ExitBlock`.
  - Reads of a `var` before its declaration: `resolve_binding` returns `None` until `StoreVar` runs, so `get_binding_value` yields "not defined" instead of `undefined` (spec: hoisted `undefined`).
  - `var` in loops shares a single binding across iterations (no per-iteration env), which matches spec for `var` (shared), but combined with closure capture this produces the classic late-binding bug unless per-iteration env is created for lexical bindings.
- Risk: **high** for `var` hoisting/TDZ conformance; **medium** for block leakage on early returns.

Recommendation: implement a function-level hoisting pass that pre-creates `Var` bindings (initialized to `undefined`) in the function/global env before body execution; make `StoreVar` resolve to the function env for `Var` kind; never create `Var` bindings in block envs.

## 2. Function environment creation and independence

Spec intent:
- Each function call creates a new declarative environment (function env) whose `[[OuterEnv]]` is the captured lexical environment. Arrow functions share `this`/`arguments`/`super` with the enclosing env (lexical this) but still get their own binding container for parameters.
- Function envs are independent per invocation; reentrant calls do not share mutable binding state.

Current implementation:
- Non-arrow calls: `bind_params` creates a **new** `Env` (parent None) holding parameters + `arguments`; `Frame.env = env`, `Frame.parents = data.env.clone()` (the captured scope chain). Outer scope is reached via `Frame.parents`, not `env.parent`. Thus function-local bindings live in an independent env per call. Good.
- Arrow calls: `new_env()` (parent None) + `bind_params_arrow` (params only); `Frame.parents = data.env`. `this`/`arguments` are NOT inserted into the new env (arrow inherits via parents from captured scope). Good for lexical this, but note `bind_params_arrow` does not set `this`; relies on captured env. Fine.
- `MakeFunction` captures `Frame.parents` + `Frame.env` (current chain) into `FuncData.env`. Closures therefore capture the whole chain by `Rc` clone. Independence preserved: each call creates fresh env; closures over different calls capture different envs. Good.
- Caveat: `Frame.env` and `Frame.parents` are both `Rc<RefCell<Environment>>`. Reentrancy safety depends on no mutable borrow held across calls; GC reads `borrow()` while executing code may hold `borrow_mut()` (panic risk noted in 9B). Not a correctness-of-independence issue per se.
- Arrow function env has `parent: None` and does not link via `Environment.parent`; scope chain is represented by `Frame.parents`. This dual representation (env.parent chain vs Frame.parents vec) is the source of GC gaps (section 6).

Recommendation: keep per-call env creation; document that scope chain is `Frame.parents` (innermost→outer) plus `Frame.env`, while `Environment.parent` is used only for block envs. Consider unifying representation to reduce GC mismatch.

## 3. Per-iteration environment (CreatePerIterationEnvironment) spec

Spec intent (ES2024 14.7.4.8 / 14.7.5.7):
- For `for (let/const x in/of ...)` and `for (let/const x; ...; ...)`, each iteration creates a **new** lexical environment (per-iteration env) whose bindings are initialized from the current loop variable value. Closures created in the body capture that per-iteration env, so they observe distinct values.
- `var` loop variables do NOT get per-iteration envs (shared binding).

Current implementation:
- The compiler does **not** emit any per-iteration environment creation. `Stmt::For`/`ForIn`/`ForOf` compile the body in the same `loop_ctx` with no `EnterBlock` around the body (unless the body itself is a block statement, which gets its own block env per execution but is reused across iterations by popping/re-entering).
- `ForIn`/`ForOf` ignore the `decl` kind (`..`) and always use `compile_destructure(..., false)` (StoreVar), so lexical declarations are treated as assignment to an existing binding; no new binding/env per iteration.
- `CreatePerIterationEnvironment` is entirely absent (no hits in codebase).

Consequence: closures created in loop bodies over lexical loop variables capture the shared binding and observe the final value (classic bug). Also TDZ/const reassignment semantics for loop variables are weakened.

Recommendation: implement per-iteration env:
  - For lexical loop heads, emit `EnterBlock` at top of each iteration before binding the loop variable, and `ExitBlock` at continue/break/normal fallthrough (already have block-count on break/continue; ensure for-in/of paths too).
  - Ensure the loop variable binding is created fresh per iteration (DeclareLexical + InitializeBinding) rather than StoreVar.
  - Keep `var` heads using StoreVar in the function env (shared), no per-iteration env.

## 4. for-in / for-of lexical binding scope

Spec intent:
- `for (let x in obj)` / `for (const x of it)` create a fresh binding for `x` each iteration in a per-iteration env; closures capture it.
- Destructuring patterns in the head (`for (const {a,b} of ...)`) bind all names in the same per-iteration env.
- The loop body is evaluated in that env.

Current implementation:
- AST carries `decl: VarKind` for ForIn/ForOf, but compiler pattern-matches `Stmt::ForIn { target, object, body, .. }` and discards `decl`. Thus lexical vs var distinction is lost at codegen.
- Binding uses `compile_destructure(target, ..., false)` → `StoreVar` for every name. For a lexical head, if no prior binding exists, `set_mutable_binding` creates a `Var` binding in the innermost env (not necessarily per-iteration). `const` immutability is not enforced (StoreVar mutability check only if binding exists with mutable flag; newly created bindings are mutable=true).
- for-in keys and for-of values are computed into temporaries on the stack; no env interaction beyond StoreVar.
- Iterator closing on break (`ForOfEnd` calls `close_destr_iter` only at natural end; break jumps to end which includes `ForOfEnd`? In compiler, break patched to `end` which is after ForOfEnd push? Let's check: end = ops.len() after JumpIfFalse patch; then patch breaks to end; then Pop, ForOfEnd, RequireCompletion. Break's ExitBlock emitted before jump; then at end runs Pop/ForOfEnd. So iterator close happens. Good.)
- Risk: **high** for lexical scoping/closures in for-in/of; **medium** for const enforcement.

Recommendation: propagate `decl` into codegen; for lexical decls emit DeclareLexical + InitializeBinding per iteration inside a per-iteration block env; for var/assignment use existing StoreVar path.

## 5. Control flow (break/continue/return/throw) with loop environments

Current implementation observations:
- `break`/`continue` (compiler.rs) emit `for _ in 0..loop_ctx.blocks { ExitBlock }` before the jump, so block envs entered within the body are exited. Good, provided `loop_ctx.blocks` accurately tracks scoped blocks.
- `return` emits ExitBlock for `loop_ctx.blocks` before `Return`. Good.
- `throw` does not emit ExitBlock; it relies on exception handling/unwinding. Need check handler unwinding restores `fr.env`. Search try handling. Let me note: `Op::Throw` just sets exception; the main loop's handler dispatch may pop frames but env restoration? Not verified here. Risk: block env may persist if exception unwinds without ExitBlock. However `fr.env` points to innermost block env at throw time; if a catch in an outer scope runs, `fr.env` may still be inner block env → lexical bindings leak. Need audit/handle.
- Generator yield/return: `Yield` saves `Frame` (including env/parents) into `GeneratorState.frame`; on resume restores. Env lifetime preserved. `Return` in generator handles completion. Break/continue inside generator loops follow same ExitBlock emission at compile time. Good.
- `continue` target patching: in `for` loop, continue jumps to `cont_target` (update then condition), and update compiled with `loop_ctx` (note: in current code update compiled with outer `loop_ctx` after `*loop_ctx` restored? Actually at cont_target, loop_ctx is still inner? Let's see: inner.parent saved; during body loop_ctx=inner. After body, `(cont, brk)` captured; cont_target; update compiled with `loop_ctx`? Code uses `loop_ctx` variable which currently is `inner`? Wait `*loop_ctx = *inner.parent.unwrap()` happens at end after patching. At update line, `loop_ctx` is still the replaced inner? Let's inspect: `let mut inner...; let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());` so loop_ctx now none; inner.parent=outer. Body compiled with &mut inner. After body, `*loop_ctx` not yet restored. Then update uses `loop_ctx` (none!) — potential bug: update expression compiled with no loop context, so break/continue inside update? update is expression not statement, fine. blocks count in update? loop_ctx.blocks=0 for none, but update expression may contain blocks? Expressions don't enter blocks. OK.
- Risk: exception unwinding env restoration unverified; block count tracking across try/finally.

Recommendation: verify try/catch/finally handler dispatch restores env or emits ExitBlock equivalents; add tests for break/continue/return/throw out of nested blocks.

## 6. GC reachability of loop environments and closures

Builds on 9B:
- Environments are `Rc`-managed; GC marks heap cells only.
- `VM::gc` marks `f.env` and `f.parents` bindings (direct), but does **not** follow `Environment.parent`. Block envs entered during loops create child envs whose `parent` points to the function env; if a closure captures the block env, its direct bindings are marked (one level), but ancestors via `parent` are not (gap).
- For loops without per-iteration envs, no new envs are created by the loop itself, so GC gap is limited to explicit block envs in the body. If per-iteration envs are added (section 3), each iteration creates a block/lexical env; closures capturing them will rely on GC marking their `parent` chain for outer variables. The existing GC gap becomes more impactful: a closure created in a loop body capturing an outer (non-block) variable reachable only via `parent` may have that value swept.
- `Heap::mark_value` for `Cell::Func` walks captured envs' direct bindings but not `parent`. So closure-captured loop envs' outer bindings are unmarked → dangling risk increases with per-iteration envs.
- Generator frames in loops: `self.generators` retains frames/envs; GC marks them with same gap.
- Leak risk: completed generators never removed (9B #3); loop-created closures captured by a surviving closure keep their per-iteration env alive.

Recommendation before implementing per-iteration envs: fix GC to traverse `Environment.parent` chains when marking from frames, parents, and captured envs (9B/9A-2.5 recommendation). Otherwise per-iteration envs will introduce dangling references.

## 7. Risks and recommendations (summary)

High priority:
1. Implement `var` hoisting to function/global scope with `undefined` init.
2. Implement `CreatePerIterationEnvironment` for lexical for/for-in/for-of heads.
3. Propagate `decl` kind in ForIn/ForOf codegen; enforce const immutability.
4. Fix GC parent-chain traversal before/alongside per-iteration envs.

Medium priority:
5. Verify throw unwinding restores block env / emits ExitBlock; test break/continue/return/throw from nested blocks and try.
6. Clean up completed generator entries to avoid env leaks.
7. Unify scope-chain representation (env.parent vs Frame.parents) to simplify GC and reduce mismatch.

Low priority:
8. Document arrow function env inheritance and closure capture semantics.
9. Add regression tests for loops with closures capturing iteration variables (expect distinct values).

No code changes made in this audit. Docs only.
