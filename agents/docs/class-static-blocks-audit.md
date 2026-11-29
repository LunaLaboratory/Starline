# Starail: class static blocks / private static audit

Date: 2026/11/29. Agent: [suzuka](agents/list/suzuka.md).
Worktree: `class-static-blocks` (branch from `fix/function-hoisting` @ 0ff2a43c).
Scope: `dev/bang-runtime/crates/starail-engine/`.

## Already implemented (verified)

- static blocks: source order with static fields, `this = C`, abrupt throw propagation,
  `super` in static block/arrow, lexical `let`/`const`/`var` scoped to the block.
- private static: fields/methods/accessors, `#x in obj`, brand checks, GC survival,
  instance/static different names, instance+static same name early error.
- early errors (`return` inside a static block) come from oxc and are already rejected.

## Bugs found and fixed

1. **Nested class clobbers the outer ctor scratch slot.**
   The compiler used a single hard-coded `__bang_class_ctor` variable for every class.
   A nested class with fields/methods inside a static block overwrote it, so the outer
   class declaration was initialized with the *inner* constructor.
   Fix: allocate a unique `%ctorN` scratch variable per class (and `DeclareVar` it so
   strict method frames can store into it).

2. **Class name unavailable inside static elements / wrong TDZ after failure.**
   The declaration binding was initialized only after all static elements, so
   `class C { static { this.self = C; } }` threw `ReferenceError`. Initializing the
   declaration binding early, however, breaks the spec-mandated TDZ after an abrupt
   static-block throw.
   Fix: new `ClassScopeEnter`/`ClassScopeExit` ops push a real class-scope environment
   binding the class name to the constructor before static elements are evaluated;
   the outer declaration binding is still initialized at the end. The fresh env links
   to its parent, and binding resolution now walks captured/stacked parents innermost
   first, so local declarations correctly shadow the class name.

3. `ClassNameGuard` reset the class name to `None` on drop instead of restoring the
   previous value; fixed to restore (matters for nested class compilation).

4. Abrupt paths (throw in a static block / class evaluation) left the frame's env on
   the class-scope or `this` env. Exception handlers now snapshot and restore the env
   and parent stack on unwind, so TDZ after a failed class definition is preserved.

## Node comparison

Probes in `agents/temp/csb_probe*.js` were checked against Node v24:
nested-class ctor identity, class-name reads from static block/field, named class
expressions, derived classes, private-name shadowing (inner `#x` wins → TypeError),
TDZ after failed class evaluation. All now match.

## Tests added (`src/vm.rs`)

- `class_static_block_nested_class_keeps_outer_ctor`
- `class_static_block_can_reference_class_name`
- `class_expression_name_visible_in_static_block`
- `class_static_field_can_reference_class_name`
- `derived_class_static_elements_can_reference_class_name`
- `static_block_nested_class_private_name_shadowing`

## Known limits (not changed)

- Assignments to the class name inside a class body (`C = ...`) now hit the immutable
  class-scope binding and raise a TypeError; the error message may differ from V8.
- Non-static-block abrupt paths (e.g. `break`/`continue` out of a block) still rely on
  the pre-existing `ExitBlock` handling documented in `phase9a2-4-audit.md`.
