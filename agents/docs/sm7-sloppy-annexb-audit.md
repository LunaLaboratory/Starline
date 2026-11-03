# SM-7C Sloppy / Annex B Semantics Audit (Agent C)

Scope: read-only audit of Bang engine (`dev/bang-runtime`) sloppy-mode and
Annex B semantics. No engine source (`vm.rs`/`compiler.rs`/`gc.rs`/`parser.rs`)
was modified. Commit scope: docs only.

## 1. Sloppy `this` conversion (null/undefined -> global, primitive boxing)

Implementation sites:
- `vm.rs::do_call` / `do_call_with_this`: non-strict functions substitute
  `globalThis` for `null`/`undefined` `this`; strict functions keep `this`.
- Generator call path uses the same substitution.

Observed behavior:
- Sloppy direct calls and `.call`/`.apply` convert `null`/`undefined` to the
  global object.
- Primitive `this` values (number/string/boolean) are NOT boxed into wrapper
  objects; they remain primitives inside the function (`this` is not an object).

Spec comparison:
- `null`/`undefined` substitution matches ES2022 sloppy semantics.
- Primitive `this` boxing (ToObject) is missing. Code that does
  `function f(){ return this.valueOf(); }` on a primitive receiver will not
  behave like spec.

Verdict: PARTIAL. null/undefined substitution ok; primitive boxing missing.

## 2. Undeclared assignment creates global binding

Implementation sites:
- `vm.rs::set_mutable_binding`: when no binding is resolved and `strict` is
  false, creates a `Var` binding in the nearest non-block environment.

Observed behavior:
- Sloppy assignment to an undeclared identifier creates a binding instead of
  throwing.
- The binding is created in the nearest enclosing (non-block) function/global
  environment, not necessarily the global object.

Spec comparison:
- Sloppy assignment to an undeclared identifier in non-eval, non-`with` code
  creates a property on the global object.
- Bang creates an environment binding in the enclosing function scope when the
  assignment happens inside a function, so the value does not become a global
  property and is not visible outside that function. This diverges from spec
  and from Annex B/global expectations.

Verdict: PARTIAL. No throw (correct for sloppy), but binding placement is
function-scoped rather than global-object property.

## 3. Readonly property assignment no-op in sloppy

Implementation sites:
- `vm.rs::set_member` / `set_member_on_base`: accessor with no setter is a
  no-op in sloppy and throws `TypeError` in strict mode.
- Data properties are stored via `cell.insert` with no `[[Writable]]` tracking.

Observed behavior:
- Accessor-without-setter assignment: no-op in sloppy (matches spec).
- Plain data property assignment always succeeds, even for non-writable built-in
  or `Object.defineProperty(..., {writable:false})` properties.

Spec comparison:
- Accessor case matches.
- Data-property writability is not modeled, so readonly data assignment silently
  overwrites instead of being a no-op/throw. (Shared with SM-7B item 5.)

Verdict: PARTIAL. Accessor case ok; data-property writability not modeled.

## 4. Mapped arguments (arguments[i] <-> param)

Implementation sites:
- `vm.rs::bind_params`: stores `params` list on the env and an `arguments`
  array.
- `Op::StoreVar`: in sloppy mode, when storing a parameter name, syncs
  `arguments[idx]`.
- `set_member` (Obj branch, numeric key on an arguments-like array): in sloppy
  mode syncs the corresponding parameter binding when `idx < params.len()`.

Observed behavior:
- Simple (non-default, non-rest) parameters get mapped arguments:
  `arguments[0] = x` updates `a`, and `a = x` updates `arguments[0]`.
- Non-simple parameters (`a = 1`, rest, destructuring) are excluded via the
  `params.iter().all(|p| !p.starts_with("__bang_arg"))` guard, so no mapping.
- Strict functions skip both sync directions.

Spec comparison:
- Mapping for simple parameters matches spec.
- Gaps:
  - The arguments object is a plain array; spec's sloppy arguments object also
    exposes `callee` (and length). `callee` is not modeled.
  - Deleting an arguments index or adding own properties beyond length is not
    modeled.
  - Rest/destructuring exclusion is heuristic (name prefix) rather than a
    proper simple-parameter classification, but behaves correctly for current
    codegen.

Verdict: PASS for core mapping; `callee`/advanced arguments-object semantics
not modeled (pre-existing).

## 5. Sloppy delete (returns false, no TypeError)

Implementation sites:
- `Op::DeleteVar`: existing binding returns `false` in sloppy, `true` if absent;
  strict throws `SyntaxError`.
- `vm.rs::delete_member`: object property delete returns `false` for
  non-configurable (sloppy), throws `TypeError` (strict); array index set to
  undefined and returns `true`.

Observed behavior:
- Unqualified identifier delete: sloppy returns `false` for existing binding,
  `true` otherwise, no throw. Matches observable result.
- Object property delete on non-configurable: returns `false` in sloppy. Matches.
- `Value::Func` is not handled by `delete_member` and falls through to
  `_ => Ok(true)`, so deleting a property from a function object incorrectly
  reports success without removing from `func_props`/`func_accessors`.

