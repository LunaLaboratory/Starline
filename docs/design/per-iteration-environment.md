# Per-Iteration Environment Design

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
