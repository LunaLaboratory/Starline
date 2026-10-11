//! **oxcmini** — a small, self-contained study implementation of a
//! JavaScript toolchain: a bump arena allocator, a hand-written parser for a
//! JavaScript subset, a minimal semantic pass and a three-rule linter.
//!
//! ```rust
//! use oxcmini::{lint_source, Arena, Linter};
//!
//! let source = "debugger; if (a == b) { let unused = 1; }";
//! let diagnostics = lint_source(source).expect("valid program");
//! for diagnostic in &diagnostics {
//!     println!("{}", diagnostic.render());
//! }
//!
//! // The AST and the semantic information are also available directly:
//! let arena = Arena::new();
//! let program = oxcmini::parse(&arena, "let x = 1; x;").expect("valid program");
//! let semantic = oxcmini::semantic::analyze(&program);
//! assert_eq!(semantic.symbols.len(), 1);
//! assert_eq!(Linter::with_default_rules().rule_names().len(), 3);
//! ```
//!
//! See `README.md` for what is (and is not) supported.

pub mod arena;
pub mod ast;
pub mod error;
pub mod lexer;
pub mod lint;
pub mod parser;
pub mod semantic;
pub mod walk;

pub use crate::arena::Arena;
pub use crate::error::{OxcError, Result};
pub use crate::lint::{lint_source, Diagnostic, Linter, Rule, Severity};
pub use crate::parser::parse;
