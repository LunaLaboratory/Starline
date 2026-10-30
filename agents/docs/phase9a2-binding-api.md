# Phase 9A-2.2 Design: Binding Resolution API

Status: design only (no vm.rs/compiler.rs/gc.rs edits in this step).  
Scope: unify variable access on an Environment-chain of `Binding`s, replacing the
9A-2.1 flat `HashSet<String>` TDZ flags.

## 0. Current state (9A-2.1)

- `EnvRef = Rc<RefCell<Environment>>`, `Environment { parent: Option<EnvRef>, bindings: HashMap<String, Binding> }`.
- `Binding { kind: BindingKind, state: BindingState, mutable: bool }`.
- `BindingState = Uninitialized | Initialized(Value)`.
- `Frame` still carries `lexical_uninitialized: HashSet<String>` and `lexical_const: HashSet<String>`
  (compatibility shim). `Frame.env: Env`, `Frame.parents: Vec<Env>`.

9A-2.2 removes the shim and routes every variable operation through the five
operations below.

## 1. Core operations

All operations are methods on `Vm` (or helpers called by op handlers). They operate on
the *current* frame's environment chain unless stated otherwise. `EnvRef` is used for
shared environments (closures, generators).

### 1.1 `ResolveBinding`

```rust
fn resolve_binding(&self, name: &str) -> Option<EnvRef>
```

Semantics:
- Search the environment chain starting at the innermost environment.
- Return the first `EnvRef` whose `bindings` contains `name`.
- If none found, return `None` (undeclared). No error is raised here.

Traversal order (see §3).

### 1.2 `CreateBinding`

```rust
fn create_binding(&mut self, name: &str, kind: BindingKind) -> Result<(), BindingError>
// convenience: mutable is derived from kind (see §5 table)
```

Semantics:
- Inserts a new binding into the *current* (innermost) environment only:
  `env.bindings.insert(name, Binding { kind, state: Uninitialized, mutable })`.
- Does not initialize the value. TDZ starts as `Uninitialized`.
- Precondition: no binding with the same name exists in the current environment.
  If it does, the implementation may return `BindingError::Duplicate` (debug builds
  panic). Callers (compiler) guarantee uniqueness per scope.

Error cases:
- `Duplicate` (internal/programming error, not a JS exception).

### 1.3 `InitializeBinding`

```rust
fn initialize_binding(&mut self, name: &str, value: Value) -> Result<(), BindingError>
// op form: InitializeBinding(name) pops `value` from the stack
```

Semantics:
- Resolve the binding (search chain). If not found -> `BindingError::NotFound`
  (internal; should not happen for compiled code).
- Set `binding.state = Initialized(value)`.
- Overrides an already-initialized state (needed for loop re-execution / re-declaration
  evaluated at runtime). Does not check `mutable`.

### 1.4 `GetBindingValue`

```rust
fn get_binding_value(&self, name: &str) -> Result<Value, JsError>
// op form: GetBindingValue(name) pushes the value on success
```

Semantics:
- `env = resolve_binding(name)`:
  - `None` -> `ReferenceError: {name} is not defined`.
  - Some(env):
    - `Uninitialized` -> `ReferenceError: Cannot access '{name}' before initialization`.
    - `Initialized(v)` -> return `v`.

### 1.5 `SetMutableBinding`

```rust
fn set_mutable_binding(&mut self, name: &str, value: Value) -> Result<(), JsError>
// op form: SetMutableBinding(name) pops `value`
```

Semantics:
- Resolve the binding.
  - If `None` (undeclared): create a `Var` binding in the *innermost* environment
    with `mutable = true`, state `Initialized(value)`. This preserves the current
    `store_var` behavior for undeclared assignment (§6).
  - If found:
    - `Uninitialized` -> `ReferenceError: Cannot access '{name}' before initialization`
      (assignment before initialization).
    - `Initialized(_)` and `!mutable` -> `TypeError: Assignment to constant variable '{name}'`.
    - otherwise set `state = Initialized(value)`.

## 2. Mapping to compiler ops

| Compiler op (current) | New lowering |
|---|---|
| `DeclareLexical { name, is_const }` | `CreateBinding(name, if is_const { Const } else { Let })` at block/function entry. |
| `LoadVar(name)` | `GetBindingValue(name)` (TDZ check is inside). |
| `StoreVar(name)` | pop value; `SetMutableBinding(name, value)`. |
| `TypeofVar(name)` | dedicated path (§7): resolve; `None` -> `"undefined"`; `Uninitialized` -> `ReferenceError`; else `typeof value`. |

