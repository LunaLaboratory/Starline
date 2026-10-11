//! # parser - recursive descent parser for the `kal` toy language
//!
//! The grammar over binary operators is handled with precedence climbing, which
//! keeps `<` looser than `+`/`-` looser than `*`/`/` without writing out one
//! function per precedence level. See `SPEC.md` for the grammar itself.

use crate::ast::{BinOp, Expr, Prototype, TopLevel};
use crate::lexer::{Tok, Token};
use std::fmt;

/// Parsing failed. `line` is 1-based.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based source line the failure was detected on.
    pub line: usize,
    /// Human-readable explanation.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0 }
    }

    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn line(&self) -> usize {
        self.toks[self.pos].line
    }

    fn bump(&mut self) -> Tok {
        let t = self.toks[self.pos].tok.clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn err<T>(&self, message: impl Into<String>) -> Result<T, ParseError> {
        Err(ParseError {
            line: self.line(),
            message: message.into(),
        })
    }

    fn eat_sym(&mut self, c: char) -> Result<(), ParseError> {
        if *self.peek() == Tok::Sym(c) {
            self.bump();
            Ok(())
        } else {
            self.err(format!("expected `{c}`, found {}", self.peek()))
        }
    }

    fn eat_ident(&mut self, word: &str) -> Result<(), ParseError> {
        if let Tok::Ident(s) = self.peek() {
            if s == word {
                self.bump();
                return Ok(());
            }
        }
        self.err(format!("expected `{word}`, found {}", self.peek()))
    }

    /// Consumes an identifier, rejecting reserved words.
    fn ident(&mut self, what: &str) -> Result<String, ParseError> {
        match self.peek().clone() {
            Tok::Ident(s) if !crate::lexer::KEYWORDS.contains(&s.as_str()) => {
                self.bump();
                Ok(s)
            }
            other => self.err(format!("expected {what}, found {other}")),
        }
    }

    fn is_keyword(&self, word: &str) -> bool {
        matches!(self.peek(), Tok::Ident(s) if s == word)
    }

    // ---- top level -------------------------------------------------------

    fn parse_top(&mut self) -> Result<TopLevel, ParseError> {
        if self.is_keyword("def") {
            self.bump();
            let proto = self.prototype()?;
            let body = self.expr()?;
            self.optional_semicolon();
            Ok(TopLevel::Def { proto, body })
        } else if self.is_keyword("extern") {
            self.bump();
            let proto = self.prototype()?;
            self.optional_semicolon();
            Ok(TopLevel::Extern(proto))
        } else {
            let e = self.expr()?;
            self.eat_sym(';')?;
            Ok(TopLevel::Expr(e))
        }
    }

    /// A `;` is required after a top-level *expression* (so a REPL knows where
    /// the expression ends) but only tolerated after `def` and `extern`, whose
    /// bodies are already self-delimiting.
    fn optional_semicolon(&mut self) {
        if *self.peek() == Tok::Sym(';') {
            self.bump();
        }
    }

    fn prototype(&mut self) -> Result<Prototype, ParseError> {
        let name = self.ident("function name")?;
        self.eat_sym('(')?;
        let mut args = Vec::new();
        if *self.peek() != Tok::Sym(')') {
            loop {
                args.push(self.ident("parameter name")?);
                if *self.peek() == Tok::Sym(',') {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        self.eat_sym(')')?;
        Ok(Prototype { name, args })
    }

    // ---- expressions -----------------------------------------------------

    fn expr(&mut self) -> Result<Expr, ParseError> {
        let primary = self.primary()?;
        self.bin_rhs(0, primary)
    }

    /// Precedence climbing: `min_prec` is the smallest binding power still
    /// allowed to grab `lhs`.
    fn bin_rhs(&mut self, min_prec: u8, mut lhs: Expr) -> Result<Expr, ParseError> {
        loop {
            let op = match self.peek() {
                Tok::Sym('+') => BinOp::Add,
                Tok::Sym('-') => BinOp::Sub,
                Tok::Sym('*') => BinOp::Mul,
                Tok::Sym('/') => BinOp::Div,
                Tok::Sym('<') => BinOp::Lt,
                _ => return Ok(lhs),
            };
            if op.precedence() < min_prec {
                return Ok(lhs);
            }
            self.bump();
            let primary = self.primary()?;
            // `prec + 1` makes the operators left associative.
            let rhs = self.bin_rhs(op.precedence() + 1, primary)?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        match self.peek().clone() {
            Tok::Number(n) => {
                self.bump();
                Ok(Expr::Number(n))
            }
            Tok::Ident(name) => {
                if crate::lexer::KEYWORDS.contains(&name.as_str()) {
                    return self.keyword_primary(&name);
                }
                self.bump();
                if *self.peek() == Tok::Sym('(') {
                    self.bump();
                    let mut args = Vec::new();
                    if *self.peek() != Tok::Sym(')') {
                        loop {
                            args.push(self.expr()?);
                            if *self.peek() == Tok::Sym(',') {
                                self.bump();
                            } else {
                                break;
                            }
                        }
                    }
                    self.eat_sym(')')?;
                    Ok(Expr::Call(name, args))
                } else {
                    Ok(Expr::Variable(name))
                }
            }
            Tok::Sym('(') => {
                self.bump();
                let e = self.expr()?;
                self.eat_sym(')')?;
                Ok(e)
            }
            other => self.err(format!("expected expression, found {other}")),
        }
    }

    fn keyword_primary(&mut self, word: &str) -> Result<Expr, ParseError> {
        self.bump();
        match word {
            "if" => {
                let cond = self.expr()?;
                self.eat_ident("then")?;
                let then = self.expr()?;
                self.eat_ident("else")?;
                let els = self.expr()?;
                Ok(Expr::If(Box::new(cond), Box::new(then), Box::new(els)))
            }
            "for" => {
                let var = self.ident("loop variable")?;
                self.eat_sym('=')?;
                let start = self.expr()?;
                self.eat_sym(',')?;
                let end = self.expr()?;
                let step = if *self.peek() == Tok::Sym(',') {
                    self.bump();
                    Some(Box::new(self.expr()?))
                } else {
                    None
                };
                self.eat_ident("in")?;
                let body = self.expr()?;
                Ok(Expr::For {
                    var,
                    start: Box::new(start),
                    end: Box::new(end),
                    step,
                    body: Box::new(body),
                })
            }
            "var" => {
                let mut vars = Vec::new();
                loop {
                    let name = self.ident("variable name")?;
                    self.eat_sym('=')?;
                    let init = self.expr()?;
                    vars.push((name, init));
                    if *self.peek() == Tok::Sym(',') {
                        self.bump();
                    } else {
                        break;
                    }
                }
                self.eat_ident("in")?;
                let body = self.expr()?;
                Ok(Expr::Var {
                    vars,
                    body: Box::new(body),
                })
            }
            // `def`/`extern` are only meaningful at top level.
            other => self.err(format!("`{other}` is not valid in an expression")),
        }
    }

    // ---- driver ----------------------------------------------------------

    fn parse_program(&mut self) -> Result<Vec<TopLevel>, ParseError> {
        let mut out = Vec::new();
        while *self.peek() != Tok::Eof {
            out.push(self.parse_top()?);
        }
        Ok(out)
    }
}

/// Parses a whole program.
pub fn parse(src: &str) -> Result<Vec<TopLevel>, ParseError> {
    let toks = crate::lexer::lex(src).map_err(|e| ParseError {
        line: e.line,
        message: e.message,
    })?;
    Parser::new(toks).parse_program()
}

/// Parses a single expression (handy for tests and for `llvmmini -e`).
pub fn parse_expr(src: &str) -> Result<Expr, ParseError> {
    let mut p = Parser::new(
        crate::lexer::lex(src).map_err(|e| ParseError {
            line: e.line,
            message: e.message,
        })?,
    );
    let e = p.expr()?;
    if *p.peek() != Tok::Eof {
        return p.err(format!("trailing input: {}", p.peek()));
    }
    Ok(e)
}
