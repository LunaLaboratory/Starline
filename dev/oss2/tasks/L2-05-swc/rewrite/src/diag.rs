//! Positioned diagnostics.
//!
//! A [`Diagnostic`] is a [`DiagnosticKind`] plus the [`Span`] it points at.
//! Every diagnostic renders as `error[CODE]: message` with a `line:col`
//! position (see [`Diagnostic::render`]), which is what the acceptance tests
//! for the error facet assert on.

use crate::span::{LineIndex, Span};
use std::fmt;

/// The kind of a diagnostic. Codes are stable and are part of the spec.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagnosticKind {
    /// A token that cannot start (or continue) the construct being parsed.
    UnexpectedToken { found: String },
    /// Input ended where a token was required.
    UnexpectedEof { expected: &'static str },
    /// A string literal was not closed before a newline / EOF.
    UnterminatedString,
    /// A `/* ... */` comment was not closed before EOF.
    UnterminatedComment,
    /// A numeric literal with a malformed / attached identifier tail.
    InvalidNumber { text: String },
    /// A character that cannot begin any token.
    UnexpectedChar { ch: char },
    /// An expression was required but the token cannot start one.
    ExpectedExpression { found: String },
    /// The expression or statement nesting limit was exceeded.
    NestingTooDeep { limit: usize },
}

impl DiagnosticKind {
    /// Stable diagnostic code (part of SPEC.md).
    pub fn code(&self) -> &'static str {
        use DiagnosticKind::*;
        match self {
            UnexpectedToken { .. } => "E0101",
            UnexpectedEof { .. } => "E0102",
            ExpectedExpression { .. } => "E0103",
            UnterminatedString => "E0201",
            UnterminatedComment => "E0202",
            InvalidNumber { .. } => "E0203",
            UnexpectedChar { .. } => "E0204",
            NestingTooDeep { .. } => "E0301",
        }
    }

    /// The human-readable message (without the position).
    pub fn message(&self) -> String {
        use DiagnosticKind::*;
        match self {
            UnexpectedToken { found } => format!("unexpected token {}", found),
            UnexpectedEof { expected } => {
                format!("unexpected end of input (expected {})", expected)
            }
            ExpectedExpression { found } => format!("expected an expression, found {}", found),
            UnterminatedString => "unterminated string literal".to_string(),
            UnterminatedComment => "unterminated block comment".to_string(),
            InvalidNumber { text } => format!("invalid numeric literal `{}`", text),
            UnexpectedChar { ch } => format!("unexpected character `{}`", ch),
            NestingTooDeep { limit } => format!("nesting too deep (limit {})", limit),
        }
    }
}

impl fmt::Display for DiagnosticKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

/// A positioned diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub span: Span,
}

impl Diagnostic {
    pub fn new(kind: DiagnosticKind, span: Span) -> Self {
        Diagnostic { kind, span }
    }

    /// Short form: `error[E0101]: message at 1:9`.
    pub fn to_string_short(&self) -> String {
        format!(
            "error[{}]: {} at {}",
            self.kind.code(),
            self.kind.message(),
            self.span.start
        )
    }

    /// Long form with the offending source line and a caret:
    ///
    /// ```text
    /// error[E0101]: unexpected token `;`
    ///   --> test.ts:1:9
    ///   1 | let x = ;
    ///     |         ^
    /// ```
    pub fn render(&self, src: &str) -> String {
        let lines = LineIndex::new(src);
        let line_no = self.span.start.line;
        let line_text = lines.line_text(line_no);
        let start_col = self.span.start.col;
        let end_col = if self.span.end.line == line_no && self.span.end.col > start_col {
            self.span.end.col
        } else {
            start_col + 1
        };
        let pad: String = " ".repeat((start_col - 1) as usize);
        let caret: String = "^".repeat((end_col.saturating_sub(start_col)).max(1) as usize);
        format!(
            "error[{}]: {}\n  --> test.ts:{}\n{:>3} | {}\n    | {}{}",
            self.kind.code(),
            self.kind.message(),
            self.span.start,
            line_no,
            line_text,
            pad,
            caret
        )
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_string_short())
    }
}

impl std::error::Error for Diagnostic {}
