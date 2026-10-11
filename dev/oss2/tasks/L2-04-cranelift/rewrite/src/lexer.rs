//! Byte-level tokenizer shared by the toy-language parser and the IR-text
//! reader.
//!
//! The lexer is deliberately tiny: ASCII tokens, decimal integer literals,
//! `//` line comments and `/* ... */` block comments.  Identifiers may contain
//! arbitrary non-ASCII bytes so that source files stay UTF-8 friendly, but no
//! token kind itself is Unicode-aware.

use std::fmt;

/// Token kinds.  Every variant that carries data keeps its payload; the rest
/// are fixed punctuation / keywords.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    /// Decimal integer literal.
    Int(i64),
    /// Identifier or keyword-shaped word.
    Ident(String),

    // keywords
    Function,
    Let,
    Mut,
    If,
    Else,
    While,
    Return,
    True,
    False,
    Load,
    Store,

    // punctuation and operators
    Dollar,
    LBracket,
    RBracket,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Semi,
    Comma,
    Colon,
    Dot,
    Arrow,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    EqEq,
    Bang,
    BangEq,
    Lt,
    Le,
    Gt,
    Ge,
    AmpAmp,
    PipePipe,

    Eof,
}

/// A token together with its byte span in the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub tok: Tok,
    pub start: usize,
    pub end: usize,
}

/// Lexing / parsing error.  `pos` is a byte offset into the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub msg: String,
    pub pos: usize,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error at byte {}: {}", self.pos, self.msg)
    }
}

impl std::error::Error for Error {}

fn is_ident_start(b: u8) -> bool {
    b == b'_' || b.is_ascii_alphabetic() || b >= 0x80
}

fn is_ident_continue(b: u8) -> bool {
    is_ident_start(b) || b.is_ascii_digit()
}

/// Tokenize `src` completely, returning every token including a final `Eof`.
pub fn tokenize(src: &str) -> Result<Vec<Token>, Error> {
    let bytes = src.as_bytes();
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        // whitespace
        if b == b' ' || b == b'\t' || b == b'\r' || b == b'\n' {
            i += 1;
            continue;
        }
        // line comment
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // block comment
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            let mut closed = false;
            while i < bytes.len() {
                if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                    i += 2;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err(Error {
                    msg: "unterminated block comment".to_string(),
                    pos: start,
                });
            }
            continue;
        }
        // hash comment (used by the IR text form and by example files)
        if b == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // number
        if b.is_ascii_digit() {
            let start = i;
            let mut val: i64 = 0;
            let mut overflow = false;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                let d = (bytes[i] - b'0') as i64;
                match val.checked_mul(10).and_then(|v| v.checked_add(d)) {
                    Some(v) => val = v,
                    None => overflow = true,
                }
                i += 1;
            }
            if is_ident_continue(if i < bytes.len() { bytes[i] } else { 0 }) && i < bytes.len()
                && is_ident_start(bytes[i])
            {
                // e.g. `123abc` -- reject rather than silently splitting.
                while i < bytes.len() && is_ident_continue(bytes[i]) {
                    i += 1;
                }
                return Err(Error {
                    msg: "malformed number literal".to_string(),
                    pos: start,
                });
            }
            if overflow {
                return Err(Error {
                    msg: "integer literal out of i64 range".to_string(),
                    pos: start,
                });
            }
            out.push(Token {
                tok: Tok::Int(val),
                start,
                end: i,
            });
            continue;
        }
        // identifier / keyword
        if is_ident_start(b) {
            let start = i;
            while i < bytes.len() && is_ident_continue(bytes[i]) {
                i += 1;
            }
            let text = &src[start..i];
            let tok = match text {
                "function" => Tok::Function,
                "let" => Tok::Let,
                "mut" => Tok::Mut,
                "if" => Tok::If,
                "else" => Tok::Else,
                "while" => Tok::While,
                "return" => Tok::Return,
                "true" => Tok::True,
                "false" => Tok::False,
                "load" => Tok::Load,
                "store" => Tok::Store,
                _ => Tok::Ident(text.to_string()),
            };
            out.push(Token {
                tok,
                start,
                end: i,
            });
            continue;
        }
        // two-character operators
        if i + 1 < bytes.len() {
            let two = &src[i..i + 2];
            let t = match two {
                "->" => Some(Tok::Arrow),
                "==" => Some(Tok::EqEq),
                "!=" => Some(Tok::BangEq),
                "<=" => Some(Tok::Le),
                ">=" => Some(Tok::Ge),
                "&&" => Some(Tok::AmpAmp),
                "||" => Some(Tok::PipePipe),
                _ => None,
            };
            if let Some(tok) = t {
                out.push(Token {
                    tok,
                    start: i,
                    end: i + 2,
                });
                i += 2;
                continue;
            }
        }
        // single-character tokens
        let tok = match b {
            b'$' => Tok::Dollar,
            b'[' => Tok::LBracket,
            b']' => Tok::RBracket,
            b'(' => Tok::LParen,
            b')' => Tok::RParen,
            b'{' => Tok::LBrace,
            b'}' => Tok::RBrace,
            b';' => Tok::Semi,
            b',' => Tok::Comma,
            b':' => Tok::Colon,
            b'.' => Tok::Dot,
            b'+' => Tok::Plus,
            b'-' => Tok::Minus,
            b'*' => Tok::Star,
            b'/' => Tok::Slash,
            b'%' => Tok::Percent,
            b'=' => Tok::Eq,
            b'!' => Tok::Bang,
            b'<' => Tok::Lt,
            b'>' => Tok::Gt,
            _ => {
                return Err(Error {
                    msg: format!("unexpected byte 0x{:02x}", b),
                    pos: i,
                })
            }
        };
        out.push(Token {
            tok,
            start: i,
            end: i + 1,
        });
        i += 1;
    }
    out.push(Token {
        tok: Tok::Eof,
        start: bytes.len(),
        end: bytes.len(),
    });
    Ok(out)
}

