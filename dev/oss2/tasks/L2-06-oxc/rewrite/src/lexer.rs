//! Hand-written lexer for the `oxcmini` JavaScript subset.
//!
//! The lexer is a plain character scanner that stores **all** tokens in a
//! vector, which lets the parser look ahead arbitrarily far (needed for arrow
//! functions) without a streaming token abstraction.
//!
//! Not supported here (out of scope for `oxcmini`, see `SPEC.md`): regular
//! expression literals, template literal *substitutions* and the `BigInt` `n`
//! suffix. Meeting any of them is a hard error instead of a silent mis-parse.

use crate::ast::Span;
use crate::error::{OxcError, Result};

/// Punctuation and operator tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Punct {
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `;`
    Semi,
    /// `,`
    Comma,
    /// `.`
    Dot,
    /// `...`
    DotDotDot,
    /// `:`
    Colon,
    /// `?`
    Question,
    /// `?.`
    QuestionDot,
    /// `=>`
    Arrow,
    /// `=`
    Eq,
    /// `==`
    EqEq,
    /// `===`
    EqEqEq,
    /// `!`
    Bang,
    /// `!=`
    NotEq,
    /// `!==`
    NotEqEq,
    /// `<`
    Lt,
    /// `<=`
    LtEq,
    /// `>`
    Gt,
    /// `>=`
    GtEq,
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `++`
    PlusPlus,
    /// `--`
    MinusMinus,
    /// `*`
    Star,
    /// `**`
    StarStar,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `&&`
    Amp,
    /// `||`
    Pipe,
    /// `??`
    QuestionQuestion,
    /// `&`
    And,
    /// `|`
    Or,
    /// `^`
    Caret,
    /// `~`
    Tilde,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `>>>`
    UShr,
    /// `+=`
    PlusEq,
    /// `-=`
    MinusEq,
    /// `*=`
    StarEq,
    /// `/=`
    SlashEq,
    /// `%=`
    PercentEq,
    /// `**=`
    StarStarEq,
    /// `<<=`
    ShlEq,
    /// `>>=`
    ShrEq,
    /// `>>>=`
    UShrEq,
    /// `&=`
    AndEq,
    /// `|=`
    OrEq,
    /// `^=`
    CaretEq,
    /// `&&=`
    AmpEq,
    /// `||=`
    PipeEq,
    /// `??=`
    QuestionQuestionEq,
}

impl Punct {
    /// Source spelling of the operator.
    pub fn as_str(&self) -> &'static str {
        match self {
            Punct::LParen => "(",
            Punct::RParen => ")",
            Punct::LBrace => "{",
            Punct::RBrace => "}",
            Punct::LBracket => "[",
            Punct::RBracket => "]",
            Punct::Semi => ";",
            Punct::Comma => ",",
            Punct::Dot => ".",
            Punct::DotDotDot => "...",
            Punct::Colon => ":",
            Punct::Question => "?",
            Punct::QuestionDot => "?.",
            Punct::Arrow => "=>",
            Punct::Eq => "=",
            Punct::EqEq => "==",
            Punct::EqEqEq => "===",
            Punct::Bang => "!",
            Punct::NotEq => "!=",
            Punct::NotEqEq => "!==",
            Punct::Lt => "<",
            Punct::LtEq => "<=",
            Punct::Gt => ">",
            Punct::GtEq => ">=",
            Punct::Plus => "+",
            Punct::Minus => "-",
            Punct::PlusPlus => "++",
            Punct::MinusMinus => "--",
            Punct::Star => "*",
            Punct::StarStar => "**",
            Punct::Slash => "/",
            Punct::Percent => "%",
            Punct::Amp => "&&",
            Punct::Pipe => "||",
            Punct::QuestionQuestion => "??",
            Punct::And => "&",
            Punct::Or => "|",
            Punct::Caret => "^",
            Punct::Tilde => "~",
            Punct::Shl => "<<",
            Punct::Shr => ">>",
            Punct::UShr => ">>>",
            Punct::PlusEq => "+=",
            Punct::MinusEq => "-=",
            Punct::StarEq => "*=",
            Punct::SlashEq => "/=",
            Punct::PercentEq => "%=",
            Punct::StarStarEq => "**=",
            Punct::ShlEq => "<<=",
            Punct::ShrEq => ">>=",
            Punct::UShrEq => ">>>=",
            Punct::AndEq => "&=",
            Punct::OrEq => "|=",
            Punct::CaretEq => "^=",
            Punct::AmpEq => "&&=",
            Punct::PipeEq => "||=",
            Punct::QuestionQuestionEq => "??=",
        }
    }
}

