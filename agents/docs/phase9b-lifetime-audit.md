# Phase 9B Lifetime & GC Audit (Agent C, docs only)

Scope: audit Environment lifetime and GC reachability for Phase 9B (lexical block scope / closures / generators).
No edits to `vm.rs` / `compiler.rs` / `gc.rs`. Docs only.

References:
- `dev/bang-runtime/crates/bang-engine/src/vm.rs` (`Environment`, `Frame`, `VM::gc`, `EnterBlock`/`ExitBlock`, `MakeFunction`, generator code)
- `dev/bang-runtime/crates/bang-engine/src/gc.rs` (`Heap::mark_value`, `Heap::sweep`, `FuncData`)
- `agents/docs/phase9a2-5-audit.md` (prior audit; parent-chain marking gap)

## 1. When Environment becomes unreachable

`Env = Rc<RefCell<Environment>>`. An `Environment` is dropped by Rust when its strong refcount reaches zero.

- **Frame exit.** When a frame is popped from `self.frames`, `Frame.env` (an `Rc`) is released. The function-scope env created at call time (`new_env()` at vm.rs ~3052/3113/3219) is kept alive only if a closure captured it (via `FuncData.env`) or if a child env's `parent` still points at it. Block envs created inside the frame likewise become unreferenced unless captured.
- **Block exit.** `Op::ExitBlock` (vm.rs ~1072) sets `fr.env = parent`, releasing the block env `Rc`. The block env is *not* freed if any closure defined inside the block captured it: `MakeFunction` pushes the current `f.env` (vm.rs ~2212-2213), so a closure created in the block keeps that block env alive. This is required for lexical closures and is intentional.
- **Generator complete.** A suspended generator keeps `GeneratorState.frame: Option<Frame>` (vm.rs ~545), whose `env`/`parents` keep environments alive. On completion the frame may be cleared, but `self.generators: HashMap<u32, GeneratorState>` is never observed to remove entries (no `generators.remove` in vm.rs). Thus completed generators retain their envs/stacks until the VM is dropped. See section 5.
- **Closure unreachable.** `Heap::sweep` removes an unmarked `Cell::Func`, dropping the `Rc<FuncData>`. `FuncData.env: Vec<Env>` is then released, which in turn releases captured environments (unless other closures/parents keep them). This is the GC-driven path by which closure-captured scope is freed.

Note: because environments are `Rc`-managed (Rust-level), their lifetime is governed by Rust refcounts, not directly by GC. GC only removes heap cells; it cannot free an `Rc<RefCell<Environment>>` that is still referenced by a closure or a child env's `parent`.

## 2. Rc<RefCell<Environment>> ownership and reference cycles

Ownership graph (strong references):

- `Frame.env: Env` and `Frame.parents: Vec<Env>` (Rc clones).
- `Environment.parent: Option<EnvRef>` (Rc clone; child keeps parent alive).
- `FuncData.env: Vec<Env>` (Rc clones; closure keeps captured scope alive).
- `Environment.bindings: HashMap<String, Binding>` where `BindingState::Initialized(Value)` may hold `Value::Func(idx)`, which indirectly references `Rc<FuncData>` through the heap cell `cells[idx]`.

Reference cycle (the one called out in the task):

```
Environment E  --binding f-->  Value::Func(C)  --heap-->  Rc<FuncData>(C)  --env-->  E (Rc)
```

I.e. `Closure -> Env -> Binding -> Closure`, realized as `Env (Rc) -> binding Value::Func -> heap cell -> FuncData (Rc) -> Vec<Env> -> Env`.

