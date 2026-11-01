# Strict Mode Early Errors — SM-3 Research

Scope: research document only. No engine source changes. Target runtime: Bang! (`dev/bang-runtime`), ES2022-ish. This document catalogs ECMAScript strict-mode early errors and classifies them as parse-time / compile-time / runtime for planning SM-3 (strict mode).

## 1. Definitions

- **Early error**: a `SyntaxError` (or in a few cases `ReferenceError`/`TypeError`) that is detected before execution begins, while parsing/compiling source text. Engines report these at load/compile time; the code never runs.
- **Parse-time**: detected purely from source text / grammar, before an AST is fully validated. Usually thrown by the parser.
- **Compile-time**: detected during semantic analysis / bytecode generation, after AST construction (e.g. duplicate bindings, scope validation). Still before execution; reported as `SyntaxError`.
- **Runtime**: not an early error. Thrown while executing, only in strict mode (e.g. `ReferenceError` on undeclared assignment).
- **Strictness**: determined by a leading `"use strict"` directive in a script/function body, plus function-level inheritance rules. The Bang engine currently has no strictness tracking (see `agents/docs/strict-sloppy-audit.md`), so all items below are currently unenforced.

## 2. Summary table

| # | Construct | Strict-mode behavior | Stage |
|---|-----------|----------------------|-------|
| 1 | Duplicate formal parameter names | `SyntaxError` | compile-time (name-set validation) |
| 2 | `with` statement | `SyntaxError` | parse-time |
| 3 | Legacy octal literals / octal escape sequences | `SyntaxError` | parse-time (lexical) |
| 4 | Assignment to undeclared identifier | `ReferenceError` at runtime (not early) | runtime |
| 5 | Duplicate property names in object literal | ES5 strict: `SyntaxError`; ES2015+: allowed (data props) | parse/compile-time (ES5 only) |
| 6 | `eval`/`arguments` as binding names; assignment/increment | `SyntaxError` | compile-time (scope validation) |
| 7 | `delete` on unqualified identifier | `SyntaxError` | parse-time |
| 8 | Function declarations in statement positions (Annex B) | `SyntaxError` in strict (Annex B is sloppy-only) | parse-time |
| (extra) | Strict-mode reserved words as identifiers | `SyntaxError` | parse-time |
| (extra) | `delete` of non-configurable property | `TypeError` at runtime | runtime |

## 3. Detailed findings

### 3.1 Duplicate parameter names in strict functions

- Spec: FormalParameters static semantics. In strict mode, if a function has duplicate formal parameter names, it is an early `SyntaxError`.
- Sloppy mode: duplicates are permitted (later binding shadows earlier; for non-default-parameter functions, `arguments` aliases them). ES2015+ adds restrictions even in sloppy mode when default/rest/destructuring parameters are present.
- Example:
  ```js
  function f(a, a) { "use strict"; }   // SyntaxError
  ```
- Classification: **compile-time** in practice (name-set collection during function compilation). Could also be flagged in the parser. Bang already performs duplicate lexical-name checks in the compiler (`collect_all_lexical_names`, `collect_var_decl_names`), so this fits the existing compile-time error path.
- Notes: also applies to arrow functions and method definitions when strict.

### 3.2 `with` statement in strict mode

- Spec: `WithStatement` is forbidden in strict mode code; early `SyntaxError`.
- Example:
  ```js
  "use strict";
  with (o) { x = 1; }   // SyntaxError
  ```
- Classification: **parse-time** (grammar/static semantic on statement kind). Easy to reject in the parser once a strict flag is known.

### 3.3 Octal literals in strict mode

- Spec: legacy octal integer literals (`012`) and octal escape sequences (`\12`, `\0`) in string/template literals are forbidden in strict mode; early `SyntaxError`.
- Note: `0o12` (ES6 octal) is always allowed. Leading-zero decimals like `08` are a separate lexical ambiguity; strict mode does not make `08` an error by itself, but engines may parse leading-zero forms as legacy octal only when all digits are 0-7.
- Example:
  ```js
  "use strict";
  var x = 010;          // SyntaxError
  var s = "\100";       // SyntaxError (octal escape)
  ```
- Classification: **parse-time** (lexical analysis). The lexer must know strictness or conservatively reject and let the parser decide; Bang's lexer should carry a strict-mode flag or the parser should re-scan.

### 3.4 Assignment to undeclared variables (strict)

- Spec: in strict mode, assignment to an unresolvable reference throws a runtime `ReferenceError`; in sloppy mode a global binding is created.
- This is **not** an early error. It cannot be detected statically because resolution depends on runtime scope chain / `with` / `eval`.
- Example:
  ```js
  "use strict";
  x = 1;   // ReferenceError at runtime (no throw at load)
  ```
- Classification: **runtime**. VM responsibility: when storing to an identifier that does not resolve in any environment, throw `ReferenceError` instead of creating a global.

### 3.5 Duplicate property names in object literals (older strict)

