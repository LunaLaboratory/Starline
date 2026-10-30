# Phase 9A-2.2.2 Compiler Integration Audit

Agent: Agent C (integration audit, docs only).  
Scope: audit compiler/VM/GC integration points that must change for `InitializeBinding`,
`EnterBlock`/`ExitBlock`, closure capture, generator resume, and `EnterThisEnv`/`ExitThisEnv`.
No edits to `vm.rs`/`compiler.rs`/`gc.rs`.

## 1. Compiler call sites needing `InitializeBinding`

### 1.1 `VarDecl` (let/const/var)

Current lowering (`compiler.rs`):

- `collect_lexical_decls` emits `DeclareLexical { name, is_const }` for every top-level
  `Stmt::VarDecl { Let | Const }` and `Stmt::ClassDecl`. `DeclareLexical` maps to
  `CreateBinding` (Uninitialized) at block/function entry.
- `compile_stmt(VarDecl)` calls `compile_pattern_binding(...)`, which evaluates the
  initializer and stores the value via `StoreVar`/`SetMutableBinding`. Under the new
  model the binding is created Uninitialized by `DeclareLexical`/`CreateBinding`,
  so the declaration must additionally transition it to Initialized.

Required change:

- After evaluating the initializer, emit `InitializeBinding(name)` (pops value) for
  lexical `let`/`const`/`class` declarations, instead of (or in addition to)
  `SetMutableBinding`. For `var` declarations the existing `StoreVar` path may
  remain, but to unify on the binding chain it should become
  `SetMutableBinding` followed by `InitializeBinding` when the binding was created
  as Uninitialized.
- Destructuring patterns (`compile_pattern_binding` for array/object targets) need
  per-name `InitializeBinding` for each bound identifier, because one declaration
  can bind multiple names.

Call sites to touch:

- `collect_lexical_decls` (top-of-function entry) — keep `CreateBinding`, add
  documentation that `InitializeBinding` happens at declaration site.
- `compile_stmt` `Stmt::VarDecl` arm.
- `compile_pattern_binding` (all pattern kinds: Ident, Array, Object, Rest).
- `Stmt::ClassDecl` arm (class binding initialized after class value evaluated).

### 1.2 `ClassDecl`

- `DeclareLexical { name, is_const: true }` creates an Uninitialized `Class` binding.
- Class evaluation produces the constructor value; the declaration must call
  `InitializeBinding(name, value)` so TDZ clears before any use.
- Static blocks inside the class (see §6) execute with `this = class` and may
  reference the class binding; ordering must guarantee the binding is Initialized
  before static block execution.

### 1.3 For-loop `let`/`const`

- `Stmt::For { init: Some(VarDecl Let/Const) }` currently compiles init as a
  statement. Under block scope (9A-2.3) the loop variable should live in a
  per-iteration environment. At minimum for 9A-2.2:
  - `collect_lexical_decls` does not walk into `For` init today; lexical decls in
    `for (let ...)` are not hoisted to function top. This must be addressed so
    `CreateBinding` is emitted at the correct scope (loop body / per-iteration env).
  - Init evaluation must be followed by `InitializeBinding` for each bound name.
- `ForIn`/`ForOf` with `let`/`const` target (`compile_destructure`) likewise needs
  `InitializeBinding` per bound name on each iteration.

Risk: per-iteration environment creation is deferred to 9C (loop per-iteration scope).
For 9A-2.2/2.3, treat the loop variable as living in the enclosing block/function
environment and ensure `InitializeBinding` is emitted on every iteration so TDZ
does not stick after the first pass.

## 2. GC tracing requirements for Environment/Binding

Current GC (`vm.rs::gc`) already filters `BindingState::Initialized(v)` for
`f.env`, `f.parents`, generator frames, and `globals`. Requirements for full
Environment-chain coverage:

- Mark must walk the **entire `parent` chain** of every environment reachable
  from frames, not just `f.env` + `f.parents`. After `EnterBlock` (9A-2.3) and
  closure capture (9B), bindings can live in intermediate block environments
  that are only reachable via `parent` links. Failing to walk `parent` loses
  reachable values and causes premature collection.
- For each environment node visited, mark all `BindingState::Initialized(v)` in
  `bindings`, including bindings in block environments created by `EnterThisEnv`
  (fresh env with `this`).
- Generator resume: mark `st.frame` (if Some) plus its full `env` parent chain,
  and `st.stack_seg`, `st.args`, `st.sent`, pending values (already done).
- Closure capture: any function value reachable from the heap already triggers
  `mark_value` on `Cell::Func`, which marks `f.env` entries. But `f.env` is
  `Vec<Env>` (parents + innermost). After migration to a single `captured_env:
  Option<EnvRef>`, the mark path must walk that captured env's full parent chain.
  Additionally, closures not currently on the stack must be reachable via heap
  references (objects/functions), which `mark_value` already handles transitively.
- Globals: mark `self.globals` bindings (root environment, parent = None).
- `EnterThisEnv` fresh env: included automatically if it is `f.env` at mark time;
  but if a generator suspends while inside a `this`-env, the saved frame must
  preserve it (see §4).

Recommended GC helper: a recursive `mark_env(heap, env)` that visits an `EnvRef`,
marks its initialized bindings, and recurses into `env.borrow().parent`. Use it
everywhere environments are marked, to avoid divergence between frames/generators/
closures.

Retention note: environments are `Rc<RefCell<...>>`, not GC heap objects. GC never
frees an environment; reclamation happens only when all `Rc`s drop. This avoids
dangling pointers but means closure-captured environments survive until the
closure is collected.

## 3. Closure capture: EnvRef capture and lifetime

Current mechanism (`MakeFunction`):

- Captures `self.frames[fi].parents.clone()` plus pushes `self.frames[fi].env`,
  storing them as `FuncData.env: Vec<Env>`.
- On call, `parents: data.env.clone()` is assigned to the new frame; a fresh
  `env` is created for parameters (arrow: `bind_params_arrow` into a new env
  whose parent is `data.env[0]`? Actually `parents = data.env` and `env` is fresh
  with no parent link — resolution crosses via `parents`).

Lifetime requirements:

- The captured environment must stay alive for the lifetime of the closure. `Rc`
  guarantees this as long as the closure (heap Func) is alive.
- After migration to a single `captured_env: Option<EnvRef>` (9B), the function's
  frame env should be `new_env` with `parent = captured_env` (or global). This
  replaces the `parents: Vec<Env>` shim and makes parent traversal uniform with
  block scope.
- GC: `Cell::Func` mark path must walk `captured_env` and its parent chain.
  Because closures are heap objects, their captured environments are reached
  only through `mark_value` on the Func cell; ensure `mark_value` does this.
- Risk: `Rc<RefCell<Env>>` + GC heap can form retention cycles
  (closure -> env -> value -> closure). Environments are not GC-collected, so no
  dangling pointers, but memory may be retained. Consider `Weak` back-references
  if cycles become a problem (9B).

Arrow functions: capture lexical `this`/`arguments`/`new.target`/`home_object`.
With Environment chain, the arrow's frame must share the captured env so lexical
bindings (including `this` binding if stored as a binding) remain consistent.
EnterThisEnv creates a fresh env with `this` binding and pushes the old env to
`parents`; for arrows created inside, `MakeFunction` must capture the post-EnterThisEnv
env so lexical `this` is preserved (see §5-§6).

## 4. Generator: resume restores Environment

Current mechanism:

- On `Yield`, `self.frames[fi].clone()` is saved into `GeneratorState.frame`,
  including `env` and `parents`. Stack segment split at `resume_stack` base.
- On resume (`gen.next`), the saved frame is restored onto `self.frames` with
  `gen_id` set; `stack_seg` restored.
