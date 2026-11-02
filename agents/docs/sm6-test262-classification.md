# Test262 Annex B Block-Level Function Declaration Classification (Agent D)

Scope: classification of Test262 cases covering block-level function declarations
and Annex B (B.3.3) legacy hoisting. No engine source (`vm.rs`/`compiler.rs`/
`gc.rs`/`parser.rs`) was modified. Boundary tests added under
`dev/bang-runtime/tests/local/annex_b_*.js`.

## 1. Background

Annex B (B.3.3) permits `FunctionDeclaration` in statement positions (inside
blocks, `if`, `while`, `for`, etc.) only for non-strict (sloppy) code, with
legacy hoisting of the function binding to the enclosing function/global scope.
In strict mode Annex B does not apply, so such placements are either
`SyntaxError` (parse-time, when the engine enforces Annex B gating) or, in the
current Bang implementation, block-scoped and not hoisted to the enclosing scope.

## 2. Classification

### A. Strict mode (`"use strict"`)

- Expected (spec): function declarations in blocks are not Annex B; treated as
  block-scoped bindings (let-like), not hoisted to the enclosing function/global
  scope. Access outside the declaring block is a `ReferenceError`.
- Current Bang behavior: block-scoped within the declaring block; the binding
  leaks as `function` after the block exits in some cases (implementation limit).
- Representative Test262 areas: `test/language/statements/block/*`,
  `test/language/statements/if/*` with `onlyStrict`/strict directives and
  `function-declarations` in statement positions.
- Boundary test: `annex_b_strict_block_fn.js` (strict, block-scoped).

### B. Sloppy mode (non-strict)

- Expected (spec, Annex B): block-level function declarations are hoisted to the
  enclosing function/global scope as a `var` binding, so the function is
  callable before the block executes.
- Current Bang behavior: the binding is `undefined` before the block runs and
  becomes `function` after the block executes (partial Annex B; not fully
  hoisted to enclosing scope ahead of execution).
- Representative Test262 areas: `test/language/statements/block/*`,
  `test/language/statements/if/*` sloppy variants, Annex B web-compat tests.
- Boundary test: `annex_b_sloppy_block_fn.js` (sloppy, hoisted-to-enclosing
  approximation).

### C. Nested blocks with same-named functions

- Expected (spec): each block creates its own binding; inner declarations shadow
  the outer one within their block; after both blocks the enclosing binding
  reflects the last executed declaration.
- Current Bang behavior: each block's function is independently callable inside
  its block; the enclosing scope retains a `function` binding after execution.
- Boundary test: `annex_b_nested_blocks.js`.

### D. if/else block functions

- Expected (spec, Annex B in sloppy mode): only the branch that executes
  defines the hoisted function; the other branch's declaration is not evaluated.
- Current Bang behavior: the taken branch's function is callable after the
  statement; output follows the branch.
- Boundary test: `annex_b_if_else.js`.

## 3. Boundary tests

| File | Mode | Purpose |
|------|------|---------|
| `annex_b_strict_block_fn.js` | strict | block-scoped function in explicit block |
| `annex_b_sloppy_block_fn.js` | sloppy | block fn hoisting approximation |
| `annex_b_nested_blocks.js` | sloppy | nested blocks, same-named functions |
| `annex_b_if_else.js` | sloppy | if/else block functions |

## 4. Notes

- All four tests pass under the current engine via `run_file` / `spec.sh`.
- Full Annex B hoisting (sloppy hoist to enclosing scope before execution) and
  strict-mode parse-time `SyntaxError` gating are NOT yet implemented; these
  tests document current behavior as a regression baseline.