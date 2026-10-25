# tsmini

**tsmini** ("tree-sitter mini") is a small, **dependency-free**, clean-room
incremental parsing toolkit written in Rust.

It is *inspired by* tree-sitter's public architecture — a grammar-driven LR
parser, an immutable concrete syntax tree with byte spans, and edit-driven
incremental reparsing — but it is written from scratch and is **not**
tree-sitter-compatible. No upstream tree-sitter source was consulted; the
clone intended for this task was not present. See `DESIGN-NOTES.md`.

> Status: teaching/experimental. Single toy grammar (JSON subset). Not
> production-grade. Scope is intentionally small.

## Features

- **Dependency-free.** Regular expressions, JSON, lexing, LR table generation,
  CST, and incremental reparse are all hand-written. `cargo test` runs offline.
- **SLR(1) and LALR(1) table generation** from a JSON grammar, with
  FIRST/FOLLOW/nullable analysis and conflict detection.
- **Byte-based regex engine** (Thompson NFA, leftmost-longest, linear-time).
- **Concrete syntax tree** with exact byte spans and named/anonymous nodes.
- **Simple panic-mode error recovery** that reports errors and continues.
- **Incremental edit API** that reparses after an edit and **reuses** the
  unchanged prefix (subtrees are shared by `Rc` identity).

## Build & test

Run in WSL (paths contain Japanese characters, so always quote them):

```bash
cd projects/software/oss2/tasks/L2-01-tree-sitter/rewrite   # from the repo root
cargo build
cargo test
```

Rust 1.80+ (developed/tested on 1.99.0). No network access required.

## Quick start

```rust
use tsmini::*;

let grammar = json_subset();                 // the bundled JSON-subset grammar
let parser  = Parser::new(&grammar);         // LALR(1) parser
let lexer   = Lexer::new(&grammar).expect("compile lexer");

// Parse to a concrete tree with byte spans.
let tree = Tree::parse_str("[1, 2, 3]", &parser, &lexer);
println!("{}", tree.sexpr());
// (document (value (array LBRACK (elements (elements (elements (value NUMBER))
//   COMMA (value NUMBER)) COMMA (value NUMBER)) RBRACK)))

// Errors are recoverable.
let bad = parser.parse_str("[1, @ 2]", &lexer);
assert!(!bad.ok());
assert!(bad.root.descend().any(|n| n.is_error()));

// Edit and reparse, reusing the untouched prefix.
let edit = Edit::replace(9, 11, 3);          // "30" -> "300"
let t2 = t1.edited(&edit, b"300", &parser, &lexer);
assert_eq!(t2.root.text(&t2.src), b"[10, 20, 300]");
assert!(t2.stats.nodes_reused > 0);
```

## Layout

```
src/
  lib.rs          crate root + re-exports
  json.rs         dependency-free JSON reader (for grammar files)
  regex.rs        byte-based regex engine (Thompson NFA)
  grammar.rs      grammar model, FIRST/FOLLOW, SLR(1) + LALR(1) tables
  grammar_json.rs JSON-grammar loader + bundled JSON-subset grammar
  lexer.rs        longest-match lexer (extras skipped)
  cst.rs          immutable CST: Span / Node / NodeKind
  parser.rs       table-driven LR parser + error recovery
  incremental.rs  edit-driven partial reparse with node reuse
tests/            lexer_regex, grammar_tables, parse_basic,
                  error_recovery, incremental, boundary
SPEC.md           behavioural specification
DESIGN-NOTES.md   clean-room provenance + design rationale
LICENSE           MIT
```

## Non-goals

GLR / ambiguity resolution; tree-sitter grammar (`.js`) compatibility; external
scanners; the full tree-sitter incrementality (error costs, parse checkpoints,
external-token re-entrancy); multiple languages. tsmini covers **one** toy
grammar (JSON subset) and a clear, testable core.

## License

MIT. See `LICENSE`.
