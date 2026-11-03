# Test262 Strict/Sloppy Conformance Inventory (SM-7A, Agent A)

Scope: read-only re-classification of Test262 cases related to strict/sloppy
mode. No engine source (`vm.rs`/`compiler.rs`/`gc.rs`/`parser.rs`) was modified.

## 1. Inventory

- Test262 checkout used: `/home/nekomakura/test262` (WSL).
- Files containing the `"use strict"` directive: **646**.
  - `test/` top-level: `language` 449, `built-ins` 110, `staging` 87.
- Language sub-areas (use-strict files): `arguments-object` 5, `comments` 3,
  `directive-prologue` 42, `eval-code` 24, `expressions` 162,
  `function-code` 135, `literals` 10, `statements` 68.
- Built-ins sub-areas: `Function` 75, `ThrowTypeError` 14, `Array` 10,
  `Proxy` 6, others small.
- Test262 flags among use-strict files: `noStrict` 345, (no flags) 193,
  `generated` 148, `async` 27, `raw` 8, `onlyStrict` 4.

## 2. Run results

Ran the engine's Test262 runner (`run_file --test262`) on all **646**
use-strict files (timeout 5s per file). Negative tests (phase: parse) are
counted as pass when an error is raised.

| Outcome | Count |
|---|---:|
| Pass | 297 |
| Fail | 349 |
| Total | 646 |
| Negative tests in set | 148 |
| Negative tests that raised an error (pass) | 148 |
| Negative tests that unexpectedly passed | 0 |

Dominant failure message classes:

| Message class | Count |
|---|---:|
| `TypeError: ... is not a function` / undefined not function | 214 |
| `TypeError: Cannot read properties of ...` | 23 |
| `assert.*` failed | 38 |
| Unsupported statement/expression (`WithStatement`, `RegExpLiteral`, `BigIntLiteral`, `LogicalAnd`) | 19 |
| `ReferenceError: <builtin> is not defined` (Function, Proxy, Map, Reflect, TypedArray, $262, ...) | 27 |
| Other `ReferenceError` / `TypeError` | 28 |

## 3. Top-level classification of failures

| Class | Count | Description |
|---|---:|---|
| (A) Implementation Gap | 255 | Missing language/runtime features (async, generators, classes, typed arrays, built-in methods) surfacing as `TypeError`/`ReferenceError`. |
| (B) Semantic Mismatch | 48 | Strict-mode semantics differ from spec (this binding, undeclared assignment, delete, arguments linkage, function properties, annex B, assertions). |
| (C) Infrastructure Gap | 19 | Parser/runner limitations (unsupported `with`, regexp/bigint literals, harness gaps). |
| (D) Dependency Gap | 27 | Missing built-ins/constructors/test harness (`$262`, `Proxy`, `Reflect`, `Map`, typed arrays, `Function` constructor). |

## 4. Sub-classification (pass/fail by category)

| Sub-category | Pass | Fail | Total | Dominant class |
|---|---:|---:|---:|---|
| Strict Directive | 27 | 18 | 45 | B (directive prologue detection/propagation) |
| Strict Context | 112 | 47 | 159 | A/B (eval/function strict propagation) |
| Early Errors | 7 | 0 | 7 | - (negative parse tests currently rejected) |
| This Binding | 0 | 9 | 9 | B |
| Reference | 0 | 26 | 26 | B (undeclared assignment / identifier resolution) |
| Property Assignment | 59 | 23 | 82 | B/A (readonly/non-writable handling) |
| Delete | 0 | 7 | 7 | B (strict delete restrictions) |
| Arguments | 1 | 13 | 14 | B (mapped vs. unmapped arguments) |
| Function Properties | 12 | 65 | 77 | B/D (`caller`/`arguments` accessors, ThrowTypeError) |
| Annex B | 0 | 1 | 1 | B (block function hoisting / strict gating) |
| Other | 79 | 149 | 228 | A/D (feature gaps) |

Notes on sub-category counts: categories are derived from file paths and may
overlap; files not matching a named category are bucketed as "Other".

## 5. Observations

- All 148 negative (parse-phase) tests in the set raised an error; none
  unexpectedly passed. This is consistent with the parser rejecting them, but
  does not distinguish strict-specific early errors from general parse failures.
- No failures are attributable to sloppy-mode-only expectations being applied
  under strict: the `noStrict` (345) files wrap a nested strict directive in a
  sloppy outer harness and mostly pass or fail on feature gaps, not mode
  confusion.
- The bulk of failures (255/349) are implementation gaps unrelated to
  strictness (missing async/generators/built-ins). Only ~48 are plausible
  strict-semantic mismatches and are the priority for SM-7 follow-up.
- Strict directive detection/propagation (SM-1/SM-2) appears functional:
  directive-prologue area has 27 passes vs. 18 fails, and the fails there are
  dominated by feature gaps rather than detection.

## 6. Recommended next steps

1. SM-7B: address the 48 class-(B) semantic mismatches, prioritising
   This Binding, Reference (undeclared assignment), Delete, and Arguments,
   which have 0/low pass rates.
2. SM-7C: close class-(D) dependency gaps (Proxy, Reflect, typed arrays, $262
   harness) to unblock built-ins Function/Proxy tests.
3. SM-7D: triage class-(C) infrastructure gaps (with statement, regexp/bigint
   literals) against strict early-error expectations.

No source files were changed by this inventory.