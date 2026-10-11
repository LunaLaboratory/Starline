//! Recursive-descent parser for the toy language (and for the IR text form,
//! which lives in `ir.rs` to keep the IR self-describing).

use super::ast::*;
use super::lexer::{self, Cursor, Error, Tok};

pub fn parse_program(src: &str) -> Result<Program, Error> {
    let mut p = Parser::new(src)?;
    p.program()
}

struct Parser {
    c: Cursor,
}

impl Parser {
    fn new(src: &str) -> Result<Self, Error> {
        let toks = lexer::tokenize(src)?;
        Ok(Parser { c: Cursor::new(toks) })
    }

    fn program(&mut self) -> Result<Program, Error> {
        let mut functions = Vec::new();
        while !self.c.at(&Tok::Eof) {
            functions.push(self.function()?);
        }
        Ok(Program { functions })
    }

    fn function(&mut self) -> Result<Function, Error> {
        self.c.expect(&Tok::Function, "`function`")?;
        let name = self.ident("function name")?;
        self.c.expect(&Tok::LParen, "`(`")?;
        let mut params = Vec::new();
        if !self.c.at(&Tok::RParen) {
            loop {
                params.push(self.ident("parameter name")?);
                if !self.c.eat(&Tok::Comma) {
                    break;
                }
            }
        }
        self.c.expect(&Tok::RParen, "`)`")?;
        self.c.expect(&Tok::LBrace, "`{`")?;
        let body = self.stmts(&[Tok::RBrace])?;
        self.c.expect(&Tok::RBrace, "`}`")?;
        Ok(Function { name, params, body })
    }

    /// Parse a statement list until one of `terminators` is seen.
    fn stmts(&mut self, terminators: &[Tok]) -> Result<Vec<Stmt>, Error> {
        let mut out = Vec::new();
        loop {
            let t = self.c.peek().clone();
            if terminators.iter().any(|x| *x == t) || t == Tok::Eof {
                return Ok(out);
            }
            out.push(self.stmt()?);
        }
    }

    fn stmt(&mut self) -> Result<Stmt, Error> {
        match self.c.peek().clone() {
            Tok::Let => {
                let start = self.c.pos();
                self.c.bump();
                let mutable = self.c.eat(&Tok::Mut);
                let name = self.ident("variable name")?;
                self.c.expect(&Tok::Eq, "`=`")?;
                let init = self.expr()?;
                self.c.expect(&Tok::Semi, "`;`")?;
                Ok(Stmt::Let {
                    name,
                    mutable,
                    init,
                    span: (start, self.c.pos()),
                })
            }
            Tok::If => {
                let start = self.c.pos();
                self.c.bump();
                self.c.expect(&Tok::LParen, "`(`")?;
                let cond = self.expr()?;
                self.c.expect(&Tok::RParen, "`)`")?;
                let then_blk = self.braced_block()?;
                let else_blk = if self.c.eat(&Tok::Else) {
                    Some(if self.c.at(&Tok::If) {
                        vec![self.stmt()?]
                    } else {
                        self.braced_block()?
                    })
                } else {
                    None
                };
                Ok(Stmt::If {
                    cond,
                    then_blk,
                    else_blk,
                    span: (start, self.c.pos()),
                })
            }
            Tok::While => {
                let start = self.c.pos();
                self.c.bump();
                self.c.expect(&Tok::LParen, "`(`")?;
                let cond = self.expr()?;
                self.c.expect(&Tok::RParen, "`)`")?;
                let body = self.braced_block()?;
                Ok(Stmt::While {
                    cond,
                    body,
                    span: (start, self.c.pos()),
                })
            }
            Tok::Store => {
                let start = self.c.pos();
                self.c.bump();
                self.c.expect(&Tok::LParen, "`(`")?;
                let addr = self.expr()?;
                self.c.expect(&Tok::Comma, "`,`")?;
                let val = self.expr()?;
                self.c.expect(&Tok::RParen, "`)`")?;
                self.c.expect(&Tok::Semi, "`;`")?;
                Ok(Stmt::Store {
                    addr,
                    val,
                    span: (start, self.c.pos()),
                })
            }
            Tok::Return => {                let start = self.c.pos();
                self.c.bump();
                let val = if self.c.at(&Tok::Semi) {
                    None
                } else {
                    Some(self.expr()?)
                };
                self.c.expect(&Tok::Semi, "`;`")?;
                Ok(Stmt::Return(val, (start, self.c.pos())))
            }
            Tok::LBrace => Ok(Stmt::Block(self.braced_block()?)),
            _ => {
                let e = self.expr()?;
                // allow `x = e;`, `x[i] = e;` is not part of the language
                if self.c.eat(&Tok::Eq) {
                    let val = self.expr()?;
                    self.c.expect(&Tok::Semi, "`;`")?;
                    if let Expr::Var(name, span) = e {
                        Ok(Stmt::Assign {
                            name,
                            val,
                            span,
                        })
                    } else {
                        Err(Error {
                            msg: "left-hand side of `=` must be a variable".to_string(),
                            pos: e.span().0,
                        })
                    }
                } else {
                    self.c.expect(&Tok::Semi, "`;`")?;
                    Ok(Stmt::Expr(e))
                }
            }
        }
    }