- Rust's `Rc` has no cycle collector. However, the cycle is broken by GC *when the closure becomes unreachable from GC roots*: `Heap::sweep` drops the `Cell::Func`, releasing `Rc<FuncData>`, which releases the captured `Env` `Rc`s. Thus an unreachable recursive/self-referential closure's scope is freed.
- If the cycle is reachable from a root (frame, global, or a live generator), it persists legitimately.
- Risk remains if an `Env` is kept alive by a *non-GC* strong reference (e.g. a child env's `parent`, or a stale entry in `self.generators`) while its heap cell is swept; then `BindingState::Initialized(Value::Func/Obj/...)` holds a stale heap index. See section 5.

## 3. GC mark/sweep reachability

What `VM::gc` (vm.rs ~5778) marks:

- `self.stack` values.
- For each frame: `f.env` bindings and `f.parents` env bindings (only `BindingState::Initialized(v)`). **It does not follow `env.borrow().parent`.**
- For each generator in `self.generators`: `st.frame.env` + `st.frame.parents` bindings (same limitation), plus `st.stack_seg`, `st.args`, `st.sent`, `st.pending_return`, `st.pending_marker`.
- `self.globals` bindings.
- Private fields/methods, fn protos, builtin protos, completion stack, frame scratch.

What `Heap::mark_value` does for `Cell::Func` (gc.rs ~518):

- Iterates `f.env` (the captured `Vec<Env>`) and extracts `Initialized(v)` from each env's bindings, marking those values. **It does not follow `env.borrow().parent`** for captured envs. It does not mark the envs themselves (they are `Rc`, not heap cells).

Reachability of the specific items asked about:

- **Frame.env**: marked as the head of a single env; its `bindings` are read. Its `parent` chain is *not* traversed (gap, inherited from phase 9A-2.5).
- **Environment.parent**: never followed by either `VM::gc` or `Heap::mark_value`. Values reachable only through an ancestor env's binding are not marked. This is the core execution-time vs GC-time mismatch: `resolve_binding`/`initialize_binding`/`set_mutable_binding` walk `parent`, GC does not.
- **BindingState::Initialized(Value)**: these `Value`s are the actual GC roots extracted from envs. `Uninitialized` bindings carry no value and are correctly ignored.
- **closure-captured env**: a live closure's `FuncData.env` is walked one level per captured env, reading its direct bindings. Ancestor envs reachable via `parent` from a captured env are *not* walked.
- **generator-held frame**: `st.frame` env + parents are walked like a normal frame (same parent-chain gap). Additionally, `stack_seg`, `args`, `sent`, and pending values are marked. If `st.frame == None`, only those value vectors are marked; envs captured by closures created inside the generator may still be kept alive by those closures.

## 4. Distinction: Rust Rc ownership vs GC reachability

- **Rc ownership (Rust-level):** determines whether an `Environment`/`FuncData` is *allocated/freed*. Strong refs: frames, `parents`, `FuncData.env`, `Environment.parent`. Dropping all strong refs frees the `Rc`. GC sweep does not directly free `Rc`s; it frees heap cells, which may *release* `Rc`s held inside them.
- **GC reachability (heap-level):** determines whether a `Value::Obj/Arr/Func/Str` cell is *marked/swept*. Roots are extracted from Rust-owned structures (frames, env bindings, globals, generators, stack). An env binding value that is not extracted/marked causes the heap cell to be swept even though the Rust `Rc<Environment>` may still exist.
- **Mismatch consequence:** an `Environment` can outlive the heap cells referenced by its `BindingState::Initialized(Value)` indices. After sweep, `Value::Obj(i)` / `Value::Func(i)` may point at a reused or `None` slot -> dangling/use-after-free risk. Conversely, a heap cell can be kept alive by GC roots even after all Rust `Rc` env references are gone, but that is benign (GC may free it next cycle).
- **Cycle handling differs:** Rc cycles (closure<->env) are invisible to Rust and rely on GC removing the heap cell to break them. If GC's root set misses a legitimate path, it may break a cycle prematurely (dangling) or, if an env is over-retained by a strong Rust ref, it may fail to free (leak).

## 5. Potential memory leaks or dangling references

1. **Dangling due to unmarked parent chain (high priority, inherited).** While executing inside a block, an enclosing (non-captured) env's bindings are invisible to GC unless that env is also in `f.parents`. Values stored there can be swept; indices become stale. Also applies to generator frames and closure-captured envs' ancestors.
2. **Dangling due to closure-captured env ancestors.** `Heap::mark_value` for `Cell::Func` walks captured envs' direct bindings but not their `parent` chain, so outer scope values captured transitively via `parent` can be swept while the closure remains live.
3. **Leak: completed/suspended generators retained forever.** `self.generators` is never cleared of completed entries (no `remove` observed). `VM::gc` marks their `stack_seg`/`args`/`sent`/pending values and (if `frame` present) env bindings indefinitely, keeping those heap cells alive even after the generator object is unreachable.
4. **Leak: Rc cycles if GC root set is too conservative in the other direction.** Not currently observed as a leak because GC sweeps unreachable cells; but if a generator entry or frame retains a closure that captures a large scope, the whole scope stays alive.
5. **Potential dangling on block env capture semantics.** A closure defined in a block captures the block env (kept alive by the closure). If GC later sweeps values in that env's *parent* chain (due to gap #1), the closure can observe stale indices when resolving outer bindings.
6. **Reentrancy/borrow safety.** `Env = Rc<RefCell<Environment>>`; GC reads `env.borrow()` while other code may hold `borrow_mut()`. Not a lifetime leak, but a panic risk if GC runs during mutation. (Out of scope for this audit; noted for completeness.)

## 6. Recommendations (report only; do not implement)

- **Parent-chain marking (highest priority):** introduce `mark_env(heap, env: EnvRef)` that marks all `BindingState::Initialized(v)` in `env` and recurses into `env.borrow().parent`. Use it in `VM::gc` for every frame env, generator frame env, and `globals`; and in `Heap::mark_value` for `Cell::Func` (walk each captured env's parent chain). This closes the execution-time vs GC-time reachability gap without changing scoping semantics. (Same recommendation as phase 9A-2.5 section 2.)
- **Do not replace Rc with Weak for `Environment.parent` or captured envs.** A child/closure must keep its enclosing scope alive; weakening would create dangling scopes. `Rc` is correct here.
- **Generator cleanup:** add removal of generator states whose heap object is unreachable (or at least on completion), e.g. during `VM::gc` after sweep, remove entries in `self.generators` whose corresponding `Value::Obj` generator cell was swept. This prevents long-lived retention of frames/stacks/envs. Alternatively, remove on terminal completion if semantics allow. Report only.
- **Consider making generator state removal observable/testable** with a regression test that creates many generators and checks heap live count.
- **Keep GC and Rc roles separate:** do not attempt to GC-manage `Environment` itself; instead ensure every `Value` reachable via Rust-owned envs is marked, including parent chains. This preserves the current architecture.
- **Add regression tests:** (a) value stored in an enclosing env survives GC while execution is inside a nested block; (b) closure accessing outer binding after inner block exits; (c) generator with closure over outer scope survives GC across `yield`. These can be added in `dev/bang-runtime/tests/local/` without touching vm/gc/compiler.

No code changes were made by this audit.