Compiler changes (9A-2.3 will drive block entry):
- `Stmt::Block` -> `EnterBlock` + declarations (`CreateBinding`) + body + `ExitBlock`.
- `VarDecl Let/Const` -> `CreateBinding(Uninitialized)` at block entry + `InitializeBinding` at declaration expression.
- `typeof IDENT` -> `TypeofVar` (unchanged op, new handler).

During 9A-2.2 (before EnterBlock/ExitBlock), `DeclareLexical` continues to be emitted by
`collect_lexical_decls` at function top, so all lexical bindings live in the function
environment. Parent traversal still works through `Frame.parents`.

## 3. Parent Environment traversal rules

- An `Environment` is a node in a singly linked list via `parent: Option<EnvRef>`.
- `resolve_binding(name)`:
  1. `cur = Some(frame.env)` (innermost).
  2. while `cur` is `Some(env)`:
     - if `env.bindings.contains_key(name)` return `Some(env)`;
     - `cur = env.borrow().parent.clone()`.
  3. If still not found and a frame exists, continue through `frame.parents` environments
     (compatibility shim until 9B folds them into `parent` links).
  4. Finally check `self.globals` (treated as root environment with `parent = None`).
  5. Return `None`.
- `CreateBinding` always writes to the *current* (innermost) environment, never to a
  parent. This is what gives block scope its shadowing.
- `store_var`'s "innermost env that already has the name, else innermost env" behavior
  is replaced by `SetMutableBinding` (resolve first; undeclared creates in innermost).

Shadowing example: `{ let x = 1; { let x = 2; } }` creates two distinct `Binding`s in
two environments; reads in the inner env resolve to the inner binding.

## 4. TDZ enforcement

- `BindingState::Uninitialized` is distinct from `Initialized(Value::Undefined)`.
- `CreateBinding` always starts `Uninitialized`.
- `GetBindingValue` on `Uninitialized` throws `ReferenceError`.
- `SetMutableBinding` on `Uninitialized` throws `ReferenceError` (assignment before
  initialization), even for `let`/`const`.
- `InitializeBinding(name, value)` transitions `Uninitialized -> Initialized(value)`.
  After that, reads succeed and TDZ is cleared.
- `typeof` on an `Uninitialized` binding throws `ReferenceError` (§7), unlike undeclared.

## 5. const reassignment

`mutable` is derived from `BindingKind`:

| Kind | mutable |
|---|---|
| Var | true |
| Let | true |
| Const | false |
| Class | false |
| Function | true |
| Parameter | true |

`SetMutableBinding` on a binding with `mutable == false` and state `Initialized`
throws `TypeError: Assignment to constant variable '{name}'`.  
`const` (and class) bindings are therefore immutable after initialization.  
`let`/`var`/function/parameter bindings remain assignable.

## 6. Undeclared assignment

When `SetMutableBinding(name, value)` cannot resolve `name` in any environment:
- If a frame is active: create a `Var` binding in the innermost frame environment
  (`frame.env`) with `mutable = true`, state `Initialized(value)`.
- If no frame (top-level/global): insert into `self.globals` as before.

This matches the existing `store_var` fallback and keeps `x = 1` (without declaration)
working as a global-ish var in the current function/global scope.

## 7. typeof semantics

`TypeofVar(name)` handler:
1. `env = resolve_binding(name)`.
2. If `env` is `None` (undeclared): push `"undefined"`. No exception.
3. Else read binding state:
   - `Uninitialized` -> throw `ReferenceError: Cannot access '{name}' before initialization`.
   - `Initialized(v)` -> compute typeof `v` (`"undefined"`, `"object"`, `"boolean"`,
     `"number"`, `"string"`, `"symbol"`, `"bigint"`, `"function"`, `"object"`) and push.

Note: `typeof` on a declared-but-uninitialized binding throws; `typeof` on an
undeclared identifier returns `"undefined"`.

## 8. GC considerations

- `Environment.bindings: HashMap<String, Binding>`, and `Binding.state` may own a `Value`
  (`Initialized(Value)`). The GC mark path must traverse these values.
