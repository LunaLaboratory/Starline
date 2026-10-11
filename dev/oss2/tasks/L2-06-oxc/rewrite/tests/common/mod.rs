//! Helpers shared by the integration tests.
//!
//! The AST borrows from an arena, so the helpers leak a small arena per parse:
//! test binaries are short-lived and the leak keeps the tests free of
//! lifetime plumbing. Every helper returns `'static` data because the arena it
//! comes from is leaked.
//!
//! Not every test binary uses every helper, hence the `allow(dead_code)`.

#![allow(dead_code)]

use oxcmini::ast::{Expr, Program, Stmt};
use oxcmini::semantic::Semantic;
use oxcmini::{Arena, OxcError, Result};

/// A process-wide leaked arena, so `'static` ASTs can be handed out freely.
pub fn arena() -> &'static Arena {
    Box::leak(Box::new(Arena::new()))
}

/// Parses `source`, panicking with the error when it does not parse.
pub fn parse(source: &str) -> Result<Program<'static>> {
    oxcmini::parse(arena(), source)
}

/// Parses `source` and panics when parsing fails.
pub fn program(source: &str) -> Program<'static> {
    parse(source).expect("source should parse")
}

/// Parses `source` and returns the parse error.
pub fn parse_err(source: &str) -> OxcError {
    match parse(source) {
        Ok(_) => panic!("expected a parse error, but the source parsed: {source}"),
        Err(error) => error,
    }
}

/// Statement list of `source`.
pub fn stmts(source: &str) -> &'static [Stmt<'static>] {
    program(source).body
}

/// The single statement of `source`.
pub fn stmt(source: &str) -> Stmt<'static> {
    let body = stmts(source);
    assert_eq!(body.len(), 1, "expected exactly one statement in: {source}");
    body[0]
}

/// The expression of a source that is a single expression statement.
pub fn expr(source: &str) -> &'static Expr<'static> {
    match stmt(source) {
        Stmt::Expr { expr, .. } => expr,
        other => panic!("expected an expression statement, got {other:?}"),
    }
}

/// Semantic analysis of `source`.
pub fn semantic(source: &str) -> Semantic<'static> {
    let program: &'static Program<'static> = Box::leak(Box::new(program(source)));
    oxcmini::semantic::analyze(program)
}