/// What a token is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// Identifier or keyword (the parser inspects the text).
    Ident,
    /// Numeric literal.
    Num,
    /// String literal (also produced for substitution-free templates).
    Str,
    /// Operator or punctuation.
    Punct(Punct),
    /// End of input.
    Eof,
}

/// A lexical token with its span and whether a line terminator preceded it
/// (needed for restricted productions such as `return` and for the
/// statement-terminating semicolon rules).
#[derive(Debug, Clone, Copy)]
pub struct Token {
    /// Token kind.
    pub kind: TokenKind,
    /// Span of the token.
    pub span: Span,
    /// Whether a line terminator appears between the previous token and this.
    pub newline_before: bool,
    /// Index into [`Lexed::values`] for `Num`/`Str` tokens.
    pub value: Option<u32>,
}

impl Token {
    /// Operator text, for punctuation tokens.
    pub fn punct(&self) -> Option<Punct> {
        match self.kind {
            TokenKind::Punct(p) => Some(p),
            _ => None,
        }
    }

    /// Whether the token is the given operator.
    pub fn is_punct(&self, p: Punct) -> bool {
        matches!(self.kind, TokenKind::Punct(got) if got == p)
    }
}

/// Decoded payload of a number/string token.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenValue {
    /// Numeric value.
    Num(f64),
    /// Decoded string value.
    Str(String),
}

/// Result of tokenising: the token vector (always ending with `Eof`) plus the
/// decoded literal values, referenced by [`Token::value`].
pub struct Lexed {
    /// Tokens, the last one is `Eof`.
    pub tokens: Vec<Token>,
    /// Decoded literal values.
    pub values: Vec<TokenValue>,
}

/// Punctuation, longest match first (so `===` wins over `==`).
const PUNCTS: &[(&str, Punct)] = &[
    (">>>=", Punct::UShrEq),
    (">>>", Punct::UShr),
    ("===", Punct::EqEqEq),
    ("!==", Punct::NotEqEq),
    ("**=", Punct::StarStarEq),
    ("<<=", Punct::ShlEq),
    (">>=", Punct::ShrEq),
    ("&&=", Punct::AmpEq),
    ("||=", Punct::PipeEq),
    ("??=", Punct::QuestionQuestionEq),
    ("...", Punct::DotDotDot),
    ("=>", Punct::Arrow),
    ("==", Punct::EqEq),
    ("!=", Punct::NotEq),
    ("<=", Punct::LtEq),
    (">=", Punct::GtEq),
    ("&&", Punct::Amp),
    ("||", Punct::Pipe),
    ("??", Punct::QuestionQuestion),
    ("?.", Punct::QuestionDot),
    ("++", Punct::PlusPlus),
    ("--", Punct::MinusMinus),
    ("**", Punct::StarStar),
    ("<<", Punct::Shl),
    (">>", Punct::Shr),
    ("+=", Punct::PlusEq),
    ("-=", Punct::MinusEq),
    ("*=", Punct::StarEq),
    ("/=", Punct::SlashEq),
    ("%=", Punct::PercentEq),
    ("&=", Punct::AndEq),
    ("|=", Punct::OrEq),
    ("^=", Punct::CaretEq),
    ("(", Punct::LParen),
    (")", Punct::RParen),
    ("{", Punct::LBrace),
    ("}", Punct::RBrace),
    ("[", Punct::LBracket),
    ("]", Punct::RBracket),
    (";", Punct::Semi),
    (",", Punct::Comma),
    (":", Punct::Colon),
    (".", Punct::Dot),
    ("?", Punct::Question),
    ("+", Punct::Plus),
    ("-", Punct::Minus),
    ("*", Punct::Star),
    ("/", Punct::Slash),
    ("%", Punct::Percent),
    ("<", Punct::Lt),
    (">", Punct::Gt),
    ("=", Punct::Eq),
    ("!", Punct::Bang),
    ("~", Punct::Tilde),
    ("&", Punct::And),
    ("|", Punct::Or),
    ("^", Punct::Caret),
];

