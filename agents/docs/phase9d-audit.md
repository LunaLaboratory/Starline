# Phase 9D Audit — Catch / Switch / Early Errors & Environment Restoration (Agent D, docs only)

Scope: audit ECMAScript lexical block scope semantics for `try/catch`, `switch`, and early errors as implemented in Bang! runtime, focusing on catch parameter scoping/shadowing, optional catch binding, switch lexical scope, environment restoration on break/return/throw, and GC reachability. No edits to `vm.rs` / `compiler.rs` / `gc.rs` beyond the catch-scope work already in progress.

References:
- `dev/bang-runtime/crates/bang-engine/src/vm.rs` (`Environment`, `Frame`, `EnterBlock`/`ExitBlock`, `resolve_binding`, GC)
- `dev/bang-runtime/crates/bang-engine/src/compiler.rs` (try/catch/switch compilation, hoisting, early errors)
- `dev/bang-runtime/crates/bang-engine/src/gc.rs` (`Heap::mark_value`, sweep)
- `agents/docs/phase9c-audit.md`, `agents/docs/phase9b-lifetime-audit.md`

## 1. try/catch environment semantics

Spec intent:
- The catch clause creates a new declarative environment whose `[[OuterEnv]]` is the try block's environment. The catch parameter is bound in this new environment (shadowing any outer binding of the same name) and is initialized with the thrown value. After the catch block completes, the outer binding (if any) must be restored.
- `catch {}` (optional binding, ES2019) omits the parameter; no binding is created.

Current implementation:
- `Stmt::Try` compiles the catch handler inside a fresh block environment: `EnterBlock`, optional `DeclareLexical` for the param, `InitializeBinding(param, thrown)` (or `Pop` for optional), body statements, `ExitBlock`. This gives the catch param its own binding that shadows outer names of the same identifier, and `ExitBlock` restores `Frame.env` to the try environment on normal completion.
- Verified by `catch_scope_basic.js`, `catch_shadowing.js`, `catch_optional.js`.

Risks:
- Abrupt completion (return/break/continue/throw) inside the catch body must still execute `ExitBlock` to restore `Frame.env`. The current code emits `ExitBlock` only on the normal path; abrupt control flow may bypass it, leaking the catch env. This mirrors the pre-existing block-scope gap noted in phase9a2-4-audit (throw/break not emitting ExitBlock).
- Exception rethrown from catch: `ExitBlock` is emitted before `has_finally` handling on the normal path, but a throw inside the handler jumps to the outer handler without running `ExitBlock`.

## 2. switch environment semantics

Spec intent:
- A `switch` statement creates a single lexical environment for all case clauses. `let`/`const`/`class` declarations in any case are hoisted (uninitialized) to the top of that environment (TDZ until the declaring case executes). Cases share the environment, so a binding declared in one case is visible (subject to TDZ) in another.

Current implementation:
- The compiler does not emit `EnterBlock`/`ExitBlock` for the switch as a whole, nor `DeclareLexical` for lexical declarations across cases at switch entry. Lexical declarations inside cases are handled by `collect_lexical_decls` only when the case body runs, so cross-case TDZ visibility is not guaranteed; a read in a non-declaring case may resolve to an outer binding ("not defined") rather than TDZ.
- `var` declarations in cases are hoisted to the function/global scope via `collect_var_decl_names`, matching spec for `var`.
- `break` restores the environment via the surrounding block/function env (verified by `switch_break_env.js`).
- Verified by `switch_scope.js` (fallthrough sharing) and `switch_tdz.js` (current behavior: not-defined rather than TDZ).

Recommendation: emit a single `EnterBlock` around the whole switch body and pre-declare all lexical bindings found in any case at switch entry, then `ExitBlock` on all exits (including break/return/throw).

## 3. Early errors

Spec intent (static semantics):
- Duplicate lexical declarations of the same name in the same scope → SyntaxError.
- A `var` declaration and a lexical declaration of the same name in the same function/global scope → SyntaxError.

Current implementation:
- Duplicate `let`/`const`/`class` in the same scope is detected in `compile()` and `Stmt::Block` (phase9a2-4) → SyntaxError. Verified by `early_error_duplicate_let.js`.
- `var` vs lexical conflict is detected at top level in `compile()` (var_names ∩ lexical names) → SyntaxError. Verified by `early_error_var_lexical.js`.
- Function-scope and block-scope var/lexical conflict may not be fully covered; only top-level is checked. Nested function/block cases are not verified here.

## 4. Environment restoration & GC

Spec intent:
- On abrupt completion (break/continue/return/throw) of a block, the VM must restore `Frame.env` to the enclosing environment so bindings do not leak and GC can reclaim the block env.
- Block environments that are no longer referenced (no closures) must be collectable.

Current implementation:
- `EnterBlock`/`ExitBlock` manipulate `Frame.env` and `Frame.parents` (push/pop). Normal paths emit `ExitBlock`; abrupt paths (break/continue/return/throw) generally do not, so block envs can persist on `Frame.env` and leak (noted in phase9a2-4-audit and phase9c-audit).
- Catch env restoration has the same gap on throw/return inside catch.
- Switch has no block env today, so no restoration issue, but once a switch env is added it must handle break/return/throw.
- GC reachability: block envs reachable from `Frame.env`/`Frame.parents` are marked; unreachable ones are swept. Leaked envs (due to missing ExitBlock) artificially extend lifetime, distorting memory profiles but not correctness of values.

## 5. Test coverage added (Agent D)

- `dev/bang-runtime/tests/local/catch_scope_basic.js`
- `dev/bang-runtime/tests/local/catch_shadowing.js`
- `dev/bang-runtime/tests/local/catch_optional.js`
- `dev/bang-runtime/tests/local/switch_scope.js`
- `dev/bang-runtime/tests/local/switch_tdz.js`
- `dev/bang-runtime/tests/local/switch_break_env.js`
- `dev/bang-runtime/tests/local/early_error_duplicate_let.js`
- `dev/bang-runtime/tests/local/early_error_var_lexical.js`

## 6. Conclusion

Catch parameter scoping/shadowing and optional catch binding are implemented and verified. Switch lexical scoping (TDZ across cases) and abrupt-completion ExitBlock emission remain open items for a future implementation pass; early-error detection covers the top-level duplicate and var/lexical cases. No changes to `vm.rs`/`compiler.rs`/`gc.rs` beyond the catch-scope work already present; this audit is docs only except test files.