Spec comparison:
- Variable delete and object delete match for the common case.
- Function-object property delete is incorrect (shared with SM-7B item 6).
- Prototype-chain and inherited-accessor delete are not fully handled.

Verdict: PARTIAL. Common cases ok; function-object and prototype gaps.

## 6. Annex B Block FunctionDeclaration

Implementation sites:
- `compiler.rs::compile_stmt` `Stmt::Block { body, scoped }` with `scoped == true`.
- `compiler.rs` BFH loop emits `EnterBlock`, `MakeFunction`, `DeclareVar`,
  `StoreVar` at block entry.
- Strictness is available at runtime via `Frame.is_strict` but is not threaded
  into block compilation.

Observed behavior (strict mode):
- BFH runs for every scoped block regardless of strictness.
- A strict-mode block function is still stored into an enclosing-scope `var`
  binding and remains visible after the block exits.
- This violates strict-mode block scoping (function must be block-scoped only).

Observed behavior (sloppy mode):
- Creates an enclosing-scope `var` binding at block entry and initializes it to
  the function immediately.
- Does not create a separate block-scoped binding.
- Does not defer synchronization to the declaration's evaluation position.
- Inside/outside closure distinction does not exist.

Spec comparison:
- Strict: block-level function declaration is block-scoped lexical binding only;
  no enclosing `var` binding and no hoisting. Current implementation hoists
  unconditionally -> FAIL.
- Sloppy (Annex B.3.3): requires dual binding:
  - block-scoped (lexical) binding initialized to the function at block entry;
  - enclosing-scope `var` binding initialized to `undefined`;
  - synchronization at the declaration's evaluation point (`outer = inner`);
  - inside closures capture block binding, outside closures capture var binding.
  Current implementation collapses both into a single var binding initialized to
  the function -> PARTIAL/FAIL.
- Additional gaps: switch case/default bodies not covered; no collision check
  with enclosing lexical bindings; statement-position declarations in
  `if`/`while`/`for` not handled.

Verdict: Strict mode FAIL; sloppy mode PARTIAL (immediate var hoist only).

## 7. `with` statement

Implementation sites:
- `ast.rs::Stmt` has no `With` variant.
- `parser.rs` / `compiler.rs` have no `with` handling.

Observed behavior:
- `with` is not implemented at all; source using it fails to parse.

Spec comparison:
- Annex B / sloppy `with (obj) stmt` requires a dynamic scope object on the
  scope chain, affecting identifier resolution, undeclared assignment, and
  `delete`.
- Not implemented. Low priority for Test262 unless `with` tests are targeted.

Verdict: NOT IMPLEMENTED.

## 8. `eval` semantics (direct / indirect)

Implementation sites:
- `compiler.rs`: `is_direct_eval = matches!(other, Expr::Identifier(n) if n == "eval")`
  emits `Op::EvalDirectHint`.
- `vm.rs`: direct eval splices compiled ops into the current frame at the
  current ip; indirect eval (`eval_indirect`) runs in a fresh frame on
  `globals` with strictness from `detect_strict_program`.

Observed behavior:
- Direct eval executes in the current frame/environment and can affect local
  bindings (variable creation).
- Indirect eval executes against the global environment.
- `EvalDirectHint` distinguishes the two at call time.

Spec comparison:
- Basic direct/indirect distinction is implemented.
- Gaps:
  - Direct eval strictness: the spliced code inherits the current frame's
    strictness; a direct eval whose source has a `"use strict"` directive should
    run in strict mode regardless of the enclosing function. The directive is
    parsed but the frame's `is_strict` is not toggled for the spliced code.
  - Direct eval in strict mode should create a new declarative environment for
    `var`/function declarations rather than mutating the caller's. Current
    splicing shares the caller frame/environment.
  - Indirect eval global strictness is detected; ok.
  - `eval` of non-string arguments is coerced via `to_js_string`, matching spec.
  - `new Function` / indirect eval function construction is not implemented.

Verdict: PARTIAL. Basic direct/indirect paths exist; strictness and environment
isolation gaps remain.

## Summary of gaps (priority order)

1. Annex B BFH strict-mode gating missing: strict block functions hoist to
   enclosing scope (SM-6 audit item).
2. Annex B BFH sloppy dual binding missing: no block-scoped binding, no
   `undefined` var init, no sync point.
3. Undeclared sloppy assignment creates function-scoped binding instead of a
   global property.
4. Sloppy primitive `this` boxing missing.
5. Readonly data-property writability not modeled (shared).
6. Function-object property delete reports success incorrectly (shared).
7. Direct eval strictness/environment isolation not fully modeled.
8. `with` statement not implemented.
9. Mapped arguments lacks `callee` and advanced arguments-object semantics.
10. Setter result propagation for `%ThrowTypeError%` (shared with SM-7B).

## Recommended follow-up

- Gate BFH on enclosing strictness; implement dual binding + sync for sloppy.
- Make sloppy undeclared assignment create a global property.
- Add primitive `this` boxing in sloppy call paths.
- Fix function-object delete in `delete_member`.
- Improve direct eval strictness and environment handling.
- Add unit tests for each item above (none currently tagged SM-7C).
