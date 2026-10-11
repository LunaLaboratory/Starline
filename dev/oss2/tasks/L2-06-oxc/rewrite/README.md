# oxcmini

`oxcmini` is a small, self-contained Rust crate that re-implements, from
scratch and for study purposes, the three pieces that make up a JavaScript
toolchain: a **bump arena allocator**, a **hand-written parser for a
JavaScript subset**, and a **tiny linter** on top of a minimal semantic pass.

It is a clean-room study implementation. It is **not** a fork of, and shares no
code with, the [oxc](https://github.com/oxc-project/oxc) project (see
`LICENSE` for the provenance statement and `DESIGN-NOTES.md` for what was
consulted while writing it).

```
source text ──lex──▶ tokens ──parse──▶ arena-allocated AST
                                        │
                                        ├──semantic──▶ scopes / symbols / references
                                        │               (undeclared identifiers)
                                        └──lint────────▶ positioned diagnostics
                                                         (no-debugger, eqeqeq,
                                                          no-unused-vars-lite)
```

## Build

Requires a recent stable Rust toolchain (developed and tested with rustc/cargo
1.99.0). There are **no dependencies**.

```sh
cargo build            # library + `oxcmini` binary
cargo test             # 110 tests (unit + integration + doc)
cargo run -- file.js   # lint one or more files
```

## Usage

### As a library

```rust
use oxcmini::{lint_source, Arena, Linter};

// One-shot: parse + analyze + lint with the three default rules.
let diagnostics = lint_source("debugger; if (a == b) { let unused = 1; }")?;
for diagnostic in &diagnostics {
    println!("{}", diagnostic.render()); // "1:1 warning `debugger` ... (no-debugger)"
}

// Fine grained: keep the arena, the AST and the semantic results.
let arena = Arena::new();
let program = oxcmini::parse(&arena, "let x = 1; x;")?;
let semantic = oxcmini::semantic::analyze(&program);
assert_eq!(semantic.unresolved().len(), 0);
```

Registering a custom rule does not touch the engine:

```rust
struct NoThis;
impl oxcmini::Rule for NoThis { /* ... */ }

let linter = Linter::new().with_rule(Box::new(NoThis));
let diagnostics = linter.diagnostics("this;")?;
```

### As a binary

```sh
cargo run -- examples/demo.js
# demo.js:1:1 warning `debugger` statement should not be left in code (no-debugger)
# demo.js:2:10 warning expected `===` and instead saw `==` (eqeqeq)
# demo.js:2:5 error `a` is not declared (semantic)
```

The exit status is 1 when anything with `error` severity was found or a parse
error occurred, 0 otherwise (warnings alone do not fail the run).

## What is supported

| Area | Supported |
| --- | --- |
| Arena | `alloc`, `alloc_str`, `alloc_slice`, `alloc_iter`, `with_capacity`, `reset`, alignment up to and beyond `max_align_t`, geometrically growing chunks, dedicated chunks for large allocations, bulk free |
| Lexer | identifiers (incl. non-ASCII names), decimal/`0x`/`0o`/`0b` numbers with `_` separators, strings with the common escapes, substitution-free templates, line and block comments, full operator set required by the parser |
| Parser | `let`/`const`/`var`, function declarations/expressions, `async`/`*` functions, arrows, classes (header + methods + fields), `if`/`else`, `for`/`for…in`, `while`, `return`, `break`, `continue`, `debugger`, blocks, expression statements, array/object literals (incl. spread and holes), calls, member access, optional chaining, `new`, all assignment operators, the full binary/unary/update precedence table, comma sequences |
| Semantic | scope tree (global/function/block/class), `var` hoisting to the function scope, function-declaration hoisting, class names, parameters, read/write reference counting, undeclared-identifier detection, redeclaration reporting, a configurable global list |
| Lint | `no-debugger`, `eqeqeq` (with a `== null` exception), `no-unused-vars-lite`, severity levels, diagnostics sorted by position |

## Limits (non-goals)

These are deliberate; they are documented here so that nobody mistakes them for
bugs.

* **No module system** — no `import`/`export`, no resolution, no circular
  dependency handling.
* **No TypeScript and no JSX** — a `.ts` file fails to parse.
* **No transformer and no code generator** — there is no printer, so spans and
  the AST are the only output.
* **No `for…of`**, no labels, no destructuring, no default/rest parameters, no
  getters/setters, no computed or private (`#x`) class members, no generators'
  `yield`, no `await`/`async` semantics, no regex literals, no template literal
  substitutions and no `BigInt`. All of these are reported as explicit parse
  errors instead of being silently mis-parsed.
* **Automatic semicolon insertion is restricted** to the three cases that
  matter in practice (before `}`, at end of input, and after a line
  terminator). `return`/`break`/`continue` also honour the no-line-terminator
  rule.
* **Semantics are shallow** — no TDZ, no `this`/closure modelling, no control
  flow analysis, no per-iteration `let` bindings, no constant folding. The
  semantic pass exists to answer "is this identifier declared?".
* **Single threaded** — the arena is `!Sync`/`!Send` by construction; parsing
  and linting happen on one thread.
* **The parser is recursive** and refuses input nested deeper than
  `MAX_NESTING_DEPTH` (128) instead of overflowing the stack.

## Layout

```
src/arena.rs     bump allocator (chunking, alignment, bulk free)
src/lexer.rs     tokenizer (spans, line/column, literals)
src/ast.rs       arena-allocated AST + Span
src/parser.rs    recursive-descent parser (precedence climbing)
src/semantic.rs  scopes, symbols, reference resolution
src/walk.rs      pre-order AST traversal shared by the rules
src/lint.rs      Rule trait, diagnostics, the three rules
src/main.rs      `oxcmini` CLI
tests/           integration tests (arena, parser, semantic, lint)
SPEC.md          design document
DESIGN-NOTES.md clean-room record: what was consulted
LICENSE          MIT + implementation statement
```
