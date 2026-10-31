# 9C Regression Audit (Agent C, docs only)

Scope: audit the 9C changes (`Phase 9C-1..9C-3 var hoisting, function env, per-iteration env`, commit 1841c0d9) for potential regression causes. Focus: (1) DeclareVar env placement, (2) per-iteration EnterBlock/ExitBlock with break/continue/return/throw, (3) var hoisting vs let/const TDZ, (4) is_block skip in store_var. No edits to vm.rs/compiler.rs/gc.rs.

References:
- `dev/bang-runtime/crates/bang-engine/src/compiler.rs` (`collect_var_decl_names`, `compile`, `compile_function_body`, For loop codegen)
- `dev/bang-runtime/crates/bang-engine/src/vm.rs` (`Op::DeclareVar`, `resolve_binding`, `set_mutable_binding`, `EnterBlock`/`ExitBlock`, `unwind_exception`)

## 1. DeclareVar env placement

Implementation: `Op::DeclareVar` handler walks up from `f.env` following `Environment.parent` while `is_block`, then inserts a `Var` binding initialized to `undefined`. Top-level/function bodies emit `DeclareVar` for names collected by `collect_var_decl_names`.

Findings / risks:
- **Function shadowing regression (HIGH).** `DeclareVar` first checks `self.resolve_binding(&name).is_none()`. `resolve_binding` traverses `f.env` AND `f.parents` (captured outer scopes) AND globals. In a nested function whose outer scope already has a binding of the same name, `resolve_binding` returns the outer env, so `DeclareVar` skips creating an inner binding. Subsequent `var x = ...` compiles to `StoreVar` -> `set_mutable_binding` -> `resolve_binding` finds the OUTER binding and mutates it. This breaks function scoping: an inner `var x` no longer shadows an outer `var/let/const x`; instead it aliases the outer binding. This is a real regression for any code relying on var shadowing across function boundaries.
- **Arrow/function envs are fresh per call** (`new_env`, parent None), so the walk is mostly correct for block nesting, but the resolve_binding guard defeats per-function independence for same-named vars.
- **No per-function isolation check.** DeclareVar should only consult the current function env chain (block -> function env), not captured outer envs, when deciding whether to create. Using `resolve_binding` (which crosses function boundary via Frame.parents) is wrong for hoisting placement.
- **Top-level/global.** When `frames` is empty, uses `globals`. OK. But if a global already has the name via outer frame parents, skipped; acceptable for global redeclaration maybe, but masks redeclaration.

Recommendation: change the guard to check only the target function/global env (walk is_block to non-block, then check `bindings.contains_key`), not `resolve_binding`. Do not cross Frame.parents.

## 2. Per-iteration EnterBlock/ExitBlock (break/continue/return/throw)

Implementation: For loops with lexical init (`let`/`const`) set `inner.blocks = 1`, emit `LoadVar`, `EnterBlock`, `DeclareLexical`, `InitializeBinding` before body, and `ExitBlock` after body. Break/continue/return emit `ExitBlock` for `loop_ctx.blocks`.

Findings / risks:
- **Break/continue/return inside nested blocks:** `loop_ctx.blocks` is incremented/restored by Block handling, so a break inside an inner scoped block emits the correct number of ExitBlocks. OK provided break statement is compiled while blocks count reflects entered blocks. Verified in Block handling (saved_blocks pattern). Good.
- **Throw (HIGH risk).** `Stmt::Throw` does not emit ExitBlock. Runtime `unwind_exception` pops to catch handler or pops frames, but **never restores `fr.env`**. When an exception is thrown inside a per-iteration block env, `fr.env` remains that block env when the catch handler runs (or the frame is popped). Consequences:
  - A catch in the same function executes with `fr.env` still pointing at the per-iteration block env, so subsequent statements may observe/leak that iteration's lexical bindings.
  - With nested try inside loops, block envs accumulate across iterations if not restored.
  - Even without per-iteration envs this was latent; per-iteration envs amplify it.
- **Continue target / update expression:** `cont_target` is computed after body; the per-iteration `ExitBlock` is emitted before `cont` jump via the blocks count. But the update expression is compiled with `loop_ctx` whose blocks count? In current code, after body `*loop_ctx` not yet restored from inner at the point of emitting cont Target? Let me note: `inner` holds blocks=1; cont jump emitted inside inner scope (blocks=1) then patched. The update expression is compiled after `*loop_ctx = *inner.parent`? Actually in code, after capturing (cont, brk), `*loop_ctx` is restored to parent, then update compiled with restored (blocks=0) context. So update expression cannot break/continue out of update (fine, expressions don't enter blocks), but if update contains a block expression it won't track. Minor.
- **Generator resume:** Frame (env/parents) saved in GeneratorState; restored on resume. Per-iteration block env lifetime preserved across yield. OK but increases leak risk if generator never completes.
- **Return inside per-iteration block:** emits 1 ExitBlock then Return. Good. But if return is inside an inner block, blocks count higher, emits all. Good.

Recommendation: either make throw path emit ExitBlocks (compile-time, like break) — but throw can cross try boundaries dynamically; better to make `unwind_exception` restore `fr.env` to a saved env, or track block depth in handler. At minimum, store the env at handler registration and restore on catch.

## 3. Var hoisting vs let/const TDZ

Implementation: `collect_var_decl_names` runs first, emitting `DeclareVar` (Var binding, initialized undefined) for simple `var x` decls; then `collect_lexical_decls` emits `DeclareLexical` (Let/Const, Uninitialized) for lexical decls.

Findings / risks:
- **Ordering of DeclareVar vs DeclareLexical in same scope:** DeclareVar executes first and may create a `Var` binding in the function/global env. Then DeclareLexical creates a `Let/Const` binding in the block env (f.env). Different envs, so no duplicate-declaration detection. `var x; let x;` in same function should be a SyntaxError but is silently allowed; the two bindings coexist in different envs, and reads may resolve to one depending on scope chain. Regression vs spec.
- **Hoisting creates Var binding even when a lexical binding of same name exists in an outer scope.** Because DeclareVar guard uses `resolve_binding` (crosses outer), it may skip or create inconsistently. Combined with (1), shadowing breaks.
- **Incomplete hoisting (HIGH).**
  - `collect_var_decl_names` only handles `BindPattern::Ident` targets. Destructuring `var {a,b} = ...` and `var [x,y] = ...` are NOT hoisted. Their bindings are created lazily by `StoreVar`/`set_mutable_binding` (fallback, non-block env) at execution time, initialized to the assigned value rather than `undefined`. Reads before execution yield "not defined" instead of `undefined`, and TDZ-like errors may appear for vars.
  - For-loop heads: `collect_var_decl_names` handles `Stmt::For { init }` but NOT `ForIn`/`ForOf` targets. `for (var x in obj)` / `for (var x of it)` vars are not hoisted to function scope. Also destructuring targets in for-in/of heads not collected.
  - Nested function bodies are handled separately (compile_function_body), but `collect_var_decl_names` does not descend into function expressions/arrow functions for the outer scope — correct for scoping, but means outer hoisting misses vars that are textually in nested function? No, those belong to nested scope. OK.
  - `collect_var_decl_names` does not descend into `Stmt::Function`/class bodies for the current scope? It ignores them entirely (falls to `_ => {}`), so vars inside a function declaration body are not hoisted to the enclosing function/global. Correct (function scope). But top-level function declarations create their own scope via compile_function_body. OK.
- **let/const TDZ interaction with var hoisting:** Because var binding is created in function env initialized undefined, and lexical binding in block env uninitialized, a `var x` and `let x` of same name in nested blocks can resolve to different bindings depending on which env is innermost. `resolve_binding` returns the first env (innermost) containing the name; block env is checked before function env via Frame.env chain? Actually resolve_binding checks f.env first (block or function), walking parent. If both function env (var) and an inner block env (let) have x, inner block env wins. If a block has only var (hoisted to function env), reading in that block resolves to function env -> undefined before decl. OK for var. But if an inner block declares `let x`, it shadows; fine.
- **Potential TDZ bypass:** `TypeofVar` returns "undefined" string when resolve_binding is None. For a hoisted var, resolve_binding is Some -> returns typeof of undefined value -> "undefined" anyway. OK. For a non-hoisted var (destructure), resolve_binding None before execution -> typeof returns "undefined" without ReferenceError, matching spec for undeclared? Actually typeof undeclared is "undefined" in JS. OK.

Recommendation: extend `collect_var_decl_names` to handle destructuring patterns and for-in/of var heads; hoist all `var` decls (including destructuring names) to the nearest function/global scope. Add duplicate lexical declaration detection across var/let/const in same scope.

## 4. is_block skip in store_var

Implementation: both `DeclareVar` handler and `set_mutable_binding` fallback walk `parent` while `is_block` to find a non-block env. `is_block` is set true only by `EnterBlock` (runtime) for block envs; function/global envs created via `new_env`/globals have `is_block: false`.

Findings / risks:
- **Correct for block envs created by EnterBlock.** EnterBlock sets parent = current env, is_block true. Walk reaches nearest function/global env. Good.
- **But `is_block` is a single bool on Environment; block-ness is not propagated to child envs created by other means.** E.g., `EnterThisEnv` / static blocks / class field init may create envs with `is_block`? Need check. If an env is created with `is_block: false` but is semantically a block (or vice versa), the skip misclassifies. Let me note `EnterThisEnv` creates a duplicate env; if its is_block flag differs from source, hoisting placement changes.
- **Frame.parents vs Environment.parent mismatch.** `is_block` walk uses `Environment.parent`, but function scope chain uses `Frame.parents`. For a block env inside a function, parent is the function env (new_env, parent None). Walk stops there. Good. But for a closure's captured block env, `Environment.parent` may point to a function env that is no longer the current frame's function env; hoisting into that captured env could be wrong. However DeclareVar only runs at compile-time execution in a specific frame, using current frame's env. OK.
- **Globals env has is_block false.** Walk stops at globals. Good.
- **Potential infinite/incorrect walk if parent None while is_block true.** If a block env has no parent (shouldn't happen via EnterBlock, but possible via manual env creation), walk breaks and creates binding in the block env anyway. Could leak var into a block. Low risk.
- **store_var fallback (undeclared assignment) creates Var in non-block env.** This matches implicit global/function var behavior for undeclared assignments (non-strict). OK, but combined with per-iteration envs, an undeclared assignment inside a loop body creates in function env (shared) — correct for var. Good.
- **Const enforcement:** set_mutable_binding checks `mutable` flag. Vars created by fallback are mutable. Const bindings created via DeclareLexical have mutable=false. But a `const` loop variable in per-iteration env: assignment to it calls set_mutable_binding -> resolve_binding finds the per-iteration block env binding (mutable false) -> TypeError. Good. But if resolve_binding accidentally resolves to an outer var of same name, const enforcement may be bypassed. Linked to (1).

Recommendation: ensure all env-creating sites set `is_block` consistently; consider replacing the bool with an enum (Function/Block/Global) to avoid ambiguity. Add tests for is_block classification across EnterThisEnv/static blocks.

## Summary of regression risk (priority)

HIGH:
1. Inner `var` shadowing outer same-named binding broken by DeclareVar's resolve_binding guard (focus 1).
2. Destructuring and for-in/of `var` heads not hoisted (focus 3) -> undefined-before-decl reads fail.
3. Throw unwinding does not restore block env with per-iteration envs (focus 2).

MEDIUM:
4. `var`/`let` same name in same scope not detected as duplicate declaration (focus 3).
5. is_block classification consistency across non-standard env creators (focus 4).
6. Generator leak risk amplified by per-iteration envs.

LOW:
7. Update expression block tracking minor (focus 2).
8. TypeofVar behavior for non-hoisted vars acceptable.

No code changes made. Docs only.
