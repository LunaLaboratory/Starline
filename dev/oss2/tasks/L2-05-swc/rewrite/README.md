# swcmini

**swcmini** ("SWC mini") is a small, **dependency-free**, clean-room
TypeScript-to-JavaScript type-erasure pipeline written in Rust.

It is *inspired by* SWC's public architecture — lexer, parser producing an AST
with spans, a transform pass over that AST, and an es-printer-style code
generator with positioned diagnostics — but it is written from scratch and is
**not** SWC-compatible. No upstream SWC source was consulted or copied; the
design was derived from the public TypeScript / ECMAScript language
specifications (see `DESIGN-NOTES.md`).

> Status: teaching/experimental. Supports a **subset** of TypeScript. Scope is
> intentionally small; see "Non-goals" below.

## Pipeline

```
&str ──lexer──▶ tokens ──parser──▶ Program (AST + spans)
                                   │
                              transform::erase   (type erasure, enum lowering)
                                   │
                                codegen::emit ──▶ JavaScript source
```

```rust
use swcmini::compile;

let ts = "interface P { x: number }\nenum Color { Red, Green }\nconst p: P = { x: 1 };";
let js = compile(ts).expect("valid TypeScript");
assert!(js.contains("var Color;"));
assert!(!js.contains("interface"));
```

## Features

- **Hand-written lexer** for the supported subset: Unicode-aware identifiers,
  numbers (decimal/hex/octal/binary, `_` separators, `n` bigint suffix),
  single/double-quoted strings with escapes, the punctuator set, and both
  comment forms. Positions are byte offset + 1-based line + 1-based
  **character** column.
- **Recursive-descent parser** for functions, `let`/`const`/`var`,
  `interface`, `type` aliases, `enum`, `import`/`export` and the core
  JavaScript expression/statement grammar (arrows, calls, members, objects,
  arrays, operators with correct precedence, control flow, `for`/`of`/`in`).
- **Positioned diagnostics** — eight kinds, each with a stable code
  (`E0101` … `E0301`), a span, and a renderer with a caret.
- **Type erasure** — interfaces, type aliases, `declare`, annotations,
  optional markers, `expr as T`, `expr!`, type-only imports/exports and
  overload signatures are all removed; `enum` is lowered to the classic
  emitted form.
- **Naive JS codegen** — precedence-correct parentheses, 2-space indent,
  documented semicolon policy.
- **Round-trip safe** — `emit(parse(compile(src))) == compile(src)` for the
  whole test corpus, and arbitrarily long flat chains (`a + b + c + …`,
  `a.b.c…`, `x!!!`) do not overflow the stack.
- **Zero dependencies** — `cargo test` runs offline.

## Build & test

Run in WSL (the repo path contains Japanese characters, so quote it):

```bash
cd '/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice/projects/software/oss2/tasks/L2-05-swc/rewrite'
cargo build
cargo test
```

Rust 1.80+ (developed and tested on 1.99.0). No network access required.

## Layout

```
src/
  lib.rs       crate root: compile(), pipeline, re-exports
  span.rs      Pos / Span / LineIndex (byte ↔ line/col)
  diag.rs      Diagnostic + DiagnosticKind (8 kinds, codes, renderer)
  lexer.rs     hand-written tokenizer
  ast.rs       AST nodes (statements, expressions, functions, decls)
  types.rs     TypeScript type representation (parsed, then erased)
  parser.rs    recursive-descent parser + nesting limit
  transform.rs type erasure (iterative) + enum lowering
  codegen.rs   naive JS printer (iterative, precedence-correct)
tests/
  normal.rs       golden output per TypeScript feature (30 tests)
  parse_spans.rs  spans, line/col, AST shape (12 tests)
  errors.rs       diagnostics: kind + position (15 tests)
  boundary.rs     empty/huge/CRLF/Unicode/chains (17 tests)
  roundtrip.rs    parse→codegen→parse consistency (3 tests)
  sample.rs       realistic end-to-end sample (2 tests)
SPEC.md           behavioural specification (codegen policy, limits)
DESIGN-NOTES.md   clean-room provenance + design rationale
LICENSE           MIT
```

## Non-goals

Source maps; module resolution / bundling; JSX and template literals; regex
literals; the full ES2022+ surface (no classes, generators, `async`/`await`
statements beyond syntax, decorators); no type checking or inference; no Node
bindings, plugins, or CLI; no error recovery (the parser is fail-fast).

## License

MIT. See `LICENSE`. This is an independent implementation; it is not derived
from SWC source code.
