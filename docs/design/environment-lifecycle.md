# Environment Lifecycle Design

## 1. Environment Types

| Type | Created by | Parent | Lifetime |
|------|-----------|--------|----------|
| Function env | Function call | global env (or closure-captured env) | Function frame lifetime |
| Block env | EnterBlock (Stmt::Block scoped=true) | Current env | Block scope (normal/abrupt exit) |
| Loop env | EnterBlock (lexical for init) | Function/block env | Loop lifetime |
| Per-iteration env | CreateIterationEnv | Loop outer env | Retained for closures; otherwise dropped on next iteration |
| Catch env | EnterBlock (catch body) | Try's env | Catch scope |
| Switch env | EnterBlock (switch body) | Current env | Switch scope |

## 2. Creation Rules

1. **Function env**: Created on function call. Parent = closure-captured env (or global). Contains params + var hoisted bindings.
2. **Block env**: Created on `Stmt::Block { scoped: true }`. Parent = current env. Contains lexical bindings declared in block.
3. **Loop env**: Created at lexical for-loop entry. Parent = current env (function/block). Contains loop variable binding (Uninitialized → Initialized after init).
4. **Per-iteration env**: Created per iteration (CreateIterationEnv). Parent = loop outer env (NOT loop env, NOT previous per-iteration env). Contains copy of loop variable binding.
5. **Catch env**: Created at catch entry. Parent = try's env. Contains catch parameter binding.
6. **Switch env**: Created at switch entry. Parent = current env. Contains lexical bindings from all cases.

## 3. Restoration Rules

| Completion | Environment restoration |
|------------|----------------------|
| Normal block exit | ExitBlock → parent |
| break (from loop) | PopLoopEnv → loop outer env; ExitBlock for nested blocks |
| continue (from loop) | No restoration (per-iteration env stays current; next iteration creates new env) |
| return | Frame popped (env goes with frame); closures retain via Rc |
| throw | Handler restores frame.env to try-entry env |
| Generator yield | Frame cloned (env + parents preserved) |
| Generator return/throw | Frame popped |

## 4. Ownership and Lifetime

- Environment is `Rc<RefCell<Environment>>` — Rust reference-counted.
- Parent chain keeps outer envs alive as long as inner env is alive.
- Closure captures EnvRef (Rc clone) → env stays alive as long as closure is reachable.
- Generator suspends with Frame clone → env stays alive as long as generator is reachable.
- GC marks env-derived Values via `mark_env` (walks parent chain).

## 5. Rc vs GC

- Rust Rc: controls Rust-level memory reclamation. Env is dropped when refcount = 0.
- GC (mark/sweep): controls heap Value reclamation. GC marks Values reachable from envs.
- Cycle: Closure (heap) -> Env (Rc) -> Binding -> Value::Func (heap) -> Closure. GC breaks cycle by sweeping unreachable Func cells, releasing Rc.
- Risk: Rc may keep env alive even after GC considers it unreachable (if Rust reference exists). This is correct (generator still reachable).

## 6. Environment Chain Traversal

`resolve_binding(name)`:
1. Start at frame.env.
2. Walk Environment.parent chain (inner → outer).
3. If not found, walk frame.parents (captured lexical chain).
4. If not found, search globals.

Per-iteration envs have parent = loop outer env (not previous per-iteration env). This keeps chains short and correct.

## 7. is_block Flag

- `is_block = true` for block envs and per-iteration envs.
- `is_block = false` for function/global envs.
- `initialize_binding` walks up past block envs to find non-block env (for var hoisting).
- `set_mutable_binding` for undeclared vars creates binding in nearest non-block env.

## 8. Open Questions

- Should per-iteration envs be tracked separately from block envs? (Currently both use EnterBlock/ExitBlock + is_block=true)
- How to distinguish loop outer env from function env in GC marking?
- Should completed generators be cleaned up during GC? (Currently retained in self.generators)
'''
open(p, "w", encoding="utf-8").write(s)
print("done")