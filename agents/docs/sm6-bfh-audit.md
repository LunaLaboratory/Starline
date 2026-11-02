# SM-6 BFH Audit: Block-level FunctionDeclaration Hoisting

Scope: read-only audit of Bang! runtime BFH integration.
Target: `dev/bang-runtime/crates/bang-engine/src/{compiler.rs,vm.rs}`.
No engine source changes made.

## 1. How BFH currently works

Entry point: `compiler.rs` `compile_stmt`, branch `Stmt::Block { body, scoped }` when `*scoped == true`.

Sequence emitted at block entry:

1. `Op::EnterBlock` — pushes a new block environment (`is_block = true`) whose parent is the current environment.
2. BFH loop over direct `Stmt::Function` items in `body`:
   - `compile_function_body(fbody)` to compile the function.
   - `Op::MakeFunction { name, params, code, is_generator, is_arrow, is_strict }`.
   - `Op::DeclareVar { name }` — creates a `var` binding initialized to `undefined` in the **nearest non-block** (enclosing function/global) environment, if no binding exists.
   - `Op::StoreVar(name)` — resolves the binding and stores the function value into it.
3. `collect_lexical_decls` for `let`/`const`/`class` declarations in the block.
4. Normal statement compilation, with direct `Stmt::Function` items skipped (already hoisted).

`DeclareVar` walks up block environments before creating the binding, so BFH always targets the enclosing function/global variable environment, never the block environment itself. `StoreVar` resolves through `set_mutable_binding`, which searches up the environment chain from the current block.

Net effect today: at block entry, every direct block-level function declaration is turned into a function object and stored into an enclosing-scope `var` binding. There is **no separate block-scoped binding** created for the function name.

## 2. Strict mode handling

**Not handled correctly.**

- `compile_stmt` has no notion of the enclosing strictness; the BFH loop runs for every scoped block regardless of strict mode.
- `DeclareVar` runs unconditionally, creating an enclosing-scope `var` binding even when the enclosing code is strict.
- `StoreVar` also runs unconditionally.

Spec (strict mode): a `FunctionDeclaration` directly inside a block is block-scoped (lexical) only. There must be no binding in the enclosing function/global scope, and no hoisting out of the block.

Observed behavior: a strict-mode block function is still visible outside its block (verified by running a `"use strict"` test program; the name resolves after the block exits). This violates strict-mode block scoping.

Root cause: BFH lacks a strictness gate. The compiler cannot currently distinguish strict vs. sloppy enclosing context at block compilation time (strictness is tracked per function in `Stmt::Function.is_strict` and at runtime via `Frame.is_strict`, but not threaded into `compile_stmt`).

## 3. Sloppy mode handling

**Partially implemented; does not match Annex B.**

Current BFH in sloppy mode:

- Creates an enclosing-scope `var` binding at block entry (`DeclareVar`).
- Stores the function into that binding immediately at block entry (`StoreVar`).
- Does not create a block-scoped binding.
- Does not defer synchronization to the declaration's evaluation position.

Annex B.3.3 requires the "let AND var" duality:

- A block-scoped (lexical) binding is created for the function name, initialized to the function at block entry.
- An enclosing-scope `var` binding is created, initialized to `undefined` (var semantics).
- At the point where the declaration is evaluated, synchronize: enclosing `var` binding = block binding.
- Closures inside the block capture the block binding; closures outside capture the var binding, which stays `undefined` until the sync point.

Current implementation collapses both halves into a single enclosing `var` binding initialized to the function at block entry. Consequences:

- There is no independent block binding, so the "inside vs. outside closure" distinction does not exist.
- The var binding becomes the function immediately, instead of `undefined` until the declaration point.
- The sync-point semantics (and the associated temporal behavior shown in the Annex B example) are absent.

## 4. Existing tests for BFH

- No dedicated local test file exercises block-level function declarations. Searched `dev/bang-runtime/tests/local/*.js`; only `closure_nested_capture.js` contains a (non-block) function declaration inside a function body.
- No test references Annex B block function hoisting by name; `CHANGELOG.md` has no BFH entry.
- The BFH code itself was introduced by commit `4144c01d feat: Block-level FunctionDeclaration Hoisting (EnterBlock + MakeFunction at block entry)` and later adjusted (current version adds `DeclareVar`, `is_strict` field on `MakeFunction`, and the skip guard).
- Test262 coverage for block-level function declarations is not present in the local test set; the repository's test262 log does not reference BFH specifically.

## 5. Gap summary vs. Annex B spec

| Aspect | Current BFH | Annex B (sloppy) | Strict mode |
|---|---|---|---|
| Block-scoped binding | none | yes (lexical) | yes (lexical) |
| Enclosing var binding | created at block entry | created, init `undefined` | none |
| Init value of var binding | function (immediate) | `undefined` | n/a |
| Sync at declaration point | none (already function) | yes: outer = inner | n/a |
| Inside/outside closure split | no (single binding) | yes | n/a |
| Strict-mode gating | none (always hoists) | n/a (sloppy only) | must not hoist |
| Case/default clause coverage | not handled | yes | block-scoped only |
| Statement-position decls (`if`/`while`/`for`) | not BFH-handled | web-compat allowed | SyntaxError |

Additional gaps:

- `is_strict` on the hoisted function is taken from `Stmt::Function.is_strict` (the function's own strictness), not from the enclosing context. The BFH loop does not gate on enclosing strictness.
- No check for name collisions with lexical declarations in the enclosing scope (Annex B skips creating the var binding when the name is already a lexical binding there).
- Switch `case`/`default` clause bodies are not covered by BFH.
- No tests assert either the strict block-only behavior or the sloppy dual-binding behavior.

## 6. Conclusion

Current BFH implements only an immediate enclosing-scope `var` hoist for direct block-level function declarations. It does not implement the block-scoped half, does not defer initialization/synchronization, and is not gated on strict mode. Both strict and sloppy modes currently behave like sloppy var hoisting. Bringing the implementation to spec requires: strictness-aware codegen/runtime gating, a separate block-scoped binding, var binding initialized to `undefined`, and a sync assignment at the declaration site.
