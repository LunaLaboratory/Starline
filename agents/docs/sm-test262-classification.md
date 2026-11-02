# Test262 Strict Mode Classification (Agent C)

Scope: read-only classification of Test262 cases that use the `"use strict"` directive.
No engine source (`vm.rs`/`compiler.rs`/`gc.rs`/`parser.rs`) was modified.

## 1. Inventory

- Test262 checkout used: `/home/nekomakura/test262` (WSL).
- Files containing `"use strict"` directive: **646**.
  - `test/` top-level: `language` 449, `built-ins` 110, `staging` 87.
- Language sub-areas (use-strict files):
  - `arguments-object` 5, `comments` 3, `directive-prologue` 42,
    `eval-code` 24, `expressions` 162, `function-code` 135,
    `literals` 10, `statements` 68.
- Built-ins sub-areas: `Function` 75, `ThrowTypeError` 14, `Array` 10,
  `Proxy` 6, others small.
- Test262 flags among use-strict files: `noStrict` 345, (no flags) 193,
  `generated` 148, `async` 27, `raw` 8, `onlyStrict` 4.

## 2. Sample run

Ran the engine's Test262 runner (`run_file --test262`) on a sample of **415**
use-strict files drawn from:

- `language/statements`, `language/expressions`, `language/eval-code`
- `language/directive-prologue`
- `language/function-code` (first 30)
- `built-ins/Function`, `built-ins/ThrowTypeError`

Result summary:

| Outcome | Count |
|---|---:|
| Pass (rc=0, non-negative) | 41 |
| Fail (rc≠0, non-negative) | 238 |
| Negative tests (phase: parse) | 136 |
| of which raised an error (rc≠0) | 136 |
| of which unexpectedly passed (rc=0) | 0 |

Dominant failure messages in the sample:

| Message class | Count |
|---|---:|
| `TypeError` | 174 |
| `ReferenceError` | 148 |
| Unsupported statement: `WithStatement` | 21 |
| `assert.*` failed | 14 |
| "This statement should not be evaluated." (negative not triggered) | 5 |

Notes:
- Many `TypeError`/`ReferenceError` failures are secondary to missing features
  (e.g. `$262`, `Function` constructor, generators) rather than strict-mode
  semantics alone; the sample is not a clean strict-mode-only signal.
- `with` statements are explicitly unsupported by the parser, which is consistent
  with strict mode treating `with` as an early `SyntaxError`.

## 3. Classification of failures

### A. Parse-time early errors (static `SyntaxError`)

Tests that must be rejected while parsing because the code is in strict mode.
These are `negative: phase: parse, type: SyntaxError`.

Representative triggers (all present in Test262):

- Directive detection / prologue handling (`directive-prologue/*`): 42 use-strict files;
  e.g. `"use strict"` must be recognized only when it is the leading expression
  statement of a function/global body, and must propagate strictness to nested
  functions.
- `with` statement: strict mode forbids `with` (`statements/with/*`).
- Octal literals / octal escape sequences: strict mode forbids them
  (`literals/string/*`).
- Duplicate formal parameters: strict mode is `SyntaxError`
  (`function-code/*`, `statements/function/*`).
- Duplicate property names in object literals (legacy; strict in older profiles):
  `expressions/object/*`.
- Assignment to `eval`/`arguments`, and `eval`/`arguments` as identifiers in
  certain positions (`identifiers/*`, `expressions/*`).
- `implements`/`interface`/`let`/`package`/`private`/`protected`/`public`/`static`/
  `yield` used as identifiers in strict mode (`future-reserved-words/*`).

Current engine status: SM-1/SM-2 (detection + propagation of `is_strict`) are
implemented, but the early-error checks above are **not** enforced; many of these
tests currently parse successfully or fail later at runtime.

### B. Runtime strict semantics

Tests that parse successfully but must throw at runtime under strict mode:

- Assignment to an undeclared identifier: sloppy creates a global, strict throws
  `ReferenceError` (`identifier-resolution/*`, `expressions/assignment/*`).
- `delete` of an unqualified identifier or a non-configurable property: strict
  throws `TypeError`/`SyntaxError` (`expressions/delete/*` if present,
  `expressions/unary/*`).
- Reads/writes of read-only / non-writable / non-extensible properties:
  strict throws `TypeError` (`built-ins/*`, property tests).
- `this` is `undefined` in non-method calls under strict mode (vs. global object
  in sloppy) (`function-code/*`, `this/*`).
- `arguments` object is not aliased to formal parameters in strict mode
  (`arguments-object/*`).
- Access to `caller`/`arguments` on strict functions throws `TypeError`
  (`built-ins/Function/*`, `built-ins/ThrowTypeError/*`).
- `eval` in strict mode creates its own lexical scope (direct/indirect eval)
  (`eval-code/*`).

Current engine status: the `is_strict` flag is stored on `FuncData`/`Frame` and
propagated, but the VM gates (TypeError/ReferenceError on the above) are **not**
implemented; sloppy behavior remains the default.

### C. Sloppy-only behavior (not applicable / must not apply under strict)

Tests that are only meaningful in sloppy mode, or that verify the absence of
strict-mode restrictions:

- Files flagged `noStrict` (345 of the 646 use-strict files contain a nested
  strict directive while the outer test harness runs sloppy): these exercise the
  boundary where only the nested function is strict.
- Tests under `staging/sm/*` and `language/*` that assert sloppy-mode-only
  outcomes (e.g. silent no-op on readonly assignment, global creation on
  undeclared assignment, `this` === global object).
- `onlyStrict` (4 files) are the inverse: they assert strict-only behavior and
  are expected to fail until section B is implemented.

## 4. Mapping to current implementation (SM-1/SM-2)

Already done (commit `736feffb`):
- AST `is_strict` on `Function`/arrow function nodes.
- Parser `detect_strict` / `detect_strict_program`.
- Compiler threads `is_strict` through `MakeFunction`.
- VM stores `is_strict` on `FuncData`/`Frame` and propagates it when creating
  closures (`is_strict || frame.is_strict`).
- Class methods default to strict (`is_strict: true`), matching spec.

Not yet done (future SM-3+):
- Early-error enforcement (section A).
- Runtime strict gates (section B).
- `this` binding selection based on strictness.
- `arguments` aliasing / `caller`/`arguments` access restrictions.

## 5. Conclusion

Of the 646 Test262 files that use `"use strict"`, the current engine (SM-1/SM-2)
can detect and propagate strictness but does not enforce any strict-mode
semantics. Therefore:

- Parse-time early-error tests (136 in the sample, ~42 directive-prologue +
  syntax tests) cannot be expected to fail at parse time yet.
- Runtime strict-semantic tests (section B) currently run with sloppy behavior
  and fail or pass incorrectly.
- Sloppy-only tests (section C) are the ones most likely to pass today.

Recommended next work: implement SM-3 early errors, then SM-4 runtime gates,
using the classification above as the test matrix.