    fn braced_block(&mut self) -> Result<Vec<Stmt>, Error> {
        self.c.expect(&Tok::LBrace, "`{`")?;
        let b = self.stmts(&[Tok::RBrace])?;
        self.c.expect(&Tok::RBrace, "`}`")?;
        Ok(b)
    }

    fn ident(&mut self, what: &str) -> Result<String, Error> {
        match self.c.bump() {
            Tok::Ident(s) => Ok(s),
            other => Err(Error {
                msg: format!("expected {}, found {}", what, lexer::describe(&other)),
                pos: self.c.pos(),
            }),
        }
    }

    // ---- expressions -------------------------------------------------

    fn expr(&mut self) -> Result<Expr, Error> {
        self.binary(0)
    }

    fn binary(&mut self, min_prec: u8) -> Result<Expr, Error> {
        let mut lhs = self.unary()?;
        loop {
            let op = match self.c.peek() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Rem,
                Tok::EqEq => BinOp::Eq,
                Tok::BangEq => BinOp::Ne,
                Tok::Lt => BinOp::Lt,
                Tok::Le => BinOp::Le,
                Tok::Gt => BinOp::Gt,
                Tok::Ge => BinOp::Ge,
                Tok::AmpAmp => BinOp::And,
                Tok::PipePipe => BinOp::Or,
                _ => return Ok(lhs),
            };
            if op.prec() < min_prec {
                return Ok(lhs);
            }
            self.c.bump();
            let rhs = self.binary(op.prec() + 1)?;
            let span = (lhs.span().0, rhs.span().1);
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs), span);
        }
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        match self.c.peek().clone() {
            Tok::Minus => {
                let start = self.c.pos();
                self.c.bump();
                let e = self.unary()?;
                let span = (start, e.span().1);
                Ok(Expr::Un(UnOp::Neg, Box::new(e), span))
            }
            Tok::Bang => {
                let start = self.c.pos();
                self.c.bump();
                let e = self.unary()?;
                let span = (start, e.span().1);
                Ok(Expr::Un(UnOp::Not, Box::new(e), span))
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        match self.c.bump() {
            Tok::Int(v) => Ok(Expr::Int(v, (self.c.pos(), self.c.pos()))),
            Tok::True => Ok(Expr::Bool(true, (self.c.pos(), self.c.pos()))),
            Tok::False => Ok(Expr::Bool(false, (self.c.pos(), self.c.pos()))),
            Tok::LParen => {
                let e = self.expr()?;
                self.c.expect(&Tok::RParen, "`)`")?;
                Ok(e)
            }
            // NOTE: `primary` matched on `bump()`, so the `load` keyword is
            // already consumed here.
            Tok::Load => {
                let start = self.c.pos();
                self.c.expect(&Tok::LParen, "`(`")?;
                let e = self.expr()?;
                self.c.expect(&Tok::RParen, "`)`")?;
                let span = (start, self.c.pos());
                Ok(Expr::Load(Box::new(e), span))
            }
            Tok::Ident(name) => {
                if self.c.at(&Tok::LParen) {
                    self.c.bump();
                    let mut args = Vec::new();
                    if !self.c.at(&Tok::RParen) {
                        loop {
                            args.push(self.expr()?);
                            if !self.c.eat(&Tok::Comma) {
                                break;
                            }
                        }
                    }
                    self.c.expect(&Tok::RParen, "`)`")?;
                    Ok(Expr::Call(name, args, (self.c.pos(), self.c.pos())))
                } else {
                    Ok(Expr::Var(name, (self.c.pos(), self.c.pos())))
                }
            }
            other => Err(Error {
                msg: format!("expected an expression, found {}", lexer::describe(&other)),
                pos: self.c.pos(),
            }),
        }
    }
}
