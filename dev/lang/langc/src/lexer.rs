//! Lang字句解析器 (v0.1)。
//!
//! SYNTAX.mdの規則を実装する: 改行終端、行継続 (括弧未閉・行末演算子)、`//` コメント。
//! `*` は字句としては受理するが、構文解析で拒否する (Langに `*` はない)。

use std::fmt;

/// トークン種別。
#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Fn,
    Let,
    Mut,
    If,
    Else,
    While,
    For,
    In,
    Return,
    Struct,
    Law,
    Unsafe,
    Par,
    Enum,
    Match,
    Ident(String),
    IntLit(i64),
    FloatLit(f64),
    StrLit(String),
    CharLit(char),
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Dot,
    DotDot,
    Colon,
    Arrow,
    FatArrow,
    Assign,
    Eq,
    BangEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    AndAnd,
    OrOr,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Question,
    Bang,
    Amp,
    Newline,
    Eof,
}

/// 位置付きトークン。行・列は1始まり。
#[derive(Debug, Clone, PartialEq)]
pub struct SpTok {
    pub tok: Tok,
    pub line: usize,
    pub col: usize,
}

/// 字句エラー。
#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "lex error at {}:{}: {}", self.line, self.col, self.msg)
    }
}

impl std::error::Error for LexError {}

fn keyword(word: &str) -> Option<Tok> {
    let t = match word {
        "fn" => Tok::Fn,
        "let" => Tok::Let,
        "mut" => Tok::Mut,
        "if" => Tok::If,
        "else" => Tok::Else,
        "while" => Tok::While,
        "for" => Tok::For,
        "in" => Tok::In,
        "return" => Tok::Return,
        "struct" => Tok::Struct,
        "enum" => Tok::Enum,
        "match" => Tok::Match,
        "law" => Tok::Law,
        "unsafe" => Tok::Unsafe,
        "par" => Tok::Par,
        _ => return None,
    };
    Some(t)
}

/// 行末にこのトークンがある場合、次行へ継続する。
fn continues_line(t: &Tok) -> bool {
    matches!(
        t,
        Tok::Plus
            | Tok::Minus
            | Tok::Star
            | Tok::Slash
            | Tok::Percent
            | Tok::Assign
            | Tok::Eq
            | Tok::BangEq
            | Tok::Lt
            | Tok::Gt
            | Tok::LtEq
            | Tok::GtEq
            | Tok::AndAnd
            | Tok::OrOr
            | Tok::Amp
            | Tok::Bang
            | Tok::Dot
            | Tok::Comma
            | Tok::Colon
            | Tok::Arrow
            | Tok::FatArrow
            | Tok::Question
    )
}

