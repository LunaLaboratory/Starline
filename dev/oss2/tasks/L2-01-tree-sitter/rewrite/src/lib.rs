//! **tsmini** — a small, dependency-free, clean-room incremental parsing toolkit.
//!
//! tsmini is *inspired by* tree-sitter's public design (an LR-style parser over
//! a grammar, an immutable concrete syntax tree with byte spans, and
//! edit-driven incremental reparsing) but is written from scratch and is **not**
//! tree-sitter compatible. No upstream tree-sitter code was consulted or copied;
//! only the general architecture informed the design (see `DESIGN-NOTES.md`).
//!
//! Pipeline:
//!
//! 1. A [`Grammar`] (loaded from JSON via [`grammar_json`]) describes terminals
//!    (regular expressions) and nonterminals (productions).
//! 2. [`grammar::Grammar::lalr_table`] builds an LALR(1) action/goto table;
//!    [`grammar::Grammar::slr_table`] builds the coarser SLR(1) table too.
//! 3. A [`Lexer`] turns bytes into tokens (longest-match, extras skipped).
//! 4. A [`Parser`] drives the table to build a [`Node`] CST with byte spans,
//!    doing simple panic-mode error recovery.
//! 5. [`incremental::Tree`] supports edit-driven partial reparse that reuses
//!    unchanged subtrees.
//!
//! # Example
//!
//! ```
//! use tsmini::*;
//!
//! let grammar = json_subset();
//! let parser = Parser::new(&grammar);
//! let lexer = Lexer::new(&grammar).expect("compile lexer");
//!
//! let src = "[1, 2, 3]";
//! let tree = Tree::parse_str(src, &parser, &lexer);
//! assert!(tree.stats.tokens > 0);
//! println!("{}", tree.sexpr());
//! ```

pub mod cst;
pub mod grammar;
pub mod grammar_json;
pub mod incremental;
pub mod json;
pub mod lexer;
pub mod parser;
pub mod regex;

pub use cst::{Node, NodeKind, Span};
pub use grammar::{Action, Grammar, ParseTable, Production, Sym, TerminalDef};
pub use grammar_json::{from_json, json_subset, JSON_SUBSET_GRAMMAR};
pub use incremental::{Edit, Tree};
pub use lexer::{Lexer, LexError, Token};
pub use parser::{ParseOutput, ParseStats, Parser, ReuseIndex, SyntaxError};
