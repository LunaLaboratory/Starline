//! Hand-written lexer for the supported TypeScript/JavaScript subset.
//!
//! The lexer is deliberately small: identifiers (Unicode-aware), numbers
//! (decimal/hex/octal/binary, `_` separators, `n` bigint suffix), single- and
//! double-quoted strings with escapes, the punctuator set below, and both
//! comment forms (which are skipped). Template literals, regex literals and
//! JSX are out of scope and lexical errors are reported at the offending
//! position.

use crate::diag::{Diagnostic, DiagnosticKind};
use crate::span::{LineIndex, Span};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Ident,
    Num,
    Str,
    Punct,
    Eof,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    /// Identifier / number / punctuator text; string literals store the raw
    /// contents between the quotes.
    pub text: String,
    pub span: Span,
}

impl Token {
    pub fn is_punct(&self, s: &str) -> bool {
        matches!(self.kind, TokenKind::Punct) && self.text == s
    }
    pub fn is_kw(&self, s: &str) -> bool {
        matches!(self.kind, TokenKind::Ident) && self.text == s
    }
}

/// Words the lexer treats as keywords. The parser additionally allows some of
/// them (e.g. property names, `get`/`set`) wherever the grammar does.
pub fn is_keyword(s: &str) -> bool {
    matches!(
        s,
        "abstract"
            | "as"
            | "asserts"
            | "async"
            | "await"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "declare"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "enum"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "from"
            | "function"
            | "get"
            | "if"
            | "implements"
            | "import"
            | "in"
            | "infer"
            | "instanceof"
            | "interface"
            | "is"
            | "keyof"
            | "let"
            | "module"
            | "namespace"
            | "new"
            | "null"
            | "of"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "readonly"
            | "return"
            | "set"
            | "static"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "type"
            | "typeof"
            | "var"
            | "void"
            | "while"
            | "with"
            | "yield"
    )
}

/// Punctuators, longest-first so a greedy pass matches the longest one.
const PUNCTS: &[&str] = &[
    ">>>=", "...", "===", "!==", "**=", "<<=", ">>=", ">>>", "=>", "==", "!=", "<=", ">=", "&&",
    "||", "??=", "&&=", "||=", "??", "?.", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=",
    "^=", "<<", ">>", "**", "{", "}", "(", ")", "[", "]", ";", ",", "<", ">", "+", "-", "*", "/",
    "%", "=", "!", "?", ":", ".", "&", "|", "^", "~",
];

fn is_ident_start(ch: char) -> bool {
    ch == '_' || ch == '$' || ch.is_alphabetic()
}

fn is_ident_continue(ch: char) -> bool {
    ch == '_' || ch == '$' || ch.is_alphanumeric()
}

/// Decode a simple (single-character) escape into `out`.
fn push_simple_escape(out: &mut String, esc: char) {
    match esc {
        'n' => out.push('\n'),
        't' => out.push('\t'),
        'r' => out.push('\r'),
        'b' => out.push('\u{8}'),
        'f' => out.push('\u{c}'),
        'v' => out.push('\u{b}'),
        '0'..='7' => out.push(esc),
        other => out.push(other),
    }
}

/// Value of two hex digits, or `None`.
fn hex2(a: Option<char>, b: Option<char>) -> Option<u32> {
    let hi = a?.to_digit(16)?;
    let lo = b?.to_digit(16)?;
    Some(hi * 16 + lo)
}

