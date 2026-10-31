# Phase 9A-2.5 Audit (Agent C, docs only)

Scope: audit GC / Environment reachability for Phase 9A-2.5 (lexical block scope).
No edits to `vm.rs` / `compiler.rs` / `gc.rs`. Docs only.

References:
- `dev/bang-runtime/crates/bang-engine/src/vm.rs` (`Environment`, `Frame`, `VM::gc`, generator code, `MakeFunction`)
- `dev/bang-runtime/crates/bang-engine/src/gc.rs` (`Heap::mark_value`, `Heap::sweep`, `FuncData`)
- `agents/docs/phase9a2-4-audit.md` (prior audit, sections 4 and 6)

## 1. Frame.env -> Environment chain marking

Current implementation:
- `Frame.env: Env` (vm.rs ~497-520) holds the innermost environment for the frame.
- `VM::gc` (vm.rs ~5778) collects roots from `self.frames` by iterating
  `f.env` plus `f.parents` (vm.rs ~5780-5784). For each such env it copies the
  `Initialized(Value)` bindings into `roots`, then calls `heap.mark_value`.
- `Op::EnterBlock` (vm.rs ~1065) creates `new_env { parent: Some(cur) }` and
  replaces `f.env`. `Op::ExitBlock` (vm.rs ~1072) restores `f.env = parent`.
- The frame's `env` is therefore always the innermost active env, which may be
  a block env created by `EnterBlock`.

Findings:
- `VM::gc` marks the bindings of the innermost env (`f.env`) and of every env
  in `f.parents`, but it does NOT walk `env.borrow().parent`. Thus, while a
  block env is current, its enclosing envs are reachable only if they also
  appear in `f.parents`.
- After `EnterBlock`, the previous env (`cur`) becomes `new_env.parent` but is
  generally NOT pushed onto `f.parents` (only `EnterThisEnv` pushes). Unless
  `cur` was already in `f.parents` (e.g. captured at function entry), its
  bindings are invisible to GC for the duration of the block.
- **Risk: premature collection of values stored in an enclosing (non-captured)
  environment while execution is inside a scoped block.** A block-scoped closure
  or a value held in an outer `let` can be swept even though the running code
  can still reach it via `resolve_binding`'s parent-chain walk.
- Note: `resolve_binding` / `initialize_binding` / `set_mutable_binding` walk
  `parent` at runtime, so reachability at execution time and reachability at GC
  time disagree.

Recommendation:
- Add recursive marking of the parent chain for every env considered a root
  (see section 2). Treat `f.env` as the head of a chain, not a single node.

## 2. Environment.parent chain

Current implementation:
- `Environment.parent: Option<EnvRef>` (vm.rs ~16-20). `EnvRef = Rc<RefCell<Environment>>`.
- `EnterBlock` sets `parent: Some(cur)` (vm.rs ~1067). `ExitBlock` restores
  via `fr.env.borrow().parent` (vm.rs ~1073).
- `Heap::mark_value` for `Cell::Func` (gc.rs ~481+) iterates `f.env` (the
  `Vec<Env>` captured by the closure) and reads each env's bindings, but does
  NOT recurse into `env.borrow().parent`.
- `VM::gc` likewise does not recurse into `parent` for frame envs, generator
  frame envs, or `globals`.

Findings:
- The `parent` link is the only connection between a block env and its enclosing
  env. Because neither `VM::gc` nor `Heap::mark_value` follows it, any value
  reachable only through an ancestor env's binding is not marked.
- This is the core defect behind section 1: execution-time resolution uses the
  parent chain, GC does not.
- Closures capture `f.parents` (a `Vec<Env>`), which is a flat list, and rely
  on each captured env's own `parent` chain for outer bindings. If GC does not
  follow those parent links, captured closures can lose outer bindings.
- `globals` has `parent: None` (typically), so no chain there; but function
  params envs and block envs form chains that GC must follow.

Recommendation:
- Introduce a helper `mark_env(heap, env: EnvRef)` that marks all
  `BindingState::Initialized(v)` in `env` and recurses into `env.borrow().parent`.