/// Is `c` a JS identifier start character? (Non-ASCII is accepted so that
/// identifiers containing non-ASCII names do not break lexing; full Unicode
/// identifier semantics are out of scope.)
pub fn is_ident_start(c: char) -> bool {
    c == '_' || c == '$' || c.is_ascii_alphabetic() || (c as u32) > 0x7f
}

/// Is `c` a JS identifier continue character?
pub fn is_ident_part(c: char) -> bool {
    is_ident_start(c) || c.is_ascii_digit()
}

/// Is `c` a JS line terminator?
fn is_line_terminator(c: char) -> bool {
    c == '\n' || c == '\r' || c == '\u{2028}' || c == '\u{2029}'
}

/// Tokenises `source` into a token vector terminated by `Eof`.
pub fn tokenize(source: &str) -> Result<Lexed> {
    Lexer {
        bytes: source.as_bytes(),
        source,
        pos: 0,
        line: 1,
        col: 1,
        tokens: Vec::new(),
        values: Vec::new(),
        newline_before: false,
    }
    .run()
}

/// The lexer state.
struct Lexer<'a> {
    source: &'a str,
    bytes: &'a [u8],
    /// Byte offset of the next character to read.
    pos: usize,
    /// Current line (1-based).
    line: u32,
    /// Current column, in characters (1-based).
    col: u32,
    tokens: Vec<Token>,
    values: Vec<TokenValue>,
    /// Set while a line terminator has been consumed since the last token.
    newline_before: bool,
}

impl<'a> Lexer<'a> {
    fn run(mut self) -> Result<Lexed> {
        while self.pos < self.source.len() {
            let c = self.current_char();
            let span = self.here();

            if c.is_whitespace() {
                self.bump();
                continue;
            }
            if c == '/' && self.byte_at(1) == Some(b'/') {
                self.line_comment();
                continue;
            }
            if c == '/' && self.byte_at(1) == Some(b'*') {
                self.block_comment()?;
                continue;
            }

            if c == '"' || c == '\'' {
                self.string(c)?;
                continue;
            }
            if c == '`' {
                self.template()?;
                continue;
            }
            if c.is_ascii_digit() || (c == '.' && self.byte_at(1).is_some_and(|b: u8| b.is_ascii_digit())) {
                self.number()?;
                continue;
            }
            if is_ident_start(c) {
                self.ident();
                continue;
            }

            let mut matched = None;
            for (text, punct) in PUNCTS {
                if self.source[self.pos..].starts_with(text) {
                    matched = Some((text.len(), *punct));
                    break;
                }
            }
            match matched {
                Some((len, punct)) => {
                    for _ in 0..len {
                        self.bump();
                    }
                    self.emit(TokenKind::Punct(punct), span, None);
                }
                None => return Err(self.error("unexpected character", span)),
            }
        }

        let span = self.here();
        self.emit(TokenKind::Eof, span, None);
        Ok(Lexed { tokens: self.tokens, values: self.values })
    }

    /// Span at the current position.
    fn here(&self) -> Span {
        Span { start: self.pos as u32, end: self.pos as u32, line: self.line, col: self.col }
    }

    fn error(&self, message: &str, span: Span) -> OxcError {
        OxcError::new(message, span)
    }

    /// The character at the cursor (the cursor is never at EOF inside loops).
    fn current_char(&self) -> char {
        self.source[self.pos..].chars().next().expect("cursor inside source")
    }

    fn byte_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    /// Advances one character, tracking line/column.
    fn bump(&mut self) {
        let c = self.current_char();
        self.pos += c.len_utf8();
        if is_line_terminator(c) {
            self.line += 1;
            self.col = 1;
            self.newline_before = true;
        } else {
            self.col += 1;
        }
    }