/// Tokenize `src`. On the first lexical error the offending [`Diagnostic`] is
/// returned (fail-fast). A final [`TokenKind::Eof`] token is appended.
pub fn tokenize(src: &str) -> Result<Vec<Token>, Diagnostic> {
    let chars: Vec<char> = src.chars().collect();
    let mut byte_of = Vec::with_capacity(chars.len() + 1);
    let mut b = 0usize;
    for ch in &chars {
        byte_of.push(b);
        b += ch.len_utf8();
    }
    byte_of.push(b); // == src.len()

    let lines = LineIndex::new(src);
    let pos = |i: usize| lines.pos(byte_of[i]);
    let span = |lo: usize, hi: usize| Span::new(pos(lo), pos(hi));

    let mut toks: Vec<Token> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        // Whitespace (incl. BOM).
        if ch.is_whitespace() || ch == '\u{feff}' {
            i += 1;
            continue;
        }
        // Comments.
        if ch == '/' && chars.get(i + 1) == Some(&'/') {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '/' && chars.get(i + 1) == Some(&'*') {
            let start = i;
            i += 2;
            let mut closed = false;
            while i + 1 < chars.len() {
                if chars[i] == '*' && chars[i + 1] == '/' {
                    i += 2;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err(Diagnostic::new(
                    DiagnosticKind::UnterminatedComment,
                    span(start, chars.len()),
                ));
            }
            continue;
        }
        // Strings.
        if ch == '"' || ch == '\'' {
            let start = i;
            let mut j = i + 1;
            let mut text = String::new();
            let mut closed = false;
            while j < chars.len() {
                match chars[j] {
                    '\\' => match chars.get(j + 1) {
                        None => {
                            j += 1;
                            break;
                        }
                        Some('x') => match hex2(chars.get(j + 2).copied(), chars.get(j + 3).copied())
                        {
                            Some(v) => {
                                if let Some(c) = char::from_u32(v) {
                                    text.push(c);
                                }
                                j += 4;
                            }
                            None => {
                                text.push('x');
                                j += 2;
                            }
                        },
                        Some('u') if chars.get(j + 2) == Some(&'{') => {
                            let mut k = j + 3;
                            let mut v: u32 = 0;
                            let mut ok = false;
                            while let Some(c) = chars.get(k) {
                                if *c == '}' {
                                    ok = true;
                                    break;
                                }
                                match c.to_digit(16) {
                                    Some(d) => {
                                        v = v.saturating_mul(16).saturating_add(d);
                                        k += 1;
                                    }
                                    None => break,
                                }
                            }
                            if ok && v <= 0x10FFFF {
                                if let Some(c) = char::from_u32(v) {
                                    text.push(c);
                                }
                                j = k + 1;
                            } else {
                                text.push('u');
                                j += 2;
                            }
                        }
                        Some('u') => {
                            let hi = hex2(chars.get(j + 2).copied(), chars.get(j + 3).copied());
                            let lo = hex2(chars.get(j + 4).copied(), chars.get(j + 5).copied());
                            match (hi, lo) {
                                (Some(h), Some(l)) => {
                                    if let Some(c) = char::from_u32(h * 256 + l) {
                                        text.push(c);
                                    }
                                    j += 6;
                                }
                                _ => {
                                    text.push('u');
                                    j += 2;
                                }
                            }
                        }
                        Some(esc) => {
                            push_simple_escape(&mut text, *esc);
                            j += 2;
                        }
                    },
                    c if c == ch => {
                        closed = true;
                        j += 1;
                        break;
                    }
                    '\n' | '\r' => break,
                    c => {
                        text.push(c);
                        j += 1;
                    }
                }
            }
            if !closed {
                return Err(Diagnostic::new(
                    DiagnosticKind::UnterminatedString,
                    span(start, j),
                ));
            }
            toks.push(Token {
                kind: TokenKind::Str,
                text,
                span: span(start, j),
            });
            i = j;
            continue;
        }
        // Numbers (a leading `.` is a member access unless digits follow).
        if ch.is_ascii_digit() || (ch == '.' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()))
        {
            let start = i;
            let mut j = i;
            if chars[j] == '0'
                && matches!(
                    chars.get(j + 1),
                    Some('x') | Some('X') | Some('b') | Some('B') | Some('o') | Some('O')
                )
            {
                j += 2;
                while chars
                    .get(j)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
                {
                    j += 1;
                }
            } else {
                while chars.get(j).is_some_and(|c| c.is_ascii_digit() || *c == '_') {
                    j += 1;
                }
                if chars.get(j) == Some(&'.') {
                    j += 1;
                    while chars.get(j).is_some_and(|c| c.is_ascii_digit() || *c == '_') {
                        j += 1;
                    }
                }
                if matches!(chars.get(j), Some('e') | Some('E')) {
                    let mut k = j + 1;
                    if matches!(chars.get(k), Some('+') | Some('-')) {
                        k += 1;
                    }
                    if chars.get(k).is_some_and(|c| c.is_ascii_digit()) {
                        j = k;
                        while chars.get(j).is_some_and(|c| c.is_ascii_digit() || *c == '_') {
                            j += 1;
                        }
                    }
                }
            }
            if chars.get(j) == Some(&'n') {
                j += 1;
            }
            // A letter/`_`/`$` glued to the number is an invalid literal.
            if chars.get(j).is_some_and(|c| is_ident_start(*c)) {
                let mut k = j;
                while chars.get(k).is_some_and(|c| is_ident_continue(*c)) {
                    k += 1;
                }
                let text: String = chars[start..k].iter().collect();
                return Err(Diagnostic::new(
                    DiagnosticKind::InvalidNumber { text },
                    span(start, k),
                ));
            }
            let text: String = chars[start..j].iter().collect();
            toks.push(Token {
                kind: TokenKind::Num,
                text,
                span: span(start, j),
            });
            i = j;
            continue;
        }
        // Identifiers / keywords.
        if is_ident_start(ch) {
            let start = i;
            let mut j = i + 1;
            while chars.get(j).is_some_and(|c| is_ident_continue(*c)) {
                j += 1;
            }
            let text: String = chars[start..j].iter().collect();
            toks.push(Token {
                kind: TokenKind::Ident,
                text,
                span: span(start, j),
            });
            i = j;
            continue;
        }
        // `?.` is only optional chaining when not followed by a digit
        // (`a?.5:b` is the conditional `a ? .5 : b`).
        if ch == '?'
            && chars.get(i + 1) == Some(&'.')
            && !chars.get(i + 2).is_some_and(|c| c.is_ascii_digit())
        {
            toks.push(Token {
                kind: TokenKind::Punct,
                text: "?.".to_string(),
                span: span(i, i + 2),
            });
            i += 2;
            continue;
        }
        // Punctuators (longest match).
        let mut matched = None;
        for p in PUNCTS {
            let plen = p.chars().count();
            if chars
                .get(i..i + plen)
                .is_some_and(|slice| slice.iter().copied().eq(p.chars()))
            {
                matched = Some((*p, plen));
                break;
            }
        }
        if let Some((text, len)) = matched {
            toks.push(Token {
                kind: TokenKind::Punct,
                text: text.to_string(),
                span: span(i, i + len),
            });
            i += len;
            continue;
        }
        return Err(Diagnostic::new(
            DiagnosticKind::UnexpectedChar { ch },
            span(i, i + 1),
        ));
    }

    let end_pos = lines.pos(byte_of[chars.len()]);
    toks.push(Token {
        kind: TokenKind::Eof,
        text: String::new(),
        span: Span::new(end_pos, end_pos),
    });
    Ok(toks)
}
