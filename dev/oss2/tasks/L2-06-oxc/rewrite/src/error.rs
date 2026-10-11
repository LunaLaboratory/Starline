//! Error type shared by the lexer, parser and semantic pass.
//!
//! Every failure mode of `oxcmini` is reported as a single error carrying a
//! human readable message plus the source span it belongs to, so callers can
//! render `line:col` diagnostics the same way for syntax, semantic and lint
//! problems.

use crate::ast::Span;

/// A located error: message + span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OxcError {
    /// Human readable, ASCII-only message (no source text is ever embedded).
    pub message: String,
    /// Span the error is attached to.
    pub span: Span,
}

impl OxcError {
    /// Creates a new located error.
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self { message: message.into(), span }
    }

    /// Renders the error as `<message> (at line:col)`.
    pub fn render(&self) -> String {
        format!("{} (at {})", self.message, self.span)
    }
}

impl std::fmt::Display for OxcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: error: {}", self.span, self.message)
    }
}

impl std::error::Error for OxcError {}

/// Crate-wide result alias.
pub type Result<T> = std::result::Result<T, OxcError>;