- Use it in `VM::gc` for every frame env, every generator frame env, and
  `globals`; and in `Heap::mark_value` for `Cell::Func` (walk each captured
  env's parent chain).
- This is the highest-priority fix; it closes the execution/GC reachability
  gap without changing scoping semantics.

## 3. BindingState::Initialized(Value) marking

Current implementation:
- `BindingState::Initialized(Value)` (vm.rs ~33-37) wraps a `Value`.
- Both `VM::gc` (vm.rs ~5784, ~5789, ~5791, ~5801) and `Heap::mark_value`
  for `Cell::Func` (gc.rs) filter bindings with
  `BindingState::Initialized(v) => Some(v.clone())` and mark those values.
- `Uninitialized` bindings carry no value and are correctly skipped.

Findings:
- Marking of initialized bindings is correct and consistent at the value level:
  every `Initialized(Value)` that is reached is passed to `mark_value`.
- The gap is not in the binding-state handling but in *which environments* are
  visited (sections 1-2). An `Initialized` binding in an unvisited ancestor
  env is never marked.
- TDZ / block scope (Phase 9A-2.4) introduced more environments (block envs)
  and more `Uninitialized` -> `Initialized` transitions, increasing the number
  of envs whose parent chains must be walked. The existing binding-state
  logic does not account for the new env count.
- No dangling-read risk from `Uninitialized`: GC skips it, matching JS
  semantics where an uninitialized binding holds no value.

Recommendation:
- Keep binding-state handling as is; fix environment traversal (section 2).
- Add tests that a value held in an ancestor env survives GC while a block env
  is current.

## 4. Closure-captured Environment

Current implementation:
- `Op::MakeFunction` (vm.rs ~2204) builds
  `parents = f.parents.clone(); parents.push(f.env)` and stores it in
  `FuncData.env: Vec<Env>` (gc.rs ~FuncData).
- On call, the new frame's `parents = data.env.clone()` and `env` is a fresh
  env (arrow: `new_env()` with no parent; non-arrow: params env with no parent
  link). Resolution walks `f.env` then `f.parents`, and each env's `parent`
  chain (`resolve_binding`).
- `Heap::mark_value` for `Cell::Func` (gc.rs) flattens all captured envs'
  initialized bindings into `roots` and marks them. It does not follow parent
  chains of captured envs.

Findings:
- Closures capture the innermost env at definition time, which may be a block
  env created by `EnterBlock`. Block-scoped bindings are therefore visible to
  the closure. Correct for JS.
- Because captured envs are `Rc<RefCell<...>>`, a closure keeps its captured
  block env (and, via `parent`, potentially ancestors) alive for the closure's
  lifetime. This matches JS retention but increases retention relative to the
  pre-block-scope model.
- GC marks captured env bindings but not their parent chains. A closure that
  references an outer (ancestor) binding via the parent chain can have that
  binding collected prematurely, mirroring sections 1-2.
- There is redundancy: `f.env.parent` already links to the enclosing env, but
  `parents` also contains it. The double representation can diverge; GC only
  sees the `parents` list plus (after the fix) parent chains.

Recommendation:
- Apply `mark_env` (section 2) to each env in `FuncData.env` inside
  `Heap::mark_value`, so captured closures mark their full environment chain.
- For 9B, consider replacing `parents: Vec<Env>` with a single
  `captured_env: Option<EnvRef>` and making the new frame's env parent link
  point to it, removing the redundant list.

## 5. Generator-held Frame/Environment

Current implementation:
- `GeneratorState.frame: Option<Frame>` (vm.rs ~545) stores a cloned frame on
  yield, including `env` and `parents`. `Frame` derives `Clone`; `Env` is
  `Rc`, so the env is shared, not copied.
- `stack_seg`, `args`, `sent`, `pending_return`, `pending_marker` are also
  saved/restored.
- `VM::gc` marks `st.frame.env` and `st.frame.parents` bindings (vm.rs
  ~5787-5792), plus `stack_seg`, `args`, `sent`, and pending values.
- A yield inside a block saves the block env as `st.frame.env`; its parent
  chain keeps enclosing envs alive via Rc.

Findings:
- Saved frame preserves innermost env and parents list. Because block scope uses
  `f.env` parent chains (`EnterBlock`), a yield inside a block saves the block
  env; its parent chain keeps the enclosing env alive at the Rc level. OK for
  retention.
- GC marks the saved frame's env bindings but not their parent chains, same
  defect as sections 1-2. A generator suspended in a block can lose ancestor
  bindings after GC.
- `EnterThisEnv` across a yield: the saved frame keeps the pushed old env in
  `parents`; resume restores it. OK on the normal path. On throw, `ExitThisEnv`
  is not emitted (see phase9a2-4-audit section 5), so a generator that throws
  out of a static block may resume with a mismatched env/parents.
- If an explicit `env_stack: Vec<Env>` is later added to `Frame` (binding API
  section 10), it must be added to `Frame`'s `Clone` and saved/restored by the
  generator. Currently no such field exists.

Recommendation:
- Apply `mark_env` to `st.frame.env` and each env in `st.frame.parents` in
  `VM::gc`.
- Add a regression test: generator yielding inside a scoped block must observe
  the correct block binding on resume and after the block exits.

## 6. Rc<RefCell> vs GC mark/sweep distinction

Current implementation:
- `EnvRef = Rc<RefCell<Environment>>` (vm.rs ~12). Environments are Rust
  reference-counted objects, NOT GC heap cells.
- GC manages only `Cell` (Str/Obj/Arr/Func) in `Heap.cells`; `sweep` frees
  unmarked cells. Environments are never allocated in the heap and never swept
  by GC.
- Reclamation of environments happens only when all `Rc` clones drop.
- `Heap::mark_value` for `Cell::Func` (gc.rs) reads captured env bindings to
  mark reachable heap values, but does not own or free the envs.

Findings:
- There are two distinct lifetimes:
  - Heap values (Str/Obj/Arr/Func): GC-managed, freed by `sweep` when
    unmarked.
  - Environments: Rc-managed, freed when refcount reaches zero.
- GC can drop a `Cell::Func` (unmarked closure), which drops its `Rc<FuncData>`,
  which drops `FuncData.env: Vec<Env>`, decrementing env refcounts. For
  acyclic cases this reclaims environments. This is the intended bridge.
- The distinction means GC reachability and Rc retention can disagree: an
  environment may be Rc-alive (because a not-yet-collected closure or a frame
  holds it) while none of its bindings' values are GC-marked through it, or vice
  versa. The missing parent-chain traversal (section 2) widens this gap.
- `Rc` cycles are possible (section 7) and are not broken by GC, because GC
  only drops heap cells, not Rc cycles involving non-heap data.

Recommendation:
- Document the dual lifetime model. Do not change it in 9A-2.5.
- Ensure every path that drops a heap cell's env references is acyclic, or add
  cycle-breaking (Weak) in 9B.

## 7. Potential memory leaks or dangling refs

Current implementation / findings:

A. Rc cycles (leak):
- Closure (`Rc<FuncData>` on heap) captures `env: Vec<Env>` (Rc to envs); an
  environment binding can hold a `Value::Func` (closure) in
  `BindingState::Initialized`. Thus `env -> closure (Value) -> FuncData.env ->
  env` forms an Rc cycle. Neither side is freed by GC sweep of the heap cell
  alone, because the env is Rc-managed and the cycle keeps both alive.
- Block envs amplify this: each scoped block creates a new Rc env; closures
  defined inside capture it. Combined with the missing parent-chain traversal,
  some cycles may be partially reachable and retained indefinitely.
- Recursive functions, memoized closures, and event handlers that store
  themselves are the typical triggers.

B. Premature collection (dangling refs at execution time):
- Because GC does not walk `Environment.parent` (section 2) or captured env
  parent chains (section 4), values reachable only via an ancestor env can be
  swept while still referenced by running code. Subsequent access yields a
  stale heap index / `None` from `get_*`, i.e. a dangling ref.
- Block scope increases the number of such ancestor-only paths.

C. Exception / control-flow leaks:
- `ExitBlock` is not emitted on `Throw` (phase9a2-4-audit section 1), and
  `ExitThisEnv` is not emitted on abrupt paths inside static blocks
  (phase9a2-4-audit section 5). A throw/break/return inside a block can leave
  `f.env` pointing at a block env whose parent chain still keeps ancestor envs
  alive via Rc, or, conversely, leave a frame's env stale after a caught
  exception. These are retention leaks rather than dangling pointers, but they
  distort GC roots.
- Labeled jumps crossing blocks do not emit `ExitBlock` (phase9a2-4-audit
  section 1), leaking block envs.

D. Generator leaks:
- A suspended generator holds its frame (and thus its block env and ancestors)
  via Rc until the generator is collected or completed. If the generator object
  is retained by a closure cycle (A), the whole env chain leaks.

Mitigations already in place:
- GC sweeps heap cells including `Cell::Func`, dropping `Rc<FuncData>` when
  unreachable; for acyclic cases this reclaims environments.
- `private_elements` / `func_private_fields` cleanup after sweep (vm.rs
  ~5836-5857) removes stale entries for dead objects/functions.

Recommendations:
- For 9A-2.5: document the risks; do not change code now.
- High priority: fix parent-chain traversal (section 2) to remove the
  premature-collection / dangling-ref class.
- Medium priority: handle abrupt-path `ExitBlock` / `ExitThisEnv` emission
  (phase9a2-4-audit) to remove retention distortion.
- Medium priority: plan `Weak` back-references or GC-managed environments for
  9B to break Rc cycles; or make environments heap-allocated.
- Add leak-oriented tests: (a) closure storing itself in an outer binding,
  drop the binding, run GC, check `heap_live()`; (b) block-scoped value
  surviving GC while a block env is current; (c) generator suspended in a
  block not losing ancestor bindings.

## Summary of action items (no code changed)

1. GC: add recursive `mark_env` covering parent chains (frames, generators,
   closures, globals). [High]
2. GC: mark captured env parent chains in `Heap::mark_value` for `Cell::Func`.
   [High]
3. Compiler: emit `ExitBlock` on `Throw`; handle labeled jumps across blocks.
   [High]
4. Compiler/static: ensure `ExitThisEnv` runs on all abrupt paths inside static
   blocks. [Medium]
5. Closure/env model: plan `Weak` back-refs or GC-managed envs for 9B. [Medium]
6. Generator: verify env preservation tests; update Clone if env_stack added.
   [Low]
7. Add regression / leak tests for the above. [High]