struct Lexer<'a> {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    depth: usize,
    out: Vec<SpTok>,
    _src: &'a str,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            depth: 0,
            out: Vec::new(),
            _src: src,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek2(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn err(&self, msg: String) -> LexError {
        LexError {
            line: self.line,
            col: self.col,
            msg,
        }
    }

    fn push(&mut self, tok: Tok, line: usize, col: usize) {
        match tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => self.depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                self.depth = self.depth.saturating_sub(1)
            }
            _ => {}
        }
        self.out.push(SpTok { tok, line, col });
    }

    fn lex(mut self) -> Result<Vec<SpTok>, LexError> {
        while let Some(c) = self.peek() {
            let line = self.line;
            let col = self.col;
            match c {
                ' ' | '\t' | '\r' => {
                    self.bump();
                }
                '\n' => {
                    self.bump();
                    let continued = self.depth > 0
                        || self.out.last().is_some_and(|t| continues_line(&t.tok));
                    if !continued {
                        // 空行の連続Newlineはparser側でまとめるため、そのまま出す。
                        self.out.push(SpTok {
                            tok: Tok::Newline,
                            line,
                            col,
                        });
                    }
                }
                '/' if self.peek2() == Some('/') => {
                    while self.peek().is_some_and(|ch| ch != '\n') {
                        self.bump();
                    }
                }
                '"' => {
                    self.bump();
                    let mut s = String::new();
                    loop {
                        match self.bump() {
                            None => return Err(self.err("unterminated string".into())),
                            Some('\n') => {
                                return Err(self.err("unterminated string".into()));
                            }
                            Some('"') => break,
                            Some('\\') => match self.bump() {
                                Some('n') => s.push('\n'),
                                Some('t') => s.push('\t'),
                                Some('r') => s.push('\r'),
                                Some('"') => s.push('"'),
                                Some('\\') => s.push('\\'),
                                Some('0') => s.push('\0'),
                                Some(e) => {
                                    return Err(self.err(format!("bad escape \\{e}")));
                                }
                                None => {
                                    return Err(self.err("unterminated string".into()));
                                }
                            },
                            Some(ch) => s.push(ch),
                        }
                    }
                    self.push(Tok::StrLit(s), line, col);
                }
                '\'' => {
                    self.bump();
                    let ch = match self.bump() {
                        Some('\\') => match self.bump() {
                            Some('n') => '\n',
                            Some('t') => '\t',
                            Some('r') => '\r',
                            Some('\'') => '\'',
                            Some('\\') => '\\',
                            Some('0') => '\0',
                            Some(e) => {
                                return Err(self.err(format!("bad escape \\{e}")));
                            }
                            None => return Err(self.err("unterminated char".into())),
                        },
                        Some('\'') => return Err(self.err("empty char literal".into())),
                        Some('\n') | None => {
                            return Err(self.err("unterminated char".into()));
                        }
                        Some(ch) => ch,
                    };
                    match self.bump() {
                        Some('\'') => self.push(Tok::CharLit(ch), line, col),
                        _ => return Err(self.err("unterminated char".into())),
                    }
                }
                '0'..='9' => {
                    let mut num = String::new();
                    while self.peek().is_some_and(|ch| ch.is_ascii_digit() || ch == '_') {
                        num.push(self.bump().unwrap());
                    }
                    let clean: String = num.chars().filter(|&ch| ch != '_').collect();
                    if self.peek() == Some('.')
                        && self.peek2().is_some_and(|ch| ch.is_ascii_digit())
                    {
                        // 小数部。
                        num.push(self.bump().unwrap());
                        while self.peek().is_some_and(|ch| ch.is_ascii_digit() || ch == '_') {
                            num.push(self.bump().unwrap());
                        }
                        let clean: String =
                            num.chars().filter(|&ch| ch != '_').collect();
                        match clean.parse::<f64>() {
                            Ok(v) => self.push(Tok::FloatLit(v), line, col),
                            Err(_) => return Err(self.err("bad float".into())),
                        }
                    } else {
                        match clean.parse::<i64>() {
                            Ok(v) => self.push(Tok::IntLit(v), line, col),
                            Err(_) => return Err(self.err("bad integer".into())),
                        }
                    }
                }
                'A'..='Z' | 'a'..='z' | '_' => {
                    let mut word = String::new();
                    while self
                        .peek()
                        .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                    {
                        word.push(self.bump().unwrap());
                    }
                    let tok = keyword(&word).unwrap_or(Tok::Ident(word));
                    self.push(tok, line, col);
                }
                '(' => {
                    self.bump();
                    self.push(Tok::LParen, line, col);
                }
                ')' => {
                    self.bump();
                    self.push(Tok::RParen, line, col);
                }
                '{' => {
                    self.bump();
                    self.push(Tok::LBrace, line, col);
                }
                '}' => {
                    self.bump();
                    self.push(Tok::RBrace, line, col);
                }
                '[' => {
                    self.bump();
                    self.push(Tok::LBracket, line, col);
                }
                ']' => {
                    self.bump();
                    self.push(Tok::RBracket, line, col);
                }
                ',' => {
                    self.bump();
                    self.push(Tok::Comma, line, col);
                }
                '.' => {
                    self.bump();
                    if self.peek() == Some('.') {
                        self.bump();
                        self.push(Tok::DotDot, line, col);
                    } else {
                        self.push(Tok::Dot, line, col);
                    }
                }
                ':' => {
                    self.bump();
                    self.push(Tok::Colon, line, col);
                }
                '+' => {
                    self.bump();
                    self.push(Tok::Plus, line, col);
                }
                '%' => {
                    self.bump();
                    self.push(Tok::Percent, line, col);
                }
                '^' => {
                    self.bump();
                    self.push(Tok::Caret, line, col);
                }
                '?' => {
                    self.bump();
                    self.push(Tok::Question, line, col);
                }
                '!' => {
                    self.bump();
                    if self.peek() == Some('=') {
                        self.bump();
                        self.push(Tok::BangEq, line, col);
                    } else {
                        self.push(Tok::Bang, line, col);
                    }
                }
                '=' => {
                    self.bump();
                    if self.peek() == Some('=') {
                        self.bump();
                        self.push(Tok::Eq, line, col);
                    } else if self.peek() == Some('>') {
                        self.bump();
                        self.push(Tok::FatArrow, line, col);
                    } else {
                        self.push(Tok::Assign, line, col);
                    }
                }
                '<' => {
                    self.bump();
                    if self.peek() == Some('=') {
                        self.bump();
                        self.push(Tok::LtEq, line, col);
                    } else {
                        self.push(Tok::Lt, line, col);
                    }
                }
                '>' => {
                    self.bump();
                    if self.peek() == Some('=') {
                        self.bump();
                        self.push(Tok::GtEq, line, col);
                    } else {
                        self.push(Tok::Gt, line, col);
                    }
                }
                '-' => {
                    self.bump();
                    if self.peek() == Some('>') {
                        self.bump();
                        self.push(Tok::Arrow, line, col);
                    } else {
                        self.push(Tok::Minus, line, col);
                    }
                }
                '&' => {
                    self.bump();
                    if self.peek() == Some('&') {
                        self.bump();
                        self.push(Tok::AndAnd, line, col);
                    } else {
                        self.push(Tok::Amp, line, col);
                    }
                }
                '|' => {
                    self.bump();
                    if self.peek() == Some('|') {
                        self.bump();
                        self.push(Tok::OrOr, line, col);
                    } else {
                        return Err(self.err("unexpected `|` (use `||`)".into()));
                    }
                }
                '*' => {
                    self.bump();
                    self.push(Tok::Star, line, col);
                }
                '/' => {
                    self.bump();
                    self.push(Tok::Slash, line, col);
                }
                _ => {
                    return Err(self.err(format!("unexpected character `{c}`")));
                }
            }
        }
        let (line, col) = (self.line, self.col);
        self.push(Tok::Eof, line, col);
        Ok(self.out)
    }
}