- Current mark path (vm.rs `gc()`):
  ```rust
  for env in frames... {
      roots.extend(env.borrow().bindings.values().cloned()); // Value
  }
  ```
  After migration, bindings values are `Binding`, not `Value`. Update to:
  ```rust
  for b in env.borrow().bindings.values() {
      if let BindingState::Initialized(v) = &b.state {
          roots.push(v.clone());
      }
  }
  ```
  (and same for generators' frames and globals).
- `EnvRef` is `Rc<RefCell<Environment>>`: environments are Rust-reference-counted,
  not GC heap objects. They stay alive as long as any `Rc` exists (frame, parent
  chain, closure). GC only marks the `Value`s inside; it never frees an environment.
- Closure capture (9B) will store an `EnvRef` in function data. Because `Rc` keeps
  the environment alive, captured variables remain valid. Mark path must also mark
  values inside captured environments (they are already covered if the closure's frame
  env chain is marked; for closures not on the stack, the captured `EnvRef` must be
  added to GC roots).
- Risk: `Rc<RefCell<...>>` + GC heap can form retention cycles (closure -> env -> value
  closure). Mitigation: environments are not GC-collected, so no dangling pointers;
  memory reclamation of environments happens only when all `Rc`s drop. 9B should
  consider `Weak<RefCell<Environment>>` for back-references if cycles become a problem.

## 9. Migration plan (9A-2.1 flat HashSet -> Binding-based state)

1. Type change (already in working tree): `Environment.bindings: HashMap<String, Binding>`.
2. Add `resolve_binding / create_binding / initialize_binding / get_binding_value /
   set_mutable_binding` methods on `Vm`.
3. Rewrite op handlers:
   - `LoadVar` -> `get_binding_value` (push result).
   - `StoreVar` -> `set_mutable_binding`.
   - `DeclareLexical` -> `create_binding`.
   - `TypeofVar` -> §7 path.
4. Update `lookup`/`store_var` callers or remove them; keep `lookup` as a thin
   wrapper returning `Option<Value>` for any remaining internal callers.
5. Update GC mark path (§8).
6. Remove `lexical_uninitialized` and `lexical_const` fields from `Frame` and all
   construction sites (including generator frame snapshots). Update `Clone`/debug.
7. Update `new_env`, `new_frame`, generator save/restore.
8. Run Test262; expect parity with 9A-2.1 baseline, then improve.

Compatibility note: during steps 2-5, both old HashSet and new Binding state may
coexist. Remove HashSet only after all handlers are migrated (step 6).

## 10. Interface with 9A-2.3 (EnterBlock/ExitBlock) and 9B (closure capture)

### 9A-2.3 EnterBlock / ExitBlock

- `EnterBlock`:
  - `new_env = Environment { parent: Some(current_env), bindings: HashMap::new() }`.
  - set `frame.env = Rc::new(RefCell::new(new_env))`.
  - (No change to `frame.parents`.)
- `ExitBlock`:
  - `frame.env = frame.env.borrow().parent.clone().unwrap_or_else(|| frame.env.clone())`
    (or restore from a saved env stack). Prefer keeping an explicit
    `env_stack: Vec<Env>` on `Frame` to avoid parent-chain ambiguity.
- `CreateBinding` for block-level `let`/`const`/`class` is emitted at block entry
  (after `EnterBlock`), so bindings land in the block environment.
- `ResolveBinding` parent chain (§3) naturally finds outer block/function/global bindings.
- Control flow (break/continue/return/throw): compiler inlines `ExitBlock` for each
  path, mirroring finally handling.

### 9B closure capture

- Function definition captures the current environment: store `captured_env: Option<EnvRef>`
  in function data (the lexical environment at definition time).
- On call: create a new function environment whose `parent = captured_env` (or global
  if none); assign to `frame.env`. Parameters -> `CreateBinding(... Parameter)` +
  `InitializeBinding`.
- Variable resolution crosses closure boundaries through the `parent` chain.
- GC: add captured environments of all reachable closures to roots (or mark their
  binding values). Environments are Rc-kept; closures keep them alive.
- `Frame.parents` can be retired once `parent` links are fully populated; keep it
  during migration.

## Error types

```rust
enum BindingError { NotFound, Duplicate }
enum JsError { ReferenceError(String), TypeError(String) }
```

JS-facing errors are thrown via existing `throw_error(kind, message)`.

## Non-goals

- No changes to vm.rs/compiler.rs/gc.rs in this document step.
- No new Op variants here beyond those already planned; EnterBlock/ExitBlock are 9A-2.3.
- No `var` hoisting / loop per-iteration scope (9C).