    fn line_comment(&mut self) {
        while self.pos < self.source.len() && !is_line_terminator(self.current_char()) {
            self.bump();
        }
    }

    fn block_comment(&mut self) -> Result<()> {
        let span = self.here();
        self.bump();
        self.bump();
        loop {
            if self.pos >= self.source.len() {
                return Err(self.error("unterminated block comment", span));
            }
            if self.current_char() == '*' && self.byte_at(1) == Some(b'/') {
                self.bump();
                self.bump();
                break;
            }
            self.bump();
        }
        Ok(())
    }

    fn ident(&mut self) {
        let span = self.here();
        while self.pos < self.source.len() && is_ident_part(self.current_char()) {
            self.bump();
        }
        self.emit(TokenKind::Ident, span, None);
    }

    fn string(&mut self, quote: char) -> Result<()> {
        let span = self.here();
        self.bump();
        let mut value = String::new();
        loop {
            if self.pos >= self.source.len() {
                return Err(self.error("unterminated string literal", span));
            }
            let c = self.current_char();
            if c == quote {
                self.bump();
                break;
            }
            if is_line_terminator(c) {
                return Err(self.error("unterminated string literal", span));
            }
            if c == '\\' {
                self.escape(&mut value)?;
                continue;
            }
            self.bump();
            value.push(c);
        }
        self.emit(TokenKind::Str, span, Some(TokenValue::Str(value)));
        Ok(())
    }

    /// Template literals without `${...}` substitutions become strings;
    /// substitutions are rejected.
    fn template(&mut self) -> Result<()> {
        let span = self.here();
        self.bump();
        let mut value = String::new();
        loop {
            if self.pos >= self.source.len() {
                return Err(self.error("unterminated template literal", span));
            }
            let c = self.current_char();
            if c == '`' {
                self.bump();
                break;
            }
            if c == '$' && self.byte_at(1) == Some(b'{') {
                return Err(self.error(
                    "template literal substitutions are not supported by oxcmini",
                    span,
                ));
            }
            if is_line_terminator(c) {
                self.bump();
                value.push('\n');
                continue;
            }
            if c == '\\' {
                self.escape(&mut value)?;
                continue;
            }
            self.bump();
            value.push(c);
        }
        self.emit(TokenKind::Str, span, Some(TokenValue::Str(value)));
        Ok(())
    }

    /// Reads one escape sequence (the backslash is at the cursor) and appends
    /// the decoded character to `out`.
    fn escape(&mut self, out: &mut String) -> Result<()> {
        let span = self.here();
        self.bump(); // backslash
        if self.pos >= self.source.len() {
            return Err(self.error("unterminated escape sequence", span));
        }
        let c = self.current_char();
        self.bump();
        match c {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            'b' => out.push('\u{8}'),
            'f' => out.push('\u{c}'),
            'v' => out.push('\u{b}'),
            '0' if !self.byte_at(0).is_some_and(|b: u8| b.is_ascii_digit()) => out.push('\0'),
            'x' => {
                let code = self.read_hex(2, span)?;
                out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
            }
            'u' => {
                let code = if self.byte_at(0) == Some(b'{') {
                    self.bump();
                    let start = self.pos;
                    while self.pos < self.source.len() && self.bytes[self.pos] != b'}' {
                        self.bump();
                    }
                    let text = &self.source[start..self.pos];
                    if self.byte_at(0) == Some(b'}') {
                        self.bump();
                    }
                    u32::from_str_radix(text, 16)
                        .map_err(|_| self.error("invalid unicode escape", span))?
                } else {
                    self.read_hex(4, span)?
                };
                out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
            }
            '\r' => {
                if self.byte_at(0) == Some(b'\n') {
                    self.bump();
                }
            }
            '\n' | '\u{2028}' | '\u{2029}' => {}
            other => out.push(other),
        }
        Ok(())
    }

