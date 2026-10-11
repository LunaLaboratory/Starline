//! **swcmini** — a small, dependency-free, clean-room TypeScript-to-JavaScript
//! type-erasure pipeline.
//!
//! swcmini is *inspired by* the public architecture of SWC (a lexer, a parser
//! producing an AST with spans, a transform pass over that AST, and an
//! es-printer-style code generator) but it is written from scratch and is
//! **not** SWC-compatible. No upstream SWC source was consulted or copied;
//! the design was derived from the public TypeScript/JavaScript language
//! specifications (see `DESIGN-NOTES.md`).
//!
//! Pipeline:
//!
//! ```text
//! &str ──lexer──▶ tokens ──parser──▶ Program (AST + spans)
//!                                      │
//!                                 transform::erase  (type erasure, enum lowering)
//!                                      │
//!                                   codegen::emit ──▶ JavaScript source
//! ```
//!
//! # Example
//!
//! ```
//! use swcmini::compile;
//!
//! let ts = r#"
//! interface Point { x: number; y: number }
//! enum Color { Red, Green }
//! const p: Point = { x: 1, y: 2 };
//! function dist(a: Point, b: Point): number {
//!   return (a.x - b.x) ** 2 + (a.y - b.y) ** 2;
//! }
//! "#;
//! let js = compile(ts).expect("valid TypeScript");
//! assert!(js.contains("var Color;"));
//! assert!(js.contains("(function (Color) {"));
//! assert!(!js.contains("interface"));
//! assert!(!js.contains(": number"));
//! ```

pub mod ast;
pub mod codegen;
pub mod diag;
pub mod lexer;
pub mod parser;
pub mod span;
pub mod transform;
pub mod types;

pub use ast::*;
pub use codegen::{emit, emit_with, CodegenOptions};
pub use diag::{Diagnostic, DiagnosticKind};
pub use lexer::{is_keyword, tokenize, Token, TokenKind};
pub use parser::{parse, MAX_DEPTH};
pub use span::{LineIndex, Pos, Span};
pub use transform::erase;
pub use types::*;

/// Compile a TypeScript source string to JavaScript.
///
/// Runs the full pipeline: [`parse`], then [`transform::erase`], then
/// [`codegen::emit`]. On failure the first positioned [`Diagnostic`] is
/// returned (the parser is fail-fast; see SPEC.md).
pub fn compile(src: &str) -> Result<String, Diagnostic> {
    let program = parse(src)?;
    let erased = erase(program);
    Ok(emit(&erased))
}

/// `parse` + `emit` with **no** type erasure (debugging helper: shows how the
/// printer renders the raw AST, with type annotations dropped by the printer's
/// "never print types" rule).
pub fn compile_no_erase(src: &str) -> Result<String, Diagnostic> {
    let program = parse(src)?;
    Ok(emit(&program))
}
