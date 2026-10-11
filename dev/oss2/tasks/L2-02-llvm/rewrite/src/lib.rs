//! # llvmmini
//!
//! `llvmmini` is a clean-room, miniature re-implementation of the *shape* of
//! LLVM as a compiler middle-end: a toy source language, an in-memory SSA IR
//! with block arguments instead of PHI nodes, a pass manager with constant
//! folding / algebraic simplification / dead code elimination, a structural
//! verifier, interpreters at both the AST and IR level, and a printer that
//! emits LLVM-IR-*style* text.
//!
//! It is **not** LLVM. Nothing here produces LLVM bitcode, machine code, or
//! anything `llvm-as` would accept. See `SPEC.md` for what the language and IR
//! actually are, and `DESIGN-NOTES.md` for where each design decision came from.
//!
//! ```
//! // Run a program on both interpreters and check they agree:
//! let v = llvmmini::interp::run_agreed("var x = 2, y = 3 in x * y + 1;").unwrap();
//! assert_eq!(v, 7);
//! ```

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod ast;
pub mod codegen;
pub mod driver;
pub mod emit;
pub mod interp;
pub mod ir;
pub mod lexer;
pub mod parser;
pub mod passes;
pub mod passmgr;
pub mod verifier;

pub use driver::{compile, compile_optimized, emit_optimized, emit_pair, standard_pipeline};
pub use interp::{Interp, Limits, RunError};
pub use ir::{Block, Function, Inst, Kind, Module, Value};
pub use passmgr::{PassManager, PassReport, PipelineReport};

/// Crate version, so tests and the CLI report the same string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