    fn read_hex(&mut self, count: usize, span: Span) -> Result<u32> {
        let mut value = 0u32;
        for _ in 0..count {
            let byte = self
                .byte_at(0)
                .ok_or_else(|| self.error("incomplete hex escape", span))?;
            let digit = (byte as char)
                .to_digit(16)
                .ok_or_else(|| self.error("invalid hex escape", span))?;
            value = value * 16 + digit;
            self.bump();
        }
        Ok(value)
    }

    fn number(&mut self) -> Result<()> {
        let span = self.here();
        let start = self.pos;
        let rest = &self.source[start..];

        let radix = if rest.starts_with("0x") || rest.starts_with("0X") {
            16
        } else if rest.starts_with("0o") || rest.starts_with("0O") {
            8
        } else if rest.starts_with("0b") || rest.starts_with("0B") {
            2
        } else {
            10
        };

        if radix == 10 {
            self.scan_digits();
            // A '.' is part of the literal only when a digit follows, so that
            // `1.toString()` still lexes as `1` `.` `toString`.
            if self.byte_at(0) == Some(b'.') && self.byte_at(1).is_some_and(|b: u8| b.is_ascii_digit()) {
                self.bump();
                self.scan_digits();
            }
            if matches!(self.byte_at(0), Some(b'e') | Some(b'E')) {
                let save = self.pos;
                self.bump();
                if matches!(self.byte_at(0), Some(b'+') | Some(b'-')) {
                    self.bump();
                }
                if !self.byte_at(0).is_some_and(|b: u8| b.is_ascii_digit()) {
                    self.pos = save;
                } else {
                    self.scan_digits();
                }
            }
        } else {
            for _ in 0..2 {
                self.bump();
            }
            while self.pos < self.source.len() {
                let c = self.current_char();
                let keep = match radix {
                    16 => c.is_ascii_hexdigit() || c == '_',
                    8 => ('0'..='7').contains(&c) || c == '_',
                    _ => c == '0' || c == '1' || c == '_',
                };
                if !keep {
                    break;
                }
                self.bump();
            }
        }

        if self.byte_at(0) == Some(b'n') {
            return Err(self.error("BigInt literals are not supported by oxcmini", span));
        }

        let text = &self.source[start..self.pos];
        let value = parse_number(text).ok_or_else(|| self.error("invalid number literal", span))?;
        self.emit(TokenKind::Num, span, Some(TokenValue::Num(value)));
        Ok(())
    }

    /// Consumes a run of decimal digits (and `_` separators).
    fn scan_digits(&mut self) {
        while self.pos < self.source.len() {
            let c = self.current_char();
            if c.is_ascii_digit() || c == '_' {
                self.bump();
            } else {
                break;
            }
        }
    }

    /// Appends a token spanning `span.start..self.pos`, tracking the
    /// newline flag that has accumulated since the previous token.
    fn emit(&mut self, kind: TokenKind, span: Span, value: Option<TokenValue>) {
        let value_index = match value {
            Some(v) => {
                self.values.push(v);
                Some((self.values.len() - 1) as u32)
            }
            None => None,
        };
        let newline_before = self.newline_before;
        self.newline_before = false;
        self.tokens.push(Token {
            kind,
            span: Span { start: span.start, end: self.pos as u32, line: span.line, col: span.col },
            newline_before,
            value: value_index,
        });
    }
}

/// Decodes a numeric literal (decimal, `0x`, `0o`, `0b`, `_` separators).
fn parse_number(text: &str) -> Option<f64> {
    let cleaned: String = text.chars().filter(|c| *c != '_').collect();
    if let Some(hex) = cleaned.strip_prefix("0x").or_else(|| cleaned.strip_prefix("0X")) {
        return i64::from_str_radix(hex, 16).ok().map(|v| v as f64);
    }
    if let Some(oct) = cleaned.strip_prefix("0o").or_else(|| cleaned.strip_prefix("0O")) {
        return i64::from_str_radix(oct, 8).ok().map(|v| v as f64);
    }
    if let Some(bin) = cleaned.strip_prefix("0b").or_else(|| cleaned.strip_prefix("0B")) {
        return i64::from_str_radix(bin, 2).ok().map(|v| v as f64);
    }
    cleaned.parse::<f64>().ok()
}
