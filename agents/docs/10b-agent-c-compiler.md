# 10B Agent C: Compiler Integration Design — Per-Iteration Environment

Scope: compiler-side design for per-iteration environments in Bang! runtime (`dev/bang-runtime/crates/bang-engine`). Docs only; no source edits.

## 1. Current For loop compilation

Reference: `compiler.rs` `Stmt::For` (≈677):

```
ClearCompletion
(init)                      // compile_stmt, often VarDecl → StoreVar
top = ip
(test) → JumpIfFalse(end)
inner = LoopCtx::nested()   // breaks/continues scoped to this loop
body statements
cont_target = ip
(update) → Pop              // compiled after body, before Jump
patch continues → cont_target
Jump(top)
end: patch exits/breaks
RequireCompletion
```

Key observations:
- `init` is compiled once, in the current (loop-enclosing) environment. For `let`/`const` heads there is **no** `loopEnv` and **no** per-iteration environment today; the binding lives wherever `compile_pattern_binding` creates it (usually the current function/block env).
- `update` is compiled with `loop_ctx` restored to the parent (`*loop_ctx = *inner.parent.unwrap()` is done after capturing cont/brk but before `update`? Current code captures `(cont, brk)` then compiles update with the *inner* context in 10B? Actually current code compiles update with `loop_ctx` which at that point is still the saved `inner`'s parent? Need verify: after `let (cont, brk) = ...`, `*loop_ctx` has not yet been restored; it is restored at the very end. The update expression is compiled while `loop_ctx` is still `inner` (blocks count may be >0), so block tracking is slightly off — noted as minor in 9c audit).
- `collect_var_decl_names` walks `For.init` and hoists `var` names to the function/global env. `collect_all_lexical_names` walks `For.init` for duplicate-name early errors.
- `collect_lexical_decls` does **not** descend into `For` (falls to `_ => {}`), so `let`/`const` loop variables are never declared at function top — correct, they belong to the loop/per-iteration scope.

## 2. Where to insert per-iteration env creation

Spec (Agent A §2, §3): per-iteration environments are created:
- `for (let …)` classic: once before the first test, and once after the body but before `increment`, on **both** the normal and `continue` paths. `const` and `var` do not get per-iteration envs.
- `for (let/const … in/of …)`: a fresh `iterationEnv` is created **each iteration**, before the body, for both `let` and `const`.

Compiler insertion points:

### 2.1 Classic `for`

```
// loopEnv (lexical heads only)
EnterBlock                          // new block env, parent = current
DeclareLexical name (Let/Const)     // for each bound name
(init expression + InitializeBinding)
// first per-iteration env (let only)
if has_let_names:
    EnterPerIterationEnv(let_names)  // parent = outer(loopEnv); copy values
top:
(test)
JumpIfFalse(end)
inner.blocks = loop_env_count       // 1 (loopEnv) + 1 if let per-iter env
body...
cont_target:
if has_let_names:
    EnterPerIterationEnv(let_names)  // copy current loop var into fresh env
(update) → Pop
patch continues → cont_target
Jump(top)
end:
ExitBlock (loopEnv)                 // restore to enclosing env
```

On `break`/`return`/`throw`, the existing `for _ in 0..loop_ctx.blocks { ExitBlock }` already unwinds the per-iteration + loop envs (provided `inner.blocks` is set to the loop-env count, see §6).

### 2.2 `for-in` / `for-of`

```
(eval object/iterable)
ForInInit / ForOfInit
top:
ForInNext / ForOfNext
JumpIfFalse(end)
if lexical head:
    EnterIterationEnv(bound_names)   // fresh env, parent = loop's oldEnv
(destructure target + InitializeBinding)
body...
patch continues → top  (no update expression; iterator advances at top)
Jump(top)
end: ...
ExitBlock?  // iteration env is created per iteration; body's nested blocks already exited via breaks. Normal completion: each iteration's env is abandoned when next EnterIterationEnv overwrites fr.env; no explicit ExitBlock needed, but final restore to oldEnv is handled by loop termination. For safety emit one ExitBlock if a lexical env is still current? See §4.
```

## 3. let / const / var handling

| Head kind | loopEnv? | Per-iteration env? | Binding mutability |
|---|---|---|---|
| `let` classic | yes | yes (mutable copy) | mutable |
| `const` classic | yes | no (shared loopEnv binding) | immutable |
| `var` classic | no | no | var (function/global env, shared) |
| `let`/`const` for-in/of | no (iterationEnv directly) | yes (fresh each iteration) | let mutable, const immutable |
| assignment head (`for (x = …)`) | no | no | existing binding |

Implementation:
- Detect lexicality: `init` is `Stmt::VarDecl { kind: Let|Const, target }` (classic) or `ForIn/ForOf.decl` is `Let|Const`.
- `var` heads keep the existing path (StoreVar in function/global env, no EnterBlock).
- Assignment heads keep existing path (StoreVar to resolved binding).
- `const` classic must enforce immutability: the loopEnv binding is created with `is_const = true` (`DeclareLexical { is_const: true }`), so `set_mutable_binding` rejects reassignment. The increment expression `x++` will fail with TypeError, matching spec.
- Destructuring patterns in the head (`for (const {a,b} of …)`) bind all names in the same per-iteration env. `compile_destructure` must target the per-iteration env; `DeclareLexical` must be emitted for each bound name (currently `lexical_decl_names` returns `Vec::new()` for non-Ident patterns — extend to destructure names, see §5).

## 4. Closure capture of the per-iteration env

`Op::MakeFunction` captures `fr.env` (innermost) plus the `parents` chain. Therefore, as long as the body executes in a per-iteration environment whose parent chain skips the shared `loopEnv` and points directly at the enclosing function/global env, closures capture the per-iteration binding and observe the correct value.

Runtime requirement (new ops):
- `EnterPerIterationEnv(names)`: 
  1. `cur = fr.env` (current iteration or loopEnv on first call).
  2. `outer = cur.parent` if `cur` is a per-iteration/loop env else `cur` (enclosing env). In practice `outer` is the env that should be the parent of the new env (for classic: `oldEnv`; for the first call `cur == loopEnv`, `outer = loopEnv.parent`).
  3. `new_env = NewDeclarativeEnvironment(outer)` (is_block = true, marked `is_iteration = true`).
  4. For each name: `CreateMutableBinding(name, false)` then `InitializeBinding(name, cur.GetBindingValue(name))` (strict read; if cur lacks the binding, initialize to undefined — should not happen for declared names).
  5. `fr.env = new_env`.
- `EnterIterationEnv(names)` (for-in/of): same as above but `outer = cur` when `cur` is not already an iteration env (first iteration), else `cur.parent`. Mark as iteration env.

Closures created during the body store `fr.env` (the iteration env), whose parent is `oldEnv`, so:
- The loop variable resolves to the per-iteration binding (correct value).
- Outer variables resolve through `parent` to `oldEnv` / enclosing function env (shared, as expected).
- No accidental observation of later iterations, because the new env's parent skips all previous iteration envs.

GC implication (must be fixed before/alongside): `Heap::mark_value` for `Cell::Func` must walk `Environment.parent` chains, not just direct bindings, otherwise outer bindings captured only via parent may be collected. See `phase9c-audit.md` §GC.

## 5. `collect_lexical_decls` interaction with per-iteration

Current behavior:
- `collect_lexical_decls(s)` emits `DeclareLexical` only for direct `VarDecl { Let|Const, BindPattern::Ident }` and `ClassDecl`. It does **not** descend into `For`/`ForIn`/`ForOf`/`Block`? It *is* called per statement in `Block` handling (`for s2 in body { collect_lexical_decls(s2, ops) }`), but for a `For` stmt it does nothing, so loop vars are not declared at block entry.
- `collect_all_lexical_names` descends into `For.init`/body for duplicate-name detection.

Design rules:
1. **Do not** emit `DeclareLexical` for classic/for-in/for-of lexical heads at function/block entry. They are declared inside the per-iteration/loop env at runtime (`EnterBlock`/`EnterPerIterationEnv`/`EnterIterationEnv` create the bindings). Emitting them at function entry would create a same-named binding in the wrong (outer) env, causing shadowing bugs and breaking TDZ.
2. `collect_all_lexical_names` should **continue** to descend into `For*` heads/bodies for the duplicate-declaration early error (`var x` and `let x` of same name in one function). This is purely a name set; no ops emitted.
3. `collect_var_decl_names` should keep hoisting `var` names from `For*` heads/bodies to the function/global env. For per-iteration correctness, `var` bindings remain shared (no per-iteration env) — unchanged.
4. Extend `lexical_decl_names` / `collect_lexical_decls` to handle destructuring patterns (`BindPattern::Array`/`Object`/`ArrayRest`/`Default`) so that `EnterBlock`/`Enter*Env` can declare every bound name. Currently only `BindPattern::Ident` is handled; destructuring loop heads (`for (const {a,b} of …)`) would otherwise skip declaration. Add a helper `bind_pattern_names(p) -> Vec<String>` used by both `lexical_decl_names` and the new Enter* ops.
5. For `for-in`/`for-of` lexical heads, `ForDeclarationBindingInstantiation` (runtime side of `EnterIterationEnv`) creates the binding(s) in the new env; the compiler's `DeclareLexical` is not used there. The compiler only emits `EnterIterationEnv(names)` and then `compile_destructure(target, …)` which calls `InitializeBinding` (or `StoreVar` fallback). Ensure `compile_destructure` uses `InitializeBinding` for lexical targets.

## 6. Nested loops

Each loop creates its own `loopEnv` (classic lexical) and/or per-iteration envs. To prevent a `break`/`continue`/`return` in an inner loop from unwinding outer loop envs:

- `LoopCtx` already has `blocks: usize` and `parent: Option<Box<LoopCtx>>`. Keep `blocks` as the **delta** of envs entered by this loop and its body, not the absolute depth.
- When entering a loop, create `inner = LoopCtx::nested()` and set `inner.blocks = loop_env_count`:
  - classic lexical `let`: 2 (loopEnv + per-iteration env) when `has_let_names`, else 1 (loopEnv only, for `const`).
  - classic `const`: 1 (loopEnv).
  - `for-in`/`for-of` lexical: 1 (the per-iteration env, created each iteration but counted once for break/unwind).
  - `var`/assignment heads: 0 (no loop-created envs) — unchanged.
- Nested `Stmt::Block { scoped: true }` increments `loop_ctx.blocks` (existing behavior) and restores on exit.
- `Break`/`Continue`/`Return` emit `for _ in 0..loop_ctx.blocks { ExitBlock }` using the inner loop's delta, so only this loop's envs (and nested blocks) are unwound. Outer loop envs are owned by the outer `LoopCtx` and are not touched.
- `Throw` must also emit `ExitBlock` for `loop_ctx.blocks` at compile time (currently it does not — see 9c audit §2). Add:
  ```
  Stmt::Throw(e) => {
      compile_expr(e, ops, loop_ctx)?;
      for _ in 0..loop_ctx.blocks { ops.push(Op::ExitBlock); }
      ops.push(Op::Throw);
  }
  ```
  This handles synchronous throws inside the loop. Cross-try unwinding still requires the runtime to restore `fr.env` (9c audit §2 recommendation: store env at handler registration and restore on catch).
- Labeled break/continue (`compile_labeled_jump`) currently does not emit `ExitBlock` for blocks. Extend it to emit `for _ in 0..loop_ctx.blocks { ExitBlock }` before the jump, so labeled jumps out of nested blocks/per-iteration envs unwind correctly. (This is a pre-existing gap amplified by per-iteration envs.)

## 7. Labeled break/continue

- `Stmt::Labeled { label, body }` sets `pending_label` on the current `LoopCtx`; the immediately following loop takes it via `inner.label = outer.pending_label.take()`.
- With per-iteration envs, the labeled loop's env count (`inner.blocks`) includes the per-iteration/loop envs, so labeled break/continue must unwind them. The changes in §6 (exit blocks in `compile_labeled_jump`) cover this.
- `continue LABEL` on a classic `for` must still execute the `increment` after unwinding to the labeled loop's per-iteration env. The continue target is `cont_target` (after body, before `EnterPerIterationEnv` + update). The unwound env at jump time is the per-iteration env of the current iteration (because break/continue emits ExitBlock for nested blocks only, not the per-iteration env itself — the per-iteration env is the loop's current env and is not exited). Thus `EnterPerIterationEnv` at `cont_target` reads from the correct current binding and creates the next iteration's env. Good.
- If a labeled `continue` targets an outer loop, the inner loop's per-iteration envs are exited by the ExitBlocks, and the jump lands in the outer loop's `cont_target`, which creates its own next per-iteration env. Correct.

## 8. Summary of required compiler changes

1. Add detection of lexical for heads (`Let`/`Const`) in `Stmt::For`, `ForIn`, `ForOf`.
2. Emit `EnterBlock`/`DeclareLexical`/init for classic lexical `loopEnv`.
3. Emit `EnterPerIterationEnv` (new op) before first test and before update (let only).
4. Emit `EnterIterationEnv` (new op) per iteration for lexical for-in/of.
5. Set `inner.blocks` to the loop-created env count.
6. Emit `ExitBlock` for `Throw` and in `compile_labeled_jump`.
7. Extend `lexical_decl_names`/`collect_lexical_decls` to destructure patterns via `bind_pattern_names`.
8. Do not emit `DeclareLexical` for loop vars at function/block entry (already absent; keep).
9. Keep `collect_var_decl_names` hoisting `var` from loops (unchanged).
10. Coordinate with VM: implement new ops and GC parent-chain traversal before enabling.

No source changes in this document. Implementation is deferred to the integration phase.