- Frame is `Clone`, so `env: Env` (Rc) and `parents: Vec<Env>` clone cheaply
  (Rc refcount).

Requirements for Environment chain:

- The saved frame must preserve `env` (innermost EnvRef) and the full parent
  chain. Since `EnvRef` is `Rc`, cloning the frame keeps the environment alive
  across suspension. No structural change needed beyond ensuring `Frame` still
  carries `env` (and either `parents` or `parent` links).
- If 9A-2.3 adds an explicit `env_stack: Vec<Env>` on `Frame` (recommended in
  binding API §10), it must be included in `Frame`'s `Clone` and saved/restored
  by the generator. Otherwise `ExitBlock` restoration breaks on resume.
- GC must mark `st.frame.env` + parent chain while suspended (already partially
  done; must be updated to walk parent chain).
- Risk: if `EnterBlock`/`ExitBlock` are lowered with compiler-inlined ExitBlock on
  every control-flow path, generator `yield` inside a block must save the env
  *before* any ExitBlock runs. The current yield saves the whole frame, so as long
  as env is on the frame this is fine. But if block scope is implemented via a
  runtime env stack separate from `Frame`, that stack must also be saved/restored.

## 5. EnterThisEnv / ExitThisEnv interaction with Environment chain

Current implementation (`Op::EnterThisEnv`):

- Pops `ctor` (the class) from stack.
- Creates `fresh = new_env()`, inserts binding `this -> Initialized(ctor)` (Var,
  mutable).
- `old = replace(f.env, fresh)`; `f.parents.push(old)`.

Semantics: the fresh env shadows only `this`; all other bindings resolve through
the pushed old env (parent chain). On `ExitThisEnv`, `f.parents.pop()` restores
`f.env`.

Requirements / risks:

- This pattern assumes `parents: Vec<Env>` acts as an env stack. Under the new
  Environment chain, the equivalent is `fresh.parent = Some(old_env)` and
  `f.env = fresh`, with restoration via `f.env = f.env.borrow().parent.clone()`.
  Either keep the `parents`-as-stack shim or add an explicit `env_stack`.
- Arrow functions created inside a static block capture the current env. Because
  `EnterThisEnv` replaced `f.env` with a fresh env whose parent is the old env,
  `MakeFunction` captures `[old, fresh]` (parents+env) today. After migration,
  capturing the fresh env (with parent link to old) is sufficient and preferred;
  the arrow then resolves outer bindings via parent chain and keeps lexical `this`.
- Static block lexical `this`: see §6.
- GC: the pushed old env must remain reachable while `fresh` is current. Since
  `fresh.parent = Some(old)` (or `parents` retains it), and `f.env` is marked,
  walking parent chain covers it.
- Exception safety: if an exception propagates out of a static block without
  `ExitThisEnv`, the env is not restored. Compiler currently emits `ExitThisEnv`
  only on the normal path. Need to ensure `ExitThisEnv` runs on throw/break/
  return paths (mirroring finally handling) — this is part of 9A-2.3 risk (§7).

## 6. Static block lexical this (7E requirements)

Context: `StaticElement::Block(body)` compiles to:

```
LoadVar(class); EnterThisEnv;
LoadVar(class); PushHome;
<body>
PopHome;
ExitThisEnv;
```

Requirements:

- Inside `<body>`, `this` must resolve to the class constructor (lexical this for
  static block). `EnterThisEnv` provides this via a `this` binding in the fresh
  env.
- Arrow functions defined inside the static block must capture lexical `this`
  (= class). Because arrows inherit `this` from the enclosing lexical environment,
  and `EnterThisEnv` makes `this` a binding in that environment, arrows created
  here must capture the fresh env (or its `this` binding) and not rebind `this`.
- `super` inside static block resolves against the class's superclass via
  `home_object` (PushHome sets HomeObject = class). Unchanged by Environment
  migration, but the env chain must not accidentally drop the home object.
- Static private fields/methods may be referenced; their resolution is by private
  name, not environment, so unaffected.
- Risk: if `this` is stored only as a frame-level value (not a binding), arrows
  may fail to see it after env chain migration. Ensure `EnterThisEnv` creates an
  actual `Binding { this, Var, Initialized }` (already does) and that
  `MakeFunction` captures the env containing it.

## 7. Risk assessment for 9A-2.3 (EnterBlock/ExitBlock) integration

### 7.1 Scope of change

- New ops `EnterBlock`/`ExitBlock` (not yet defined). `Stmt::Block` currently
  compiles body inline with no env push. Need to wrap with EnterBlock/ExitBlock.
- `collect_lexical_decls` runs at function top and emits CreateBinding into the
  function env. For block scope, block-level decls must instead be emitted
  after `EnterBlock` so they land in the block env. This requires restructuring
  compilation to collect decls per-block, not only at function top.

### 7.2 Control flow

- break/continue/return/throw must execute `ExitBlock` for every enclosing block
  before leaving. Compiler must inline ExitBlock on each path, mirroring finally
  handling (`finally_stack` in `LoopCtx`). Risk of missing a path -> env leak or
  wrong scope on subsequent execution.
- `try`/`finally`/`catch`: finally blocks may reference block-scoped bindings;
  ExitBlock ordering relative to finally must be defined (exit block env after
  finally runs, or before? JS: block scope ends at block boundary; finally is
  part of try statement). Need careful ordering.

### 7.3 Generator

- `Yield` inside a block: saved frame must include block env. If block scope is
  env-stack based, that stack must be saved/restored. Risk of env mismatch on
  resume if not saved.

### 7.4 Closure

- Function definitions inside a block capture the block env. `MakeFunction`
  must capture the current env (including block). After migration to
  `captured_env`, this is automatic if `f.env` is the innermost env. Risk:
  if capture still uses `parents` list, block env may be omitted.

### 7.5 GC

- More environments (one per block) increase GC root traversal. The recursive
  `mark_env` helper (§2) must be used consistently; otherwise block-scoped values
  may be collected or retained incorrectly.

### 7.6 Performance

- Per-block `Rc<RefCell<Environment>>` allocation on every block entry. Could be
  a measurable overhead. Mitigation: only allocate when the block contains
  lexical declarations (optimization), matching JS spec's "new declarative
  environment" only for lexical decls. But correctness first.

### 7.7 Regression risk

- 1117 passing Test262 tests. Changing `Stmt::Block` and function-top decl
  collection can affect hoisting, TDZ, shadowing. Need incremental rollout with
  regression suite (see phase9a2-regression-report.md).

### 7.8 Recommended sequencing

1. Implement `EnterBlock`/`ExitBlock` ops + env push/pop in VM.
2. Make `Stmt::Block` wrap body; keep `collect_lexical_decls` at function top for
   now (compatibility) to avoid hoisting changes.
3. Move block-level decls to after `EnterBlock` in a follow-up, with per-block
   collection.
4. Add ExitBlock to all control-flow paths (break/continue/return/throw).
5. Run Test262 + targeted shadowing/tdz tests after each step.

## Appendix: relevant file locations

- `dev/bang-runtime/crates/bang-engine/src/vm.rs`: `Frame`, `Environment`, `EnvRef`,
  `Op::EnterThisEnv`/`ExitThisEnv`, `gc()`, `Yield`, `MakeFunction`, frame clone
  sites, generator save/restore.
- `dev/bang-runtime/crates/bang-engine/src/compiler.rs`: `compile`, `collect_lexical_decls`,
  `compile_stmt` (VarDecl/ClassDecl/Block/For/ForIn/ForOf), static block handling.
- `dev/bang-runtime/crates/bang-engine/src/gc.rs`: `mark_value`, `Cell::Func` env
  marking.
- `agents/docs/phase9a2-binding-api.md`: binding resolution API, GC §8, 9B interface.
- `agents/docs/phase9a2-design.md`: overall 9A-2 plan.