- Spec history: ES5 strict mode made duplicate data-property names in object literals an early `SyntaxError`. ES2015 removed this restriction; duplicate data properties are allowed (last wins) in both modes. ES2015 still has special rules for `__proto__` and accessor/data mixing:
  - Duplicate `__proto__` properties: only the first is used (not an error in most engines; spec has special handling).
  - Mixing a data property and an accessor with the same name, or duplicate getters/setters, is a `SyntaxError` in general (not strict-specific).
- Example (ES5 strict only):
  ```js
  "use strict";
  var o = { p: 1, p: 2 };   // SyntaxError in ES5 strict; OK in ES2015+
  ```
- Classification: **parse/compile-time** but only relevant if targeting ES5 semantics. For Bang's ES2022 target this item is largely moot except for accessor/getter/setter duplicate checks, which are general early errors.

### 3.6 `eval` / `arguments` as binding names in strict

- Spec: in strict mode, `eval` and `arguments` cannot be used as binding identifiers: variable declarations, function declarations/expressions names, formal parameters, catch clause parameters, import bindings, etc. Also increment/decrement and assignment to them may be restricted.
- Examples:
  ```js
  "use strict";
  var eval = 1;          // SyntaxError
  function arguments() {} // SyntaxError
  try {} catch (eval) {} // SyntaxError
  function f(eval) {}    // SyntaxError
  eval = 1;              // SyntaxError (in many engines; spec early error for assignment to eval/arguments in strict)
  eval++;                // SyntaxError
  ```
- Classification: **compile-time** (scope/binding validation). Bang's compiler already validates duplicate names; extend to reject these reserved binding names when strict.

### 3.7 `delete` on unqualified identifiers

- Spec: `delete IdentifierReference` is an early `SyntaxError` in strict mode. In sloppy mode it is allowed and returns `false` (or throws in some host contexts).
- Note: `delete obj.prop` is allowed; runtime may throw `TypeError` if the property is non-configurable and mode is strict (sloppy returns `false`).
- Example:
  ```js
  "use strict";
  var x;
  delete x;   // SyntaxError
  delete (x); // may avoid the static check in some engines? Treat `delete` on any IdentifierReference as error.
  ```
- Classification: **parse-time** (operator/operand shape). Parser can detect `Delete` operator applied to an identifier reference.

### 3.8 Function declarations in blocks (Annex B vs strict)

- Spec: Annex B (B.3.3) permits function declarations in statement positions (e.g. inside `if`, `while`, `for`) only for non-strict code, with legacy hoisting to the enclosing function/global scope. In strict mode Annex B does not apply, so such placements are `SyntaxError`.
- Function declarations directly inside a block statement list are allowed in both modes, but in strict mode they are block-scoped (lexical) rather than hoisted out of the block.
- Example:
  ```js
  "use strict";
  if (true) { function f() {} }   // SyntaxError (statement position)
  // but:
  { function g() {} }              // allowed, block-scoped
  ```
- Classification: **parse-time** (grammar allows FunctionDeclaration as Statement only via Annex B productions). Bang must not apply Annex B hoisting in strict mode.

### 3.9 (Extra) Strict-mode reserved words as identifiers

- ES5 strict mode reserves: `implements`, `interface`, `let`, `package`, `private`, `protected`, `public`, `static`, `yield`. Using them as identifiers/bindings in strict mode is a `SyntaxError`.
- ES2015+ makes `let`/`yield` contextually reserved in specific contexts; `await` is reserved in modules/async. These are mostly parse-time.
- Classification: **parse-time**.

### 3.10 (Extra) Runtime strict-mode errors (not early)

Included for completeness; not early errors but commonly confused:

- `this` is `undefined` in non-method function calls (strict) vs global object (sloppy): runtime binding, not an error.
- Assignment to read-only / non-writable / non-extensible properties: `TypeError` at runtime in strict; silent in sloppy.
- `delete` of a non-configurable property: `TypeError` at runtime in strict; returns `false` in sloppy.
- Accessing `caller`/`arguments` on strict functions: `TypeError` at runtime.
- `arguments` does not alias parameters in strict: semantic difference, not an error.

## 4. Implementation notes for Bang (planning only)

- Add a `strict: bool` to AST `Function`/program and propagate per lexical rules (inner functions inherit strictness from enclosing function; global strictness from directive).
- Parser: detect leading `"use strict"` expression statement; set flag.
- Parse-time checks (lexer/parser): octal literals/escapes, `with`, statement-position function declarations, reserved words, `delete` on identifier.
- Compile-time checks (compiler): duplicate formal params, `eval`/`arguments` binding names, duplicate property names where still applicable.
- Runtime checks (VM): undeclared assignment, readonly/non-configurable delete and assignment, `this` binding, caller/arguments access.
- No source changes made in this research task.

## 5. References

- ECMAScript Language Specification (ECMA-262), Strict Mode Code sections and Annex B.
- `agents/docs/strict-sloppy-audit.md` (Bang engine audit: no strict mode currently).
- `dev/bang-runtime/ES2022.md` (strict mode unchecked).
