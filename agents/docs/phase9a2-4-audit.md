# Phase 9A-2.4 Audit (Agent C, docs only)

Scope: audit lexical block scope integration across control flow, generators, closures, GC,
static-block lexical `this`, and `Rc<RefCell<Environment>>` cycles. No edits to
`vm.rs` / `compiler.rs` / `gc.rs`.

References:
- `dev/bang-runtime/crates/bang-engine/src/vm.rs`
- `dev/bang-runtime/crates/bang-engine/src/compiler.rs`
- `dev/bang-runtime/crates/bang-engine/src/gc.rs`
- `agents/docs/phase9a2-integration-audit.md`

## 1. EnterBlock/ExitBlock symmetry on control-flow paths

Current implementation:
- VM `Op::EnterBlock` (`vm.rs` ~1065) creates a new env whose `parent = f.env` and
  replaces `f.env`.
- VM `Op::ExitBlock` (`vm.rs` ~1072) restores `f.env = f.env.borrow().parent`.
- Compiler `Stmt::Block { scoped }` (`compiler.rs` ~477) wraps body with
  `EnterBlock`/`ExitBlock` only on the normal path, and increments
  `loop_ctx.blocks` so nested blocks are counted.

Symmetry status:
- `Stmt::Return` (`compiler.rs` ~912): emits `ExitBlock` `loop_ctx.blocks` times
  before `Return`. OK.
- `Stmt::Break(None)` / `Stmt::Continue(None)` (`compiler.rs` ~929-959): emit
  `ExitBlock` `loop_ctx.blocks` times before jump. OK for unlabeled.
- Labeled break/continue (`compile_labeled_jump`, `compiler.rs` ~357): does NOT
  emit `ExitBlock` for blocks crossed between the current position and the target
  loop. It only runs finally bodies. **Risk: block env leak / wrong scope on
  labeled jump** when the jump crosses one or more scoped blocks. The
  `loop_ctx.blocks` counter is not adjusted for labeled jumps.
- `Stmt::Throw` (`compiler.rs` ~794): emits no `ExitBlock` before `Throw`.
  **Risk: if a throw propagates out of a scoped block without unwinding block
  envs, the frame env stays as the block env.** Because exceptions propagate up
  the call stack and the frame is popped on unwind, this is mostly harmless for
  a single function, but it breaks generator save/restore (§2) and any
  `try`/`catch` that resumes in the same frame.
- `Stmt::Try` (`compiler.rs` ~798): body and handler are compiled inline without
  block accounting. `loop_ctx.blocks` is unchanged, so `ExitBlock` counts inside
  `try`/`catch`/`finally` reflect only lexically enclosing blocks. However,
  `finally` may execute on an abrupt path after the block env has already been
  exited by `break`/`return`/`throw`, causing a double `ExitBlock` or restoring
  the wrong parent. **Risk: ordering of block exit vs. finally is undefined.**
- `if`/`for`/`while` branches: `Stmt::Block` handling covers explicit `{ }`.
  Implicit single-statement bodies are not scoped, matching JS. OK.
- Generator `Yield` inside a block (§2) saves the frame with the current
  `f.env` (block env) and `parents`. The block env survives suspension because
  `Rc` keeps it alive. On resume, `ExitBlock` may run later and restore the
  parent. OK as long as the saved frame is not mutated.

Recommendation:
- Add `ExitBlock` emission to `Stmt::Throw` (loop_ctx.blocks times), mirroring
  Return.
- Make labeled jumps emit `ExitBlock` for the number of blocks between source and
  target (track block depth per loop in `LoopCtx`, e.g. `block_depth_at_loop`).
- Define and document block-exit ordering relative to `finally`: block envs
  should be exited after `finally` completes on abrupt paths, so `finally` can
  observe block-scoped bindings. Currently `break`/`continue` exit blocks before
  finally bodies are emitted? Order in code: finally bodies emitted first, then
  ExitBlock. OK for break/continue. Keep consistent for throw/return.

## 2. Generator yield/resume Environment preservation

Current implementation:
- `Yield` saves `self.frames[fi].clone()` into `GeneratorState.frame`, including
  `env` and `parents` (`vm.rs` generator code). `Frame` derives `Clone`, and
  `Env = Rc<RefCell<Environment>>`, so the env is shared, not copied.
- `stack_seg` is split and saved in `st.stack_seg`; restored on resume.
- GC marks `st.frame.env` bindings and `fr.parents` bindings, but only the
  immediate env of each (`gc.rs` marks via `env.borrow().bindings`, not parent
  chain) — see §4.

Status:
- The saved frame preserves the innermost env and the `parents` list. Because
  block scope now uses `f.env` parent chains (EnterBlock), a yield inside a
  block saves the block env; its parent chain keeps the enclosing env alive. OK.