/// Cursor over a token slice with convenience helpers used by both parsers.
pub struct Cursor {
    toks: Vec<Token>,
    pos: usize,
}

impl Cursor {
    pub fn new(toks: Vec<Token>) -> Self {
        Cursor { toks, pos: 0 }
    }

    pub fn peek(&self) -> &Tok {
        &self.toks[self.pos.min(self.toks.len() - 1)].tok
    }

    pub fn peek_at(&self, n: usize) -> &Tok {
        let i = (self.pos + n).min(self.toks.len() - 1);
        &self.toks[i].tok
    }

    pub fn pos(&self) -> usize {
        self.toks[self.pos.min(self.toks.len() - 1)].start
    }

    pub fn bump(&mut self) -> Tok {
        let t = self.toks[self.pos.min(self.toks.len() - 1)].tok.clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    pub fn at(&self, t: &Tok) -> bool {
        self.peek() == t
    }

    pub fn eat(&mut self, t: &Tok) -> bool {
        if self.at(t) {
            self.bump();
            true
        } else {
            false
        }
    }

    pub fn expect(&mut self, t: &Tok, what: &str) -> Result<(), Error> {
        if self.eat(t) {
            Ok(())
        } else {
            Err(Error {
                msg: format!("expected {}, found {}", what, describe(self.peek())),
                pos: self.pos(),
            })
        }
    }
}

/// Human-readable description of a token kind (used in error messages).
pub fn describe(t: &Tok) -> String {
    match t {
        Tok::Int(v) => format!("integer `{}`", v),
        Tok::Ident(s) => format!("identifier `{}`", s),
        Tok::Eof => "end of input".to_string(),
        other => format!("`{}`", tok_punct(other)),
    }
}

/// Canonical spelling of a punctuation / keyword token (used when re-printing).
pub fn tok_punct(t: &Tok) -> String {
    let s = match t {
        Tok::Int(v) => return v.to_string(),
        Tok::Ident(s) => return s.clone(),
        Tok::Function => "function",
        Tok::Let => "let",
        Tok::Mut => "mut",
        Tok::If => "if",
        Tok::Else => "else",
        Tok::While => "while",
        Tok::Return => "return",
        Tok::True => "true",
        Tok::False => "false",
        Tok::Load => "load",
        Tok::Store => "store",
        Tok::Dollar => "$",
        Tok::LBracket => "[",
        Tok::RBracket => "]",
        Tok::LParen => "(",
        Tok::RParen => ")",
        Tok::LBrace => "{",
        Tok::RBrace => "}",
        Tok::Semi => ";",
        Tok::Comma => ",",
        Tok::Colon => ":",
        Tok::Dot => ".",
        Tok::Arrow => "->",
        Tok::Plus => "+",
        Tok::Minus => "-",
        Tok::Star => "*",
        Tok::Slash => "/",
        Tok::Percent => "%",
        Tok::Eq => "=",
        Tok::EqEq => "==",
        Tok::Bang => "!",
        Tok::BangEq => "!=",
        Tok::Lt => "<",
        Tok::Le => "<=",
        Tok::Gt => ">",
        Tok::Ge => ">=",
        Tok::AmpAmp => "&&",
        Tok::PipePipe => "||",
        Tok::Eof => "<eof>",
    };
    s.to_string()
}