/// ソースを字句解析する。
pub fn lex(src: &str) -> Result<Vec<SpTok>, LexError> {
    Lexer::new(src).lex()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Tok> {
        lex(src).unwrap().into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn fat_arrow_and_keywords() {
        let v = toks("enum Shape\nmatch x {\n    Point => 0\n}\n");
        assert!(v.contains(&Tok::Enum), "{v:?}");
        assert!(v.contains(&Tok::Match), "{v:?}");
        assert!(v.contains(&Tok::FatArrow), "{v:?}");
    }

    #[test]
    fn hello() {
        assert_eq!(
            toks("fn main()\n    print(\"hi\")\n"),
            vec![
                Tok::Fn,
                Tok::Ident("main".into()),
                Tok::LParen,
                Tok::RParen,
                Tok::Newline,
                Tok::Ident("print".into()),
                Tok::LParen,
                Tok::StrLit("hi".into()),
                Tok::RParen,
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn continuation_after_operator() {
        assert_eq!(
            toks("let x = 1 +\n    2\n"),
            vec![
                Tok::Let,
                Tok::Ident("x".into()),
                Tok::Assign,
                Tok::IntLit(1),
                Tok::Plus,
                Tok::IntLit(2),
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn continuation_inside_braces() {
        let v = toks("let p = Point {\n x: 1,\n}\n");
        assert_eq!(
            v,
            vec![
                Tok::Let,
                Tok::Ident("p".into()),
                Tok::Assign,
                Tok::Ident("Point".into()),
                Tok::LBrace,
                Tok::Ident("x".into()),
                Tok::Colon,
                Tok::IntLit(1),
                Tok::Comma,
                Tok::RBrace,
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn range_and_float() {
        assert_eq!(
            toks("0..n\n1.5\n"),
            vec![
                Tok::IntLit(0),
                Tok::DotDot,
                Tok::Ident("n".into()),
                Tok::Newline,
                Tok::FloatLit(1.5),
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn ref_mut_and_caret() {
        assert_eq!(
            toks("p: &mut Point\np^ = 1\n"),
            vec![
                Tok::Ident("p".into()),
                Tok::Colon,
                Tok::Amp,
                Tok::Mut,
                Tok::Ident("Point".into()),
                Tok::Newline,
                Tok::Ident("p".into()),
                Tok::Caret,
                Tok::Assign,
                Tok::IntLit(1),
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn comments_and_keywords() {
        let v = toks("// comment\nlet letter = 1 // trailing\n");
        assert_eq!(
            v,
            vec![
                Tok::Newline,
                Tok::Let,
                Tok::Ident("letter".into()),
                Tok::Assign,
                Tok::IntLit(1),
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn string_escape_and_char() {
        assert_eq!(
            toks("\"a\\n\" 'x'\n"),
            vec![
                Tok::StrLit("a\n".into()),
                Tok::CharLit('x'),
                Tok::Newline,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn errors() {
        assert!(lex("\"abc").is_err());
        assert!(lex("'ab'").is_err());
        assert!(lex("@").is_err());
        assert!(lex("|").is_err());
    }
}