- Risk: if block scope is later migrated to an explicit `env_stack: Vec<Env>` on
  `Frame` (recommended in binding API §10), that field must be added to
  `Frame`'s `Clone` and saved/restored by the generator. Currently no such
  field exists, so no action needed now, but any future addition must update
  `GeneratorState::frame` handling.
- Risk: `EnterThisEnv` inside a generator across a yield. `ExitThisEnv` pops
  `f.parents`. If a yield occurs between EnterThisEnv and ExitThisEnv, the
  saved frame keeps the pushed old env in `parents`, and resume restores it.
  OK, provided `ExitThisEnv` actually runs on the normal path; on throw it
  does not (§1/§5).

Recommendation:
- Ensure GC walks the full parent chain of `st.frame.env` (§4).
- Add a regression test: generator yielding inside a scoped block must observe
  the correct block binding on resume and after the block exits.

## 3. Closure capture of block-scoped bindings

Current implementation:
- `Op::MakeFunction` (`vm.rs` ~2204) captures
  `parents = f.parents.clone(); parents.push(f.env)` into `FuncData.env`.
- On call, the new frame's `parents = data.env.clone()` and `env` is a fresh
  env (arrow: `new_env()` with no parent; non-arrow: params env with no parent
  link). Resolution walks `f.env` then `f.parents`, and each env's `parent`
  chain (`resolve_binding`, `vm.rs` ~5067).

Status:
- Because MakeFunction pushes the current `f.env` (which may be a block env
  created by EnterBlock), closures defined inside a block capture the block env.
  Block-scoped bindings are visible to the closure. OK.
- Outer bindings are reachable via the captured env's `parent` chain AND via the
  `parents` list. There is redundancy: `f.env.parent` already links to the
  enclosing env, but `parents` also contains it. This double representation is
  a latent source of divergence (§4, §6).
- Arrow functions capture lexical `this`/`new.target`/`home_object` by value at
  MakeFunction time, plus `f.env`. Since EnterThisEnv makes `this` a binding in
  the fresh env, arrows created inside a static block capture that env. OK
  (§5).
- Risk: closures created inside a block keep the block env alive (Rc), so
  block-scoped bindings are retained for the closure's lifetime. This matches
  JS semantics but increases retention (§4).

Recommendation:
- Document that `FuncData.env` capture includes the innermost env; no change
  needed for 9A-2.3. For 9B (single `captured_env: Option<EnvRef>`), replace
  `parents: Vec<Env>` with `captured_env` and make the new frame's env parent
  link point to it, removing the redundant list.

## 4. GC reachability of Environment chain + Binding values

Current implementation:
- `VM::gc` (`vm.rs` ~5779) collects roots from:
  - `self.stack`
  - for each frame: `f.env` bindings + `f.parents` env bindings (immediate only)
  - for each suspended generator: `st.frame.env` + `st.frame.parents` bindings
    (immediate only), plus `stack_seg`, `args`, `sent`, pending values
  - `self.globals` bindings (immediate only)
  - private elements, fn_protos, completion, etc.
- `Heap::mark_value` (`gc.rs` ~481) marks `Cell::Func` by iterating
  `f.env` (the `Vec<Env>`), reading each env's bindings. It does NOT walk
  `env.borrow().parent`.
- `resolve_binding` / `initialize_binding` / `set_mutable_binding` walk
  `parent` chains at runtime, so bindings can live in ancestor envs that GC
  never visits unless they are also in some frame's `parents` list.

Findings:
- **Block env parent chain is not walked by GC.** EnterBlock creates
  `new_env { parent: Some(cur) }` and sets `f.env = new_env`. GC marks
  `new_env`'s bindings but not `cur`'s bindings via the parent link. `cur` may
  still be reachable through `f.parents` if it was captured earlier, but after
  nested blocks the intermediate envs are reachable only via parent links.
  **Risk: premature collection of values held in enclosing (non-captured)
  environments while a block env is current.**
- **Generator suspended inside a block:** `st.frame.env` is the block env; GC
  marks its bindings but not parent-chain bindings. Same risk.
- **Closure capture:** `Heap::mark_value` on `Cell::Func` iterates `f.env`
  (Vec) and reads bindings, but does not walk each env's `parent`. If a closure
  captures only the innermost block env, values in ancestor envs reachable only
  via parent chain may be missed. **Risk: premature collection for closures.**
- **`Rc` retention:** environments are `Rc<RefCell<...>>`, not GC heap objects.
  GC never frees an environment; reclamation happens only when all `Rc`s drop.
  This avoids dangling pointers but means closure-captured (and block-created)
  environments survive until the closure is collected, and cycles (§6) may
  prevent reclamation entirely.

