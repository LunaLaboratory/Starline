# Strict / Sloppy Mode Audit

Scope: read-only audit of `dev/bang-runtime/crates/bang-engine/src/{parser.rs,compiler.rs,vm.rs,ast.rs}`.
No source changes made.

## 1. Search results

- Searched the engine source for "strict", "sloppy", "use strict", "directive",
  "prologue" (case-insensitive where applicable).
- The only "strict" hits in `vm.rs`/`compiler.rs`/`parser.rs` are:
  - `StrictEq` / `StrictNe` opcodes and `BinOp::StrictEq`/`StrictNe`
    (`===` / `!==`), i.e. strict *equality operators*, unrelated to strict mode.
  - `Builtin::AssertStrictEqual` (Test262 helper).
  - Comments in accessor handling noting "sloppy mode no-op" for
    accessor-without-setter writes (`vm.rs:2900`, `vm.rs:8831`).
- There is **no** handling of the `"use strict"` directive anywhere in the engine
  (`parser.rs`, `compiler.rs`, `vm.rs`, `ast.rs`). `Get-ChildItem ... | Select-String "use strict"` returned no matches.
- `agents/docs/class-6c-design.md`, `getter-setter-analysis.md`, and
  `getter-setter-design.md` already document "engine has no strict-mode tracking;
  sloppy default everywhere" (§7 of getter-setter-design.md).

## 2. What is implemented

- Strict equality: `===`, `!==` (`Op::StrictEq`/`StrictNe`, `vm.rs:2022-2023`).
- Sloppy accessor semantics: writes to an accessor property with no setter are a
  silent no-op (`vm.rs:2900`, `vm.rs:8831`), matching sloppy mode.
- Setter-on-non-writable / similar property writes follow sloppy (silent) behavior,
  as documented in `getter-setter-design.md` §7.
- No strict-mode TypeError is ever thrown for the above.

## 3. What is missing

Strict mode is entirely unimplemented. Concretely:

- Directive detection: parser/AST does not detect or propagate a leading
  `"use strict"` (or `"use strict";`) expression statement in function/global
  bodies. `Function`/program bodies carry no strict flag (`ast.rs` Function has
  `name, params, body` only).
- No strict flag on `FuncData`, `Frame`, or `Environment`; compiler and VM have no
  notion of the current strictness.
- Strict-mode-only semantics not enforced:
  - Assignment to an undeclared identifier (sloppy creates a global; strict
    throws `ReferenceError`).
  - `delete` of an unqualified identifier or non-configurable property (strict
    throws `SyntaxError`/`TypeError`).
  - Duplicate function parameters / duplicate property names in object literals
    (strict is `SyntaxError`).
  - `with` statement (strict is `SyntaxError`).
  - `eval`/`arguments` binding restrictions; `arguments` aliasing of parameters.
  - Octal literals (strict is `SyntaxError`).
  - `this` is `undefined` in non-method calls (strict) vs global object (sloppy).
  - Read-only / non-extensible / non-writable assignment errors (strict throws
    `TypeError`; sloppy is silent no-op in several paths).
  - `caller`/`arguments` access on functions (strict throws `TypeError`).
- `ES2022.md` line 24 still lists `- [ ] strict mode` as unchecked.
- Test262 failures referencing `"use strict"` directives (e.g.
  `test/language/expressions/assignment/...`) are expected, since the directive
  is parsed as an ordinary string statement and ignored.

## 4. Implementation sketch (for a future task, not done here)

1. Parser: detect a leading `"use strict"` literal expression statement in
   function/global bodies; set a `strict: bool` on the AST Function/Program
   (and propagate to nested functions per lexical scoping rules).
2. AST: add `strict: bool` to `Function` (and top-level program).
3. Compiler: thread strictness into `FuncData` (add field) and into codegen
   decisions (e.g. reject `with`, octals at parse time).
4. VM: store strictness on `FuncData`/`Frame`; gate sloppy no-ops (accessor
   writes, readonly assignment, delete, undeclared assignment) behind the flag
   and throw `TypeError`/`ReferenceError` in strict mode.
5. `this` binding: in strict mode, non-method calls receive `undefined`.

## 5. Conclusion

Strict mode is not implemented at all; the engine runs in sloppy mode by default
for every construct. Only strict *equality operators* (`===`/`!==`) and the
Test262 `assert.strictEqual` helper exist, and they are unrelated. Adding strict
mode requires parser, AST, compiler, and VM changes; until then, Test262 tests
that depend on strict-mode semantics will fail.
