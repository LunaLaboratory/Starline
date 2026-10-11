//! # lexer - tokenizer for the `kal` toy language
//!
//! The language is the Kaleidoscope tutorial language stripped to the subset
//! this crate implements: `i64` arithmetic, comparison with `<`, variables,
//! `if/then/else`, `for/in`, user functions (`def`) and forward declarations
//! (`extern`). See `SPEC.md` for the full grammar.

use std::fmt;

/// A terminal symbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    /// Identifier or keyword (`def`, `extern`, `if`, ...).
    Ident(String),
    /// Decimal integer literal.
    Number(i64),
    /// `+`, `-`, `*`, `/`, `<`, `=`, `(`, `)`, `,`, `;`
    Sym(char),
    /// End of input.
    Eof,
}

impl fmt::Display for Tok {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tok::Ident(s) => write!(f, "identifier `{s}`"),
            Tok::Number(n) => write!(f, "number `{n}`"),
            Tok::Sym(c) => write!(f, "`{c}`"),
            Tok::Eof => write!(f, "end of input"),
        }
    }
}

/// A token together with the 1-based line it started on.
#[derive(Clone, Debug)]
pub struct Token {
    /// The terminal symbol.
    pub tok: Tok,
    /// 1-based source line the token starts on.
    pub line: usize,
}

/// Lexing failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexError {
    /// 1-based source line the failure was detected on.
    pub line: usize,
    /// Human-readable explanation.
    pub message: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for LexError {}

/// Reserved words. Note `in` is a keyword (it terminates the `for` header).
pub const KEYWORDS: &[&str] = &["def", "extern", "if", "then", "else", "for", "in", "var"];

/// Splits `src` into tokens.
///
/// Comments start with `#` and run to the end of the line. Whitespace is
/// insignificant. All characters outside `[A-Za-z0-9_+\-*/<>=(),;]` and
/// whitespace are rejected, so the byte encoding of a source file is fully
/// pinned down.
pub fn lex(src: &str) -> Result<Vec<Token>, LexError> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;

    // Number of chars remaining on the current line, for reporting.
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\n' => {
                line += 1;
                i += 1;
            }
            ' ' | '\t' | '\r' => i += 1,
            '#' => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                match text.parse::<i64>() {
                    Ok(n) => out.push(Token {
                        tok: Tok::Number(n),
                        line,
                    }),
                    Err(_) => {
                        return Err(LexError {
                            line,
                            message: format!("integer literal `{text}` does not fit in i64"),
                        })
                    }
                }
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                out.push(Token {
                    tok: Tok::Ident(text),
                    line,
                });
            }
            '+' | '-' | '*' | '/' | '<' | '=' | '(' | ')' | ',' | ';' => {
                out.push(Token {
                    tok: Tok::Sym(c),
                    line,
                });
                i += 1;
            }
            _ => {
                return Err(LexError {
                    line,
                    message: format!("unexpected character `{c}`"),
                });
            }
        }
    }
    out.push(Token {
        tok: Tok::Eof,
        line,
    });
    Ok(out)
}