Recommendation:
- Introduce a recursive `mark_env(heap, env: EnvRef)` helper that marks all
  `BindingState::Initialized(v)` in `env` and recurses into
  `env.borrow().parent`. Use it in `VM::gc` for every frame env, every
  generator frame env, and `globals`; and in `Heap::mark_value` for `Cell::Func`
  (walk each captured env's parent chain).
- Add `parent`-chain coverage to the GC tests.

## 5. Static block lexical `this` (7E)

Current implementation:
- Compiler `StaticElement::Block` (`compiler.rs` ~2414) emits:
  `LoadVar(class); EnterThisEnv; LoadVar(class); PushHome; <body>; PopHome; ExitThisEnv`.
- `Op::EnterThisEnv` (`vm.rs` ~1632) pops `ctor`, creates a fresh env with a
  `this` binding initialized to `ctor`, and pushes the old env to `f.parents`.
- `Op::ExitThisEnv` (`vm.rs` ~1644) pops `f.parents` to restore `f.env`.

Status:
- Inside `<body>`, `this` resolves to the class via the fresh env binding. OK.
- Arrow functions created inside the static block capture `f.env` (fresh env)
  via MakeFunction, so lexical `this` = class. OK.
- `super` resolution uses `home_object` set by `PushHome`; unaffected by env
  migration. OK.
- **Exception safety:** `ExitThisEnv` is emitted only on the normal path. If
  `<body>` throws, breaks, or returns (static blocks may contain try/catch and
  nested control flow), `ExitThisEnv` is skipped. Because the exception
  propagates out of class evaluation and the frame is popped, a single throw is
  not observable. But:
  - A `try`/`catch` inside the static block that catches the exception and
    continues executes with `f.env` still = fresh env and `f.parents` still
    containing the old env. Subsequent code observes the wrong `this`/scope.
  - Break/continue inside a loop in the static block do not run `ExitThisEnv`
    (not emitted for break/continue inside static block; `loop_ctx.blocks` does
    not account for EnterThisEnv). **Risk: env leak inside loops in static
    blocks.**
- **Nested static blocks / EnterThisEnv:** each EnterThisEnv pushes to
  `f.parents`; ExitThisEnv pops. If an inner one is skipped, the outer
  restoration pops the wrong env. **Risk: mismatched push/pop.**

Recommendation:
- Treat `EnterThisEnv`/`ExitThisEnv` like a scoped block for control flow: emit
  `ExitThisEnv` on `return`/`break`/`continue`/`throw` paths inside the static
  block, or refactor to use the same block-exit machinery as `EnterBlock`.
- At minimum, wrap the static block body in a synthetic scoped block so
  `loop_ctx.blocks` accounting and ExitBlock emission cover it; pair with
  ExitThisEnv.

## 6. `Rc<RefCell<Environment>>` reference cycles and GC

Current implementation:
- `EnvRef = Rc<RefCell<Environment>>` (`vm.rs` ~12).
- `Environment.parent: Option<EnvRef>`.
- `FuncData.env: Vec<Env>` (Rc clones).
- GC does not free environments; only Rc refcount does.

Findings:
- **Potential cycle:** closure (`Rc<FuncData>` on heap) captures `env: Vec<Env>`
  (Rc to environments); an environment binding can hold a `Value::Func`
  (closure) in `BindingState::Initialized`. Thus
  `env -> closure (Value) -> FuncData.env -> env` forms an Rc cycle.
  Because neither side is GC-collected as an Rc, the cycle keeps both alive
  even after GC sweeps the heap cell. **Risk: memory leak for closures that
  capture and store themselves (recursive functions, memoized closures, event
  handlers).**
- **Block envs amplify this:** each scoped block creates a new Rc env; closures
  defined inside capture it. Combined with §4's missing parent-chain traversal,
  some cycles may be partially reachable and retained.
- **Mitigation already in place:** GC sweeps heap cells (including `Cell::Func`),
  dropping the `Rc<FuncData>` when unreachable. Dropping `FuncData` drops its
  `env: Vec<Env>`, decrementing env refcounts. For acyclic cases this reclaims
  environments. Only true cycles leak.
- **Weak back-references** were suggested in `phase9a2-integration-audit.md` §3.
  Not yet implemented.

Recommendation:
- For 9A-2.4/9B: document the cycle risk; do not change code now.
- Consider converting `FuncData.env` to `Vec<Weak<RefCell<Environment>>>` or
  storing captured environments behind a GC-visible indirection, so GC can break
  cycles. Alternatively, make environments GC-managed (allocate in Heap) — large
  change, defer.
- Add a leak-oriented test (create a closure that stores itself in an outer
  binding, drop the binding, run GC, check heap live_count).

## Summary of action items (no code changed)

1. GC: add recursive `mark_env` covering parent chains (frames, generators,
   closures, globals). [High]
2. Compiler: emit `ExitBlock` on `Throw`; handle labeled jumps across blocks. [High]
3. Compiler/static: ensure `ExitThisEnv` runs on all abrupt paths inside static
   blocks. [Medium]
4. Closure/env model: plan `Weak` back-refs or GC-managed envs for 9B. [Medium]
5. Generator: verify env preservation tests; update Clone if env_stack added. [Low]
6. Add regression tests for the above. [High]
