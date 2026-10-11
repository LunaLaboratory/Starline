//! Hand-written recursive-descent parser for the supported TypeScript
//! subset.
//!
//! The grammar implemented here is specified in `SPEC.md`. Notable choices:
//!
//! * **No backtracking needed for arrows:** before treating `(` as a
//!   parenthesised expression the parser scans ahead for the matching `)` and
//!   checks for a following `=>`.
//! * **Fail-fast diagnostics:** the first error is returned immediately with
//!   its span. Recovery (skipping to a synchronisation point) is out of scope.
//! * **Bounded recursion:** expressions and statements may nest at most
//!   [`MAX_DEPTH`] deep; beyond that a positioned [`NestingTooDeep`] error is
//!   reported instead of risking a stack overflow.
//! * **ASI-lite:** statements end at `;`, `}`, EOF, or a token on a later
//!   line than the statement's last token (used for the restricted
//!   productions `return`/`throw`/`break`/`continue`).
//! * **Clang-style `>>` splitting:** nested generics such as
//!   `Array<Array<T>>` are lexed as a single `>>` token, so `expect_gt`
//!   splits one off on demand.

use crate::ast::*;
use crate::diag::{Diagnostic, DiagnosticKind};
use crate::lexer::{is_keyword, tokenize, Token, TokenKind};
use crate::span::{Pos, Span};
use crate::types::*;

/// Whether a binary-ish token belongs to the [`BinOp`] or [`LogOp`] family.
enum BinOrLog {
    Bin(BinOp),
    Log(LogOp),
}

/// Combine two operands with a binary/logical operator.
fn combine(op: BinOrLog, l: Expr, r: Expr) -> Expr {
    match op {
        BinOrLog::Bin(op) => Expr::Binary {
            op,
            l: Box::new(l),
            r: Box::new(r),
        },
        BinOrLog::Log(op) => Expr::Logical {
            op,
            l: Box::new(l),
            r: Box::new(r),
        },
    }
}

/// Maximum nesting depth of expressions / statements.
pub const MAX_DEPTH: usize = 192;

/// Parse `src` into a [`Program`]. Returns the first diagnostic on failure.
pub fn parse(src: &str) -> Result<Program, Diagnostic> {
    let toks = tokenize(src)?;
    let mut p = Parser { toks, idx: 0, depth: 0 };
    p.parse_program()
}

pub struct Parser {
    toks: Vec<Token>,
    idx: usize,
    depth: usize,
}

// ---------------------------------------------------------------- cursors

impl Parser {
    fn cur(&self) -> &Token {
        &self.toks[self.idx]
    }

    fn peek(&self, n: usize) -> &Token {
        self.toks
            .get(self.idx + n)
            .unwrap_or_else(|| self.toks.last().expect("eof token"))
    }

    fn at_end(&self) -> bool {
        matches!(self.cur().kind, TokenKind::Eof)
    }

    fn bump(&mut self) -> Token {
        let t = self.toks[self.idx].clone();
        if self.idx + 1 < self.toks.len() {
            self.idx += 1;
        }
        t
    }

    fn at_punct(&self, s: &str) -> bool {
        self.cur().is_punct(s)
    }

    fn at_kw(&self, s: &str) -> bool {
        self.cur().is_kw(s)
    }

    fn eat_punct(&mut self, s: &str) -> bool {
        if self.at_punct(s) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn eat_kw(&mut self, s: &str) -> bool {
        if self.at_kw(s) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn describe(&self) -> String {
        match self.cur().kind {
            TokenKind::Eof => "<eof>".to_string(),
            TokenKind::Str => "string literal".to_string(),
            _ => format!("`{}`", self.cur().text),
        }
    }

    fn err(&self, kind: DiagnosticKind) -> Diagnostic {
        Diagnostic::new(kind, self.cur().span)
    }

    fn unexpected(&self) -> Diagnostic {
        self.err(DiagnosticKind::UnexpectedToken {
            found: self.describe(),
        })
    }

    fn expect_punct(&mut self, s: &str) -> Result<Span, Diagnostic> {
        if self.at_punct(s) {
            Ok(self.bump().span)
        } else {
            Err(self.unexpected())
        }
    }

    /// Consume `>`; when the lexer produced `>>`, `>>>` or `>=`, split the
    /// leading `>` off and leave the rest in place.
    fn expect_gt(&mut self) -> Result<Span, Diagnostic> {
        if self.at_punct(">") {
            return Ok(self.bump().span);
        }
        let cur = self.cur();
        if matches!(cur.kind, TokenKind::Punct) && cur.text.starts_with('>') {
            let span = cur.span;
            let rest: String = cur.text.chars().skip(1).collect();
            let end = Pos::new(
                span.end.byte - 1,
                span.end.line,
                span.end.col.saturating_sub(1),
            );
            self.toks[self.idx] = Token {
                kind: TokenKind::Punct,
                text: rest,
                span: Span::new(span.start, end),
            };
            return Ok(span);
        }
        Err(self.unexpected())
    }

    fn expect_ident(&mut self, what: &'static str) -> Result<(String, Span), Diagnostic> {
        if matches!(self.cur().kind, TokenKind::Ident) && !is_keyword(&self.cur().text) {
            let t = self.bump();
            return Ok((t.text, t.span));
        }
        if self.at_end() {
            Err(self.err(DiagnosticKind::UnexpectedEof { expected: what }))
        } else {
            Err(self.unexpected())
        }
    }

    /// A property / member name: any identifier (keyword or not), string or
    /// number literal.
    fn expect_prop_name(&mut self) -> Result<PropName, Diagnostic> {
        match &self.cur().kind {
            TokenKind::Ident => Ok(PropName::Ident(self.bump().text)),
            TokenKind::Str => Ok(PropName::Str(self.bump().text)),
            TokenKind::Num => Ok(PropName::Num(self.bump().text)),
            _ => {
                if self.at_end() {
                    Err(self.err(DiagnosticKind::UnexpectedEof {
                        expected: "property name",
                    }))
                } else {
                    Err(self.unexpected())
                }
            }
        }
    }

    /// Span from `first` to the end of the previously consumed token.
    fn span_from(&self, first: &Token) -> Span {
        let end = if self.idx == 0 {
            first.span.end
        } else {
            self.toks[self.idx - 1].span.end
        };
        Span::new(first.span.start, end)
    }

    fn at_new_line(&self) -> bool {
        if self.idx == 0 {
            return true;
        }
        self.cur().span.start.line > self.toks[self.idx - 1].span.end.line
    }

    fn enter(&mut self) -> Result<(), Diagnostic> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.err(DiagnosticKind::NestingTooDeep { limit: MAX_DEPTH }));
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    fn eat_semi(&mut self) {
        let _ = self.eat_punct(";");
    }
}

// ------------------------------------------------------------- statements

impl Parser {
    fn parse_program(&mut self) -> Result<Program, Diagnostic> {
        let mut body = Vec::new();
        while !self.at_end() {
            if self.at_punct(";") {
                self.bump();
                continue;
            }
            body.push(self.parse_stmt()?);
        }
        Ok(Program { body })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        self.enter()?;
        let s = self.parse_stmt_inner();
        self.leave();
        s
    }

    fn parse_stmt_inner(&mut self) -> Result<Stmt, Diagnostic> {
        let first = self.cur().clone();
        if let TokenKind::Punct = first.kind {
            match first.text.as_str() {
                ";" => {
                    self.bump();
                    return Ok(Stmt {
                        kind: StmtKind::Empty,
                        span: first.span,
                    });
                }
                "{" => return self.parse_block(),
                _ => {}
            }
        }
        if let TokenKind::Ident = first.kind {
            match first.text.as_str() {
                "function" => return self.parse_function_decl(false, false),
                "async" if self.peek(1).is_kw("function") && !self.line_break_after(1) => {
                    self.bump();
                    return self.parse_function_decl(true, false);
                }
                "let" | "var" => return self.parse_var_decl(false),
                "const" if self.peek(1).is_kw("enum") => {
                    self.bump();
                    return self.parse_enum(true, false)
                }
                "const" => return self.parse_var_decl(false),
                "interface" => return self.parse_interface(false),
                "type" if matches!(self.peek(1).kind, TokenKind::Ident) => {
                    return self.parse_type_alias(false)
                }
                "enum" => return self.parse_enum(false, false),
                "class" => {
                    // Reserved word with no swcmini grammar: report clearly.
                    return Err(self.err(DiagnosticKind::UnexpectedToken {
                        found: "`class`".to_string(),
                    }));
                }
                "declare" => return self.parse_declare(),
                "import"
                    if !(self.peek(1).is_punct("(") || self.peek(1).is_punct(".")) =>
                {
                    return self.parse_import()
                }
                "export" => return self.parse_export(),
                "if" => return self.parse_if(),
                "for" => return self.parse_for(),
                "while" => return self.parse_while(),
                "do" => return self.parse_do_while(),
                "return" => return self.parse_return(),
                "throw" => return self.parse_throw(),
                "break" => return self.parse_break_continue(true),
                "continue" => return self.parse_break_continue(false),
                _ => {}
            }
        }
        let e = self.parse_expr()?;
        self.eat_semi();
        Ok(Stmt {
            kind: StmtKind::Expr(e),
            span: first.span,
        })
    }

    /// True when the token `n` ahead starts on a later line than the token
    /// before it (used for `async function` on one line and restricted
    /// productions).
    fn line_break_after(&self, n: usize) -> bool {
        let t = self.peek(n);
        let prev = self.peek(n - 1);
        t.span.start.line > prev.span.end.line
    }

    fn parse_block(&mut self) -> Result<Stmt, Diagnostic> {
        let open = self.cur().span;
        let body = self.parse_brace_body()?;
        let close = self.toks[self.idx - 1].span;
        Ok(Stmt {
            kind: StmtKind::Block(body),
            span: Span::new(open.start, close.end),
        })
    }

    /// Consume `{` and parse statements up to the matching `}`.
    fn parse_brace_body(&mut self) -> Result<Vec<Stmt>, Diagnostic> {
        self.expect_punct("{")?;
        self.parse_stmt_list()
    }

    /// Statement list up to and including `}` (the `{` must already have been
    /// consumed).
    fn parse_stmt_list(&mut self) -> Result<Vec<Stmt>, Diagnostic> {
        let mut body = Vec::new();
        loop {
            if self.at_end() {
                return Err(self.err(DiagnosticKind::UnexpectedEof { expected: "`}`" }));
            }
            if self.at_punct("}") {
                self.bump();
                break;
            }
            if self.at_punct(";") {
                self.bump();
                continue;
            }
            body.push(self.parse_stmt()?);
        }
        Ok(body)
    }

    fn parse_var_decl(&mut self, declare: bool) -> Result<Stmt, Diagnostic> {
        let kw = self.bump();
        let kind = match kw.text.as_str() {
            "let" => VarKind::Let,
            "const" => VarKind::Const,
            _ => VarKind::Var,
        };
        let mut decls = Vec::new();
        loop {
            let (name, _) = self.expect_ident("variable name")?;
            let definite = self.eat_punct("!");
            let ty = if self.eat_punct(":") {
                Some(Box::new(self.parse_type()?))
            } else {
                None
            };
            let init = if self.eat_punct("=") {
                Some(self.parse_assign()?)
            } else {
                None
            };
            decls.push(VarDeclarator {
                name,
                ty,
                definite,
                init,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.eat_semi();
        Ok(Stmt {
            kind: StmtKind::Var(VarDecl {
                kind,
                decls,
                declare,
            }),
            span: self.span_from(&kw),
        })
    }

    fn parse_function_decl(&mut self, is_async: bool, _declare: bool) -> Result<Stmt, Diagnostic> {
        let kw = self.bump(); // function
        let (name, _) = self.expect_ident("function name")?;
        let f = self.parse_function_tail(is_async, Some(name), kw.span.start)?;
        let span = f.span;
        Ok(Stmt {
            kind: StmtKind::Func(f),
            span,
        })
    }

    /// After the `function` keyword (and optional name): optional type
    /// parameters, params, return type and body (or a bare `;` for an
    /// overload signature / declaration).
    fn parse_function_tail(
        &mut self,
        is_async: bool,
        name: Option<String>,
        start: Pos,
    ) -> Result<Function, Diagnostic> {
        let type_params = self.parse_type_params_opt()?;
        let params = self.parse_params()?;
        let ret = if self.eat_punct(":") {
            Some(Box::new(self.parse_type()?))
        } else {
            None
        };
        let body = if self.at_punct("{") {
            let list = self.parse_brace_body()?;
            FunctionBody::Block(list)
        } else {
            self.eat_semi();
            FunctionBody::None
        };
        let end = if self.idx == 0 {
            start
        } else {
            self.toks[self.idx - 1].span.end
        };
        Ok(Function {
            name,
            params,
            type_params,
            ret,
            body,
            is_async,
            span: Span::new(start, end),
        })
    }
}

// ---------------------------------------------- statements (control flow)

impl Parser {
    fn parse_if(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump();
        self.expect_punct("(")?;
        let test = self.parse_expr()?;
        self.expect_punct(")")?;
        let cons = Box::new(self.parse_stmt()?);
        let alt = if self.eat_kw("else") {
            Some(Box::new(self.parse_stmt()?))
        } else {
            None
        };
        Ok(Stmt {
            kind: StmtKind::If { test, cons, alt },
            span: self.span_from(&kw),
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump();
        self.expect_punct("(")?;
        let test = self.parse_expr()?;
        self.expect_punct(")")?;
        let body = Box::new(self.parse_stmt()?);
        Ok(Stmt {
            kind: StmtKind::While { test, body },
            span: self.span_from(&kw),
        })
    }

    fn parse_do_while(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump();
        let body = Box::new(self.parse_stmt()?);
        if !self.eat_kw("while") {
            return Err(self.unexpected());
        }
        self.expect_punct("(")?;
        let test = self.parse_expr()?;
        self.expect_punct(")")?;
        self.eat_semi();
        Ok(Stmt {
            kind: StmtKind::DoWhile { body, test },
            span: self.span_from(&kw),
        })
    }

    fn parse_return(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump();
        let arg = if self.at_punct(";") || self.at_punct("}") || self.at_end() || self.at_new_line() {
            None
        } else {
            Some(self.parse_expr()?)
        };
        self.eat_semi();
        Ok(Stmt {
            kind: StmtKind::Return(arg),
            span: self.span_from(&kw),
        })
    }

    fn parse_throw(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump();
        let arg = if self.at_new_line() {
            None
        } else {
            Some(self.parse_expr()?)
        };
        match arg {
            Some(e) => {
                self.eat_semi();
                Ok(Stmt {
                    kind: StmtKind::Throw(e),
                    span: self.span_from(&kw),
                })
            }
            None => Err(self.err(DiagnosticKind::ExpectedExpression {
                found: self.describe(),
            })),
        }
    }

    fn parse_break_continue(&mut self, is_break: bool) -> Result<Stmt, Diagnostic> {
        let kw = self.bump();
        let label = if matches!(self.cur().kind, TokenKind::Ident)
            && !self.at_new_line()
            && !self.at_end()
            && !self.at_punct(";")
        {
            Some(self.bump().text)
        } else {
            None
        };
        self.eat_semi();
        Ok(Stmt {
            kind: if is_break {
                StmtKind::Break(label)
            } else {
                StmtKind::Continue(label)
            },
            span: self.span_from(&kw),
        })
    }

    /// `for (init; test; update) body` plus the `of` / `in` forms.
    fn parse_for(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump();
        self.expect_punct("(")?;
        if self.at_punct(";") {
            self.bump();
            let test = if self.at_punct(";") {
                None
            } else {
                Some(self.parse_expr()?)
            };
            self.expect_punct(";")?;
            let update = if self.at_punct(")") {
                None
            } else {
                Some(self.parse_expr()?)
            };
            self.expect_punct(")")?;
            let body = Box::new(self.parse_stmt()?);
            return Ok(Stmt {
                kind: StmtKind::For {
                    init: None,
                    test,
                    update,
                    body,
                },
                span: self.span_from(&kw),
            });
        }
        let init = self.parse_for_head()?;
        if self.at_kw("of") || self.at_kw("in") {
            let is_of = self.at_kw("of");
            self.bump();
            let right = self.parse_assign()?;
            self.expect_punct(")")?;
            let body = Box::new(self.parse_stmt()?);
            let kind = if is_of {
                StmtKind::ForOf {
                    left: init,
                    right,
                    body,
                }
            } else {
                StmtKind::ForIn {
                    left: init,
                    right,
                    body,
                }
            };
            return Ok(Stmt {
                kind,
                span: self.span_from(&kw),
            });
        }
        let (test, update) = if self.at_punct(";") {
            self.bump();
            let test = if self.at_punct(";") {
                None
            } else {
                Some(self.parse_expr()?)
            };
            self.expect_punct(";")?;
            let update = if self.at_punct(")") {
                None
            } else {
                Some(self.parse_expr()?)
            };
            (test, update)
        } else {
            (None, None)
        };
        self.expect_punct(")")?;
        let body = Box::new(self.parse_stmt()?);
        Ok(Stmt {
            kind: StmtKind::For {
                init: Some(init),
                test,
                update,
                body,
            },
            span: self.span_from(&kw),
        })
    }

    /// The part before the first `;` of a `for` header (or the whole
    /// `of`/`in` left-hand side).
    fn parse_for_head(&mut self) -> Result<ForInit, Diagnostic> {
        if matches!(self.cur().text.as_str(), "let" | "const" | "var")
            && matches!(self.cur().kind, TokenKind::Ident)
        {
            let kwtok = self.bump();
            let kind = match kwtok.text.as_str() {
                "let" => VarKind::Let,
                "const" => VarKind::Const,
                _ => VarKind::Var,
            };
            let (name, _) = self.expect_ident("loop variable")?;
            let definite = self.eat_punct("!");
            let ty = if self.eat_punct(":") {
                Some(Box::new(self.parse_type()?))
            } else {
                None
            };
            let mut decls = vec![VarDeclarator {
                name,
                ty,
                definite,
                init: None,
            }];
            if !self.at_kw("of") && !self.at_kw("in") {
                decls[0].init = if self.eat_punct("=") {
                    Some(self.parse_assign()?)
                } else {
                    None
                };
                while self.eat_punct(",") {
                    let (name, _) = self.expect_ident("variable name")?;
                    let definite = self.eat_punct("!");
                    let ty = if self.eat_punct(":") {
                        Some(Box::new(self.parse_type()?))
                    } else {
                        None
                    };
                    let init = if self.eat_punct("=") {
                        Some(self.parse_assign()?)
                    } else {
                        None
                    };
                    decls.push(VarDeclarator {
                        name,
                        ty,
                        definite,
                        init,
                    });
                }
            }
            return Ok(ForInit::Var(VarDecl {
                kind,
                decls,
                declare: false,
            }));
        }
        Ok(ForInit::Expr(self.parse_expr()?))
    }
}

// ------------------------------------- declarations: interface/type/enum

impl Parser {
    fn parse_declare(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump(); // declare
        let stmt = if self.at_kw("interface") {
            self.parse_interface(true)?
        } else if self.at_kw("type") && matches!(self.peek(1).kind, TokenKind::Ident) {
            self.parse_type_alias(true)?
        } else if self.at_kw("enum") {
            self.parse_enum(false, true)?
        } else if self.at_kw("const") && self.peek(1).is_kw("enum") {
            self.bump();
            self.parse_enum(true, true)?
        } else if self.at_kw("function") {
            self.parse_function_decl(false, true)?
        } else if matches!(self.cur().text.as_str(), "let" | "const" | "var")
            && matches!(self.cur().kind, TokenKind::Ident)
        {
            self.parse_var_decl(true)?
        } else {
            return Err(self.unexpected());
        };
        // Re-tag the span so it starts at `declare`.
        Ok(Stmt {
            kind: stmt.kind,
            span: Span::new(kw.span.start, stmt.span.end),
        })
    }

    fn parse_interface(&mut self, declare: bool) -> Result<Stmt, Diagnostic> {
        let kw = self.bump(); // interface
        let (name, _) = self.expect_ident("interface name")?;
        let type_params = self.parse_type_params_opt()?;
        let mut extends = Vec::new();
        if self.eat_kw("extends") {
            loop {
                extends.push(self.parse_type()?);
                if !self.eat_punct(",") {
                    break;
                }
            }
        }
        self.expect_punct("{")?;
        let mut members = Vec::new();
        loop {
            if self.at_end() {
                return Err(self.err(DiagnosticKind::UnexpectedEof { expected: "`}`" }));
            }
            if self.at_punct("}") {
                break;
            }
            members.push(self.parse_type_member()?);
            let _ = self.eat_punct(";") || self.eat_punct(",");
        }
        self.expect_punct("}")?;
        Ok(Stmt {
            kind: StmtKind::Interface {
                name,
                type_params,
                extends,
                members,
                declare,
            },
            span: self.span_from(&kw),
        })
    }

    fn parse_type_alias(&mut self, declare: bool) -> Result<Stmt, Diagnostic> {
        let kw = self.bump(); // type
        let (name, _) = self.expect_ident("type alias name")?;
        let type_params = self.parse_type_params_opt()?;
        self.expect_punct("=")?;
        let ty = Box::new(self.parse_type()?);
        self.eat_semi();
        Ok(Stmt {
            kind: StmtKind::TypeAlias {
                name,
                type_params,
                ty,
                declare,
            },
            span: self.span_from(&kw),
        })
    }

    fn parse_enum(&mut self, is_const: bool, declare: bool) -> Result<Stmt, Diagnostic> {
        let kw = self.bump(); // enum
        let (name, _) = self.expect_ident("enum name")?;
        self.expect_punct("{")?;
        let mut members = Vec::new();
        loop {
            if self.at_end() {
                return Err(self.err(DiagnosticKind::UnexpectedEof { expected: "`}`" }));
            }
            if self.at_punct("}") {
                break;
            }
            let name = self.expect_prop_name()?;
            let init = if self.eat_punct("=") {
                Some(self.parse_assign()?)
            } else {
                None
            };
            members.push(EnumMember { name, init });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct("}")?;
        self.eat_semi();
        Ok(Stmt {
            kind: StmtKind::Enum(EnumDecl {
                name,
                is_const,
                declare,
                members,
                span: self.span_from(&kw),
            }),
            span: self.span_from(&kw),
        })
    }
}

// -------------------------------------- declarations: import / export

impl Parser {
    fn parse_import(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump(); // import
        if matches!(self.cur().kind, TokenKind::Str) {
            let t = self.bump();
            self.eat_semi();
            return Ok(Stmt {
                kind: StmtKind::Import(ImportDecl::SideEffect { src: t.text }),
                span: self.span_from(&kw),
            });
        }
        // `import type ...` unless `type` is the imported binding name.
        let mut type_only = false;
        if self.at_kw("type")
            && !(self.peek(1).is_kw("from")
                || self.peek(1).is_punct(",")
                || self.peek(1).is_punct("="))
        {
            type_only = true;
            self.bump();
        }
        if self.at_punct("*") {
            self.bump();
            if !self.eat_kw("as") {
                return Err(self.unexpected());
            }
            let (local, _) = self.expect_ident("namespace name")?;
            let src = self.parse_from_clause()?;
            return Ok(Stmt {
                kind: StmtKind::Import(ImportDecl::Namespace { local, src }),
                span: self.span_from(&kw),
            });
        }
        let mut default_local: Option<String> = None;
        let mut named: Vec<ImportSpec> = Vec::new();
        let mut namespace: Option<String> = None;
        if self.at_punct("{") {
            named = self.parse_import_specifiers()?;
        } else if self.at_punct("*") {
            self.bump();
            if !self.eat_kw("as") {
                return Err(self.unexpected());
            }
            namespace = Some(self.expect_ident("namespace name")?.0);
        } else if matches!(self.cur().kind, TokenKind::Ident) && !is_keyword(&self.cur().text) {
            default_local = Some(self.bump().text);
            if self.eat_punct(",") {
                if self.at_punct("{") {
                    named = self.parse_import_specifiers()?;
                } else if self.at_punct("*") {
                    self.bump();
                    if !self.eat_kw("as") {
                        return Err(self.unexpected());
                    }
                    namespace = Some(self.expect_ident("namespace name")?.0);
                } else {
                    return Err(self.unexpected());
                }
            }
        } else {
            return Err(self.unexpected());
        }
        let src = self.parse_from_clause()?;
        let kind = match default_local {
            Some(local) => ImportDecl::Default {
                local,
                named,
                namespace,
                src,
                type_only,
            },
            None => match namespace {
                Some(local) => ImportDecl::Namespace { local, src },
                None => ImportDecl::Named {
                    specifiers: named,
                    src,
                    type_only,
                },
            },
        };
        Ok(Stmt {
            kind: StmtKind::Import(kind),
            span: self.span_from(&kw),
        })
    }

    fn parse_import_specifiers(&mut self) -> Result<Vec<ImportSpec>, Diagnostic> {
        self.expect_punct("{")?;
        let mut specs = Vec::new();
        loop {
            if self.at_punct("}") {
                break;
            }
            let type_only = self.eat_kw("type");
            let imported = self.expect_prop_name_ident()?;
            let local = if self.eat_kw("as") {
                self.expect_prop_name_ident()?
            } else {
                imported.clone()
            };
            specs.push(ImportSpec {
                imported,
                local,
                type_only,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct("}")?;
        Ok(specs)
    }

    /// Import/export specifier names may be strings (ES2022 arbitrary
    /// module namespace names) or identifiers.
    fn expect_prop_name_ident(&mut self) -> Result<String, Diagnostic> {
        match &self.cur().kind {
            TokenKind::Ident => Ok(self.bump().text),
            TokenKind::Str => Ok(self.bump().text),
            _ => {
                if self.at_end() {
                    Err(self.err(DiagnosticKind::UnexpectedEof {
                        expected: "specifier name",
                    }))
                } else {
                    Err(self.unexpected())
                }
            }
        }
    }

    fn parse_from_clause(&mut self) -> Result<String, Diagnostic> {
        if !self.eat_kw("from") {
            return Err(self.unexpected());
        }
        if !matches!(self.cur().kind, TokenKind::Str) {
            return Err(self.unexpected());
        }
        let t = self.bump();
        self.eat_semi();
        Ok(t.text)
    }

    fn parse_export(&mut self) -> Result<Stmt, Diagnostic> {
        let kw = self.bump(); // export
        if self.eat_kw("default") {
            if self.at_kw("function")
                || (self.at_kw("async") && self.peek(1).is_kw("function"))
            {
                let is_async = self.eat_kw("async");
                let _ = self.bump(); // function
                let (name, _) = self.expect_ident("function name")?;
                let start = kw.span.start;
                let f = self.parse_function_tail(is_async, Some(name), start)?;
                self.eat_semi();
                return Ok(Stmt {
                    kind: StmtKind::Export(ExportDecl {
                        kind: ExportKind::Default(Expr::Fn(f)),
                    }),
                    span: self.span_from(&kw),
                });
            }
            let e = self.parse_assign()?;
            self.eat_semi();
            return Ok(Stmt {
                kind: StmtKind::Export(ExportDecl {
                    kind: ExportKind::Default(e),
                }),
                span: self.span_from(&kw),
            });
        }
        if self.at_punct("*") {
            self.bump();
            let exported = if self.eat_kw("as") {
                Some(self.expect_prop_name_ident()?)
            } else {
                None
            };
            let src = self.parse_from_clause()?;
            return Ok(Stmt {
                kind: StmtKind::Export(ExportDecl {
                    kind: ExportKind::All { exported, src },
                }),
                span: self.span_from(&kw),
            });
        }
        if self.at_kw("type")
            && (self.peek(1).is_punct("{") || self.peek(1).is_punct("*"))
        {
            self.bump();
            let type_only = true;
            if self.at_punct("*") {
                self.bump();
                let exported = if self.eat_kw("as") {
                    Some(self.expect_prop_name_ident()?)
                } else {
                    None
                };
                let src = self.parse_from_clause()?;
                return Ok(Stmt {
                    kind: StmtKind::Export(ExportDecl {
                        kind: ExportKind::All { exported, src },
                    }),
                    span: self.span_from(&kw),
                });
            }
            let specifiers = self.parse_export_specifiers(type_only)?;
            let src = self.parse_from_clause_opt()?;
            return Ok(Stmt {
                kind: StmtKind::Export(ExportDecl {
                    kind: ExportKind::Named { specifiers, src },
                }),
                span: self.span_from(&kw),
            });
        }
        if self.at_punct("{") {
            let specifiers = self.parse_export_specifiers(false)?;
            let src = self.parse_from_clause_opt()?;
            return Ok(Stmt {
                kind: StmtKind::Export(ExportDecl {
                    kind: ExportKind::Named { specifiers, src },
                }),
                span: self.span_from(&kw),
            });
        }
        // export <decl>
        let inner = self.parse_stmt_inner()?;
        Ok(Stmt {
            kind: StmtKind::Export(ExportDecl {
                kind: ExportKind::Decl(vec![inner]),
            }),
            span: self.span_from(&kw),
        })
    }

    fn parse_export_specifiers(&mut self, force_type: bool) -> Result<Vec<ExportSpec>, Diagnostic> {
        self.expect_punct("{")?;
        let mut specs = Vec::new();
        loop {
            if self.at_punct("}") {
                break;
            }
            let type_only = force_type || self.eat_kw("type");
            let local = self.expect_prop_name_ident()?;
            let exported = if self.eat_kw("as") {
                Some(self.expect_prop_name_ident()?)
            } else {
                None
            };
            specs.push(ExportSpec {
                local,
                exported,
                type_only,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct("}")?;
        Ok(specs)
    }

    /// `from "m"` if present (export statements may omit it).
    fn parse_from_clause_opt(&mut self) -> Result<Option<String>, Diagnostic> {
        if self.at_kw("from") {
            self.bump();
            if !matches!(self.cur().kind, TokenKind::Str) {
                return Err(self.unexpected());
            }
            let t = self.bump();
            self.eat_semi();
            Ok(Some(t.text))
        } else {
            self.eat_semi();
            Ok(None)
        }
    }

    /// `(a: number, b?: string = "x", ...rest)`
    fn parse_params(&mut self) -> Result<Vec<Param>, Diagnostic> {
        self.expect_punct("(")?;
        let mut params = Vec::new();
        while !self.at_punct(")") {
            let rest = self.eat_punct("...");
            let (name, _) = self.expect_ident("parameter name")?;
            let optional = self.eat_punct("?");
            let ty = if self.eat_punct(":") {
                Some(Box::new(self.parse_type()?))
            } else {
                None
            };
            let default = if self.eat_punct("=") {
                Some(self.parse_assign()?)
            } else {
                None
            };
            params.push(Param {
                name,
                ty,
                optional,
                rest,
                default,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct(")")?;
        Ok(params)
    }
}

// ------------------------------------------------------------ expressions

impl Parser {
    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_assign()
    }

    fn parse_assign(&mut self) -> Result<Expr, Diagnostic> {
        self.enter()?;
        let r = self.parse_assign_inner();
        self.leave();
        r
    }

    fn parse_assign_inner(&mut self) -> Result<Expr, Diagnostic> {
        let start = self.cur().span.start;
        // Arrow functions.
        if self.at_kw("async")
            && !self.line_break_after(1)
            && self.arrow_ahead_at(1)
            && !self.at_kw_at(1, "function")
        {
            self.bump(); // async
            return self.parse_arrow(true, start);
        }
        if self.at_punct("(") && self.parens_are_arrow() {
            return self.parse_arrow(false, start);
        }
        if matches!(self.cur().kind, TokenKind::Ident)
            && !is_keyword(&self.cur().text)
            && self.peek(1).is_punct("=>")
            && !self.line_break_after(1)
        {
            let name = self.bump().text;
            let _arrow = self.bump();
            return self.finish_arrow(name, false, start);
        }
        let left = self.parse_cond()?;
        if let Some(op) = self.assign_op() {
            self.bump();
            let right = self.parse_assign()?;
            return Ok(Expr::Assign {
                op,
                l: Box::new(left),
                r: Box::new(right),
            });
        }
        Ok(left)
    }

    fn at_kw_at(&self, n: usize, s: &str) -> bool {
        self.peek(n).is_kw(s)
    }

    /// When the token `n` ahead is `(` and starts an arrow parameter list.
    fn arrow_ahead_at(&mut self, n: usize) -> bool {
        let save = self.idx;
        self.idx = save + n;
        let r = self.at_punct("(") && self.parens_are_arrow();
        self.idx = save;
        r
    }

    /// Current token is `(`: does the matching `)` precede `=>` (allowing an
    /// optional `: ReturnType` between them)?
    fn parens_are_arrow(&self) -> bool {
        let mut depth = 0i32;
        let mut i = self.idx;
        loop {
            let t = self.peek_from(i - self.idx);
            match t.kind {
                TokenKind::Punct if matches!(t.text.as_str(), "(" | "[" | "{") => depth += 1,
                TokenKind::Punct if matches!(t.text.as_str(), ")" | "]" | "}") => {
                    depth -= 1;
                    if depth == 0 {
                        // `(...) =>` or `(...): T =>`
                        if self.peek_from(i - self.idx + 1).is_punct("=>") {
                            return true;
                        }
                        if self.peek_from(i - self.idx + 1).is_punct(":") {
                            return self.return_type_then_arrow(i + 2);
                        }
                        return false;
                    }
                }
                TokenKind::Eof => return false,
                _ => {}
            }
            i += 1;
        }
    }

    /// From just after a `:` in a potential arrow return-type position, is the
    /// next top-level token `=>` (before any statement terminator)?
    fn return_type_then_arrow(&self, from: usize) -> bool {
        let mut depth = 0i32;
        let mut i = from;
        loop {
            let t = self.peek_from(i - self.idx);
            match t.kind {
                TokenKind::Punct => match t.text.as_str() {
                    "(" | "[" | "{" | "<" => depth += 1,
                    ")" | "]" | "}" | ">" => depth -= 1,
                    _ => {}
                },
                TokenKind::Eof => return false,
                _ => {}
            }
            if depth == 0 {
                match t.kind {
                    TokenKind::Punct if t.text == "=>" => return true,
                    TokenKind::Punct if matches!(t.text.as_str(), ";" | "," | ")" | "]" | "}") => {
                        return false
                    }
                    TokenKind::Eof => return false,
                    _ => {}
                }
            }
            i += 1;
        }
    }

    fn peek_from(&self, n: usize) -> &Token {
        self.toks
            .get(self.idx + n)
            .unwrap_or_else(|| self.toks.last().expect("eof token"))
    }

    fn parse_arrow(&mut self, is_async: bool, start: Pos) -> Result<Expr, Diagnostic> {
        let params = self.parse_params()?;
        let _ret = if self.eat_punct(":") {
            Some(Box::new(self.parse_type()?))
        } else {
            None
        };
        self.expect_punct("=>")?;
        Ok(Expr::Arrow(self.finish_arrow_fn(
            params, is_async, None, start,
        )?))
    }

    fn finish_arrow(
        &mut self,
        name: String,
        is_async: bool,
        start: Pos,
    ) -> Result<Expr, Diagnostic> {
        let params = vec![Param {
            name,
            ty: None,
            optional: false,
            rest: false,
            default: None,
        }];
        Ok(Expr::Arrow(self.finish_arrow_fn(
            params, is_async, None, start,
        )?))
    }

    fn finish_arrow_fn(
        &mut self,
        params: Vec<Param>,
        is_async: bool,
        name: Option<String>,
        start: Pos,
    ) -> Result<Function, Diagnostic> {
        let body = if self.at_punct("{") {
            FunctionBody::Block(self.parse_brace_body()?)
        } else {
            FunctionBody::Expr(Box::new(self.parse_assign()?))
        };
        let end = if self.idx == 0 {
            start
        } else {
            self.toks[self.idx - 1].span.end
        };
        Ok(Function {
            name,
            params,
            type_params: Vec::new(),
            ret: None,
            body,
            is_async,
            span: Span::new(start, end),
        })
    }

    fn assign_op(&self) -> Option<AssignOp> {
        let t = self.cur();
        if !matches!(t.kind, TokenKind::Punct) {
            return None;
        }
        Some(match t.text.as_str() {
            "=" => AssignOp::Assign,
            "+=" => AssignOp::Add,
            "-=" => AssignOp::Sub,
            "*=" => AssignOp::Mul,
            "/=" => AssignOp::Div,
            "%=" => AssignOp::Mod,
            "**=" => AssignOp::Pow,
            "<<=" => AssignOp::Shl,
            ">>=" => AssignOp::Shr,
            ">>>=" => AssignOp::UShr,
            "&=" => AssignOp::BitAnd,
            "|=" => AssignOp::BitOr,
            "^=" => AssignOp::BitXor,
            "&&=" => AssignOp::LogAnd,
            "||=" => AssignOp::LogOr,
            "??=" => AssignOp::Nullish,
            _ => return None,
        })
    }

    fn parse_cond(&mut self) -> Result<Expr, Diagnostic> {
        self.enter()?;
        let r = self.parse_cond_inner();
        self.leave();
        r
    }

    fn parse_cond_inner(&mut self) -> Result<Expr, Diagnostic> {
        let test = self.parse_binary(3)?;
        if self.eat_punct("?") {
            let cons = self.parse_assign()?;
            self.expect_punct(":")?;
            let alt = self.parse_assign()?;
            return Ok(Expr::Cond {
                test: Box::new(test),
                cons: Box::new(cons),
                alt: Box::new(alt),
            });
        }
        Ok(test)
    }

    /// Precedence-climbing binary parser. `min` is the lowest precedence
    /// (inclusive) still accepted at this level.
    ///
    /// Equal-precedence chains are handled **iteratively** by the loop, so
    /// `a + b + c + ...` of any length costs no stack. The right operand is
    /// parsed at `prec + 1`, which recurses only through *strictly
    /// increasing* precedence levels (at most ~14 deep — the number of
    /// distinct precedence levels), so all inputs are stack-safe.
    fn parse_binary(&mut self, min: u8) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_unary()?;
        loop {
            let (prec, op) = match self.bin_op() {
                Some(x) => x,
                None => break,
            };
            if prec < min {
                break;
            }
            self.bump();
            let next_min = if prec == 14 {
                prec // `**` is right-associative
            } else {
                prec + 1
            };
            let right = self.parse_binary(next_min)?;
            left = combine(op, left, right);
        }
        Ok(left)
    }

    fn bin_op(&self) -> Option<(u8, BinOrLog)> {
        let t = self.cur();
        if let TokenKind::Ident = t.kind {
            return match t.text.as_str() {
                "instanceof" => Some((10, BinOrLog::Bin(BinOp::Instanceof))),
                "in" => Some((10, BinOrLog::Bin(BinOp::In))),
                _ => None,
            };
        }
        if !matches!(t.kind, TokenKind::Punct) {
            return None;
        }
        Some(match t.text.as_str() {
            "??" => (3, BinOrLog::Log(LogOp::Nullish)),
            "||" => (4, BinOrLog::Log(LogOp::Or)),
            "&&" => (5, BinOrLog::Log(LogOp::And)),
            "|" => (6, BinOrLog::Bin(BinOp::BitOr)),
            "^" => (7, BinOrLog::Bin(BinOp::BitXor)),
            "&" => (8, BinOrLog::Bin(BinOp::BitAnd)),
            "==" => (9, BinOrLog::Bin(BinOp::EqEq)),
            "!=" => (9, BinOrLog::Bin(BinOp::NotEq)),
            "===" => (9, BinOrLog::Bin(BinOp::StrictEq)),
            "!==" => (9, BinOrLog::Bin(BinOp::StrictNotEq)),
            "<" => (10, BinOrLog::Bin(BinOp::Lt)),
            ">" => (10, BinOrLog::Bin(BinOp::Gt)),
            "<=" => (10, BinOrLog::Bin(BinOp::LtEq)),
            ">=" => (10, BinOrLog::Bin(BinOp::GtEq)),
            "<<" => (11, BinOrLog::Bin(BinOp::Shl)),
            ">>" => (11, BinOrLog::Bin(BinOp::Shr)),
            ">>>" => (11, BinOrLog::Bin(BinOp::UShr)),
            "+" => (12, BinOrLog::Bin(BinOp::Add)),
            "-" => (12, BinOrLog::Bin(BinOp::Sub)),
            "*" => (13, BinOrLog::Bin(BinOp::Mul)),
            "/" => (13, BinOrLog::Bin(BinOp::Div)),
            "%" => (13, BinOrLog::Bin(BinOp::Mod)),
            "**" => (14, BinOrLog::Bin(BinOp::Pow)),
            _ => return None,
        })
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        self.enter()?;
        let r = self.parse_unary_inner();
        self.leave();
        r
    }

    fn parse_unary_inner(&mut self) -> Result<Expr, Diagnostic> {
        if let TokenKind::Ident = self.cur().kind {
            let op = match self.cur().text.as_str() {
                "typeof" => Some(UnOp::Typeof),
                "void" => Some(UnOp::Void),
                "delete" => Some(UnOp::Delete),
                "await" => Some(UnOp::Await),
                _ => None,
            };
            if let Some(op) = op {
                self.bump();
                let expr = Box::new(self.parse_unary()?);
                return Ok(Expr::Unary { op, expr });
            }
        }
        if self.at_punct("!") || self.at_punct("+") || self.at_punct("-") || self.at_punct("~") {
            let op = match self.bump().text.as_str() {
                "!" => UnOp::Not,
                "+" => UnOp::Pos,
                "-" => UnOp::Neg,
                _ => UnOp::BitNot,
            };
            let expr = Box::new(self.parse_unary()?);
            return Ok(Expr::Unary { op, expr });
        }
        if self.at_punct("++") || self.at_punct("--") {
            let op = if self.bump().text == "++" {
                UpdateOp::Inc
            } else {
                UpdateOp::Dec
            };
            let expr = Box::new(self.parse_unary()?);
            return Ok(Expr::Update {
                op,
                prefix: true,
                expr,
            });
        }
        let mut e = self.parse_postfix()?;
        if (self.at_punct("++") || self.at_punct("--")) && !self.at_new_line() {
            let op = if self.bump().text == "++" {
                UpdateOp::Inc
            } else {
                UpdateOp::Dec
            };
            e = Expr::Update {
                op,
                prefix: false,
                expr: Box::new(e),
            };
        }
        Ok(e)
    }

    fn parse_postfix(&mut self) -> Result<Expr, Diagnostic> {
        let mut e = self.parse_primary()?;
        loop {
            if self.at_punct(".") {
                self.bump();
                let prop = self.expect_prop_name()?;
                e = Expr::Member {
                    obj: Box::new(e),
                    prop,
                    computed: false,
                    optional: false,
                };
                continue;
            }
            if self.at_punct("?.") {
                self.bump();
                if self.at_punct("(") {
                    let args = self.parse_args()?;
                    e = Expr::Call {
                        callee: Box::new(e),
                        args,
                        optional: true,
                    };
                    continue;
                }
                if self.at_punct("[") {
                    self.bump();
                    let idx = self.parse_expr()?;
                    self.expect_punct("]")?;
                    e = Expr::Member {
                        obj: Box::new(e),
                        prop: PropName::Computed(Box::new(idx)),
                        computed: true,
                        optional: true,
                    };
                    continue;
                }
                let prop = self.expect_prop_name()?;
                e = Expr::Member {
                    obj: Box::new(e),
                    prop,
                    computed: false,
                    optional: true,
                };
                continue;
            }
            if self.at_punct("(") {
                let args = self.parse_args()?;
                e = Expr::Call {
                    callee: Box::new(e),
                    args,
                    optional: false,
                };
                continue;
            }
            if self.at_punct("[") {
                self.bump();
                let idx = self.parse_expr()?;
                self.expect_punct("]")?;
                e = Expr::Member {
                    obj: Box::new(e),
                    prop: PropName::Computed(Box::new(idx)),
                    computed: true,
                    optional: false,
                };
                continue;
            }
            // TS postfix assertions.
            if self.at_punct("!") && !self.at_new_line() {
                self.bump();
                e = Expr::NonNull(Box::new(e));
                continue;
            }
            if self.at_kw("as") && !self.at_new_line() {
                self.bump();
                let ty = if self.at_kw("const") {
                    self.bump();
                    Type::Const
                } else {
                    self.parse_type()?
                };
                e = Expr::As(Box::new(e), Box::new(ty));
                continue;
            }
            break;
        }
        Ok(e)
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>, Diagnostic> {
        self.expect_punct("(")?;
        let mut args = Vec::new();
        while !self.at_punct(")") {
            if self.eat_punct("...") {
                let e = self.parse_assign()?;
                args.push(Expr::Spread(Box::new(e)));
            } else {
                args.push(self.parse_assign()?);
            }
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct(")")?;
        Ok(args)
    }
}

// ------------------------------------------------------- primary / literals

impl Parser {
    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let t = self.cur().clone();
        match t.kind {
            TokenKind::Num => {
                self.bump();
                Ok(Expr::Num(t.text))
            }
            TokenKind::Str => {
                self.bump();
                Ok(Expr::Str(t.text))
            }
            TokenKind::Ident => self.parse_ident_primary(),
            TokenKind::Punct => match t.text.as_str() {
                "(" => {
                    self.bump();
                    let e = self.parse_expr()?;
                    self.expect_punct(")")?;
                    Ok(e)
                }
                "[" => self.parse_array(),
                "{" => self.parse_object(),
                _ => Err(self.err(DiagnosticKind::ExpectedExpression {
                    found: self.describe(),
                })),
            },
            TokenKind::Eof => Err(self.err(DiagnosticKind::ExpectedExpression {
                found: self.describe(),
            })),
        }
    }

    fn parse_ident_primary(&mut self) -> Result<Expr, Diagnostic> {
        let t = self.cur().clone();
        match t.text.as_str() {
            "true" | "false" => {
                self.bump();
                Ok(Expr::Bool(t.text == "true"))
            }
            "null" => {
                self.bump();
                Ok(Expr::Null)
            }
            "this" => {
                self.bump();
                Ok(Expr::This)
            }
            "function" => {                self.bump();
                Ok(Expr::Fn(self.parse_function_expr(t.span.start)?))
            }
            "async" if self.peek(1).is_kw("function") && !self.line_break_after(1) => {
                self.bump();
                self.bump();
                Ok(Expr::Fn(self.parse_function_expr(t.span.start)?))
            }
            "new" => self.parse_new(),
            _ => {
                self.bump();
                Ok(Expr::Ident(t.text))
            }
        }
    }

    /// After the `function` keyword: optional name, params, body.
    fn parse_function_expr(&mut self, start: Pos) -> Result<Function, Diagnostic> {
        let name = if matches!(self.cur().kind, TokenKind::Ident)
            && !is_keyword(&self.cur().text)
            && !self.at_punct("(")
        {
            Some(self.bump().text)
        } else {
            None
        };
        self.parse_function_tail(false, name, start)
    }

    fn parse_new(&mut self) -> Result<Expr, Diagnostic> {
        let _kw = self.bump(); // new
        let mut callee = if self.at_punct("new") {
            self.parse_new()?
        } else if matches!(self.cur().kind, TokenKind::Ident) && !is_keyword(&self.cur().text) {
            Expr::Ident(self.bump().text)
        } else if self.at_kw("this") {
            self.bump();
            Expr::This
        } else {
            return Err(self.err(DiagnosticKind::ExpectedExpression {
                found: self.describe(),
            }));
        };
        while self.at_punct(".") {
            self.bump();
            let prop = self.expect_prop_name()?;
            callee = Expr::Member {
                obj: Box::new(callee),
                prop,
                computed: false,
                optional: false,
            };
        }
        let args = if self.at_punct("(") {
            Some(self.parse_args()?)
        } else {
            None
        };
        Ok(Expr::New {
            callee: Box::new(callee),
            args,
        })
    }

    fn parse_array(&mut self) -> Result<Expr, Diagnostic> {
        self.expect_punct("[")?;
        let mut elems: Vec<Option<Expr>> = Vec::new();
        while !self.at_punct("]") {
            if self.at_punct(",") {
                elems.push(None);
                self.bump();
                continue;
            }
            let e = if self.eat_punct("...") {
                let inner = self.parse_assign()?;
                Expr::Spread(Box::new(inner))
            } else {
                self.parse_assign()?
            };
            elems.push(Some(e));
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct("]")?;
        Ok(Expr::Array(elems))
    }

    fn parse_object(&mut self) -> Result<Expr, Diagnostic> {
        self.expect_punct("{")?;
        let mut props = Vec::new();
        while !self.at_punct("}") {
            if self.eat_punct("...") {
                let e = self.parse_assign()?;
                props.push(Prop::Spread(e));
                if !self.eat_punct(",") {
                    break;
                }
                continue;
            }
            // get/set accessors.
            if (self.at_kw("get") || self.at_kw("set"))
                && !self.line_break_after(1)
                && (matches!(self.peek(1).kind, TokenKind::Ident)
                    || matches!(self.peek(1).kind, TokenKind::Str)
                    || matches!(self.peek(1).kind, TokenKind::Num))
                && self.peek(2).is_punct("(")
            {
                let is_get = self.at_kw("get");
                self.bump();
                let key = self.expect_prop_name()?;
                let func = self.parse_method_tail()?;
                props.push(if is_get {
                    Prop::Get { key, func }
                } else {
                    Prop::Set { key, func }
                });
                if !self.eat_punct(",") {
                    break;
                }
                continue;
            }
            let key = if self.at_punct("[") {
                self.bump();
                let idx = self.parse_assign()?;
                self.expect_punct("]")?;
                PropName::Computed(Box::new(idx))
            } else {
                self.expect_prop_name()?
            };
            if self.at_punct("(") || self.at_punct("<") {
                let func = self.parse_method_tail()?;
                props.push(Prop::Method { key, func });
            } else if self.eat_punct(":") {
                let value = self.parse_assign()?;
                props.push(Prop::KeyValue { key, value });
            } else if (self.at_punct(",") || self.at_punct("}"))
                && matches!(key, PropName::Ident(_))
            {
                let name = match key {
                    PropName::Ident(n) => n,
                    _ => unreachable!(),
                };
                props.push(Prop::Shorthand(Expr::Ident(name)));
            } else {
                return Err(self.unexpected());
            }
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct("}")?;
        Ok(Expr::Object(props))
    }

    /// After a method/accessor name: optional `<T>`, params, optional return
    /// type, and a block body.
    fn parse_method_tail(&mut self) -> Result<Function, Diagnostic> {
        let type_params = self.parse_type_params_opt()?;
        let params = self.parse_params()?;
        let ret = if self.eat_punct(":") {
            Some(Box::new(self.parse_type()?))
        } else {
            None
        };
        let body = if self.at_punct("{") {
            FunctionBody::Block(self.parse_brace_body()?)
        } else {
            FunctionBody::None
        };
        let end = if self.idx == 0 {
            Pos::new(0, 1, 1)
        } else {
            self.toks[self.idx - 1].span.end
        };
        Ok(Function {
            name: None,
            params,
            type_params,
            ret,
            body,
            is_async: false,
            span: Span::new(Pos::new(0, 1, 1), end),
        })
    }
}

// ------------------------------------------------------------------ types

impl Parser {
    pub fn parse_type(&mut self) -> Result<Type, Diagnostic> {
        self.enter()?;
        let r = self.parse_type_union();
        self.leave();
        r
    }

    fn parse_type_union(&mut self) -> Result<Type, Diagnostic> {
        let leading = self.at_punct("|");
        if leading {
            self.bump();
        }
        let mut parts = vec![self.parse_type_intersection()?];
        while self.at_punct("|") {
            self.bump();
            parts.push(self.parse_type_intersection()?);
        }
        if leading || parts.len() > 1 {
            Ok(Type::Union(parts))
        } else {
            Ok(parts.pop().expect("one part"))
        }
    }

    fn parse_type_intersection(&mut self) -> Result<Type, Diagnostic> {
        let mut parts = vec![self.parse_type_postfix()?];
        while self.at_punct("&") {
            self.bump();
            parts.push(self.parse_type_postfix()?);
        }
        if parts.len() > 1 {
            Ok(Type::Intersection(parts))
        } else {
            Ok(parts.pop().expect("one part"))
        }
    }

    fn parse_type_postfix(&mut self) -> Result<Type, Diagnostic> {
        let mut t = self.parse_type_primary()?;
        loop {
            if self.at_punct("[") {
                self.bump();
                if self.eat_punct("]") {
                    t = Type::Array(Box::new(t));
                } else {
                    let idx = self.parse_type()?;
                    self.expect_punct("]")?;
                    t = Type::Indexed {
                        obj: Box::new(t),
                        index: Box::new(idx),
                    };
                }
                continue;
            }
            break;
        }
        Ok(t)
    }

    fn parse_type_primary(&mut self) -> Result<Type, Diagnostic> {
        let t = self.cur().clone();
        match t.kind {
            TokenKind::Str => {
                self.bump();
                Ok(Type::Literal(TypeLit::Str(t.text)))
            }
            TokenKind::Num => {
                self.bump();
                Ok(Type::Literal(TypeLit::Num(t.text)))
            }
            TokenKind::Punct => match t.text.as_str() {
                "(" => self.parse_fn_or_paren_type(),
                "{" => {
                    self.bump();
                    let mut members = Vec::new();
                    loop {
                        if self.at_end() {
                            return Err(self.err(DiagnosticKind::UnexpectedEof {
                                expected: "`}`",
                            }));
                        }
                        if self.at_punct("}") {
                            break;
                        }
                        members.push(self.parse_type_member()?);
                        let _ = self.eat_punct(";") || self.eat_punct(",");
                    }
                    self.expect_punct("}")?;
                    Ok(Type::Object { members })
                }
                "[" => {
                    self.bump();
                    let mut parts = Vec::new();
                    while !self.at_punct("]") {
                        parts.push(self.parse_type()?);
                        if !self.eat_punct(",") {
                            break;
                        }
                    }
                    self.expect_punct("]")?;
                    Ok(Type::Tuple(parts))
                }
                "-" if matches!(self.peek(1).kind, TokenKind::Num) => {
                    self.bump();
                    let n = self.bump().text;
                    Ok(Type::Literal(TypeLit::Num(format!("-{}", n))))
                }
                _ => Err(self.unexpected()),
            },
            TokenKind::Ident => match t.text.as_str() {
                "keyof" => {
                    self.bump();
                    Ok(Type::Keyof(Box::new(self.parse_type_postfix()?)))
                }
                "typeof" => {
                    self.bump();
                    let mut path = vec![self.expect_ident("type name")?.0];
                    while self.at_punct(".") {
                        self.bump();
                        path.push(self.expect_ident("type name")?.0);
                    }
                    Ok(Type::Typeof(TypeRef { path }))
                }
                "readonly" if !self.line_break_after(1) && self.type_starts_at(1) => {
                    self.bump();
                    Ok(Type::Array(Box::new(self.parse_type_primary()?)))
                }
                "true" => {
                    self.bump();
                    Ok(Type::Literal(TypeLit::Bool(true)))
                }
                "false" => {
                    self.bump();
                    Ok(Type::Literal(TypeLit::Bool(false)))
                }
                "null" => {
                    self.bump();
                    Ok(Type::Literal(TypeLit::Null))
                }
                "new" => {
                    self.bump();
                    let sig = self.parse_fn_sig(true)?;
                    match sig.ret {
                        Some(ret) => Ok(Type::Fn {
                            params: sig.params,
                            ret,
                        }),
                        None => Err(self.unexpected()),
                    }
                }
                _ => {
                    self.bump();
                    let args = if self.at_punct("<") {
                        self.parse_type_args()?
                    } else {
                        Vec::new()
                    };
                    Ok(Type::Ref { name: t.text, args })
                }
            },
            TokenKind::Eof => Err(self.unexpected()),
        }
    }

    fn type_starts_at(&self, n: usize) -> bool {
        let t = self.peek(n);
        match t.kind {
            TokenKind::Ident | TokenKind::Str | TokenKind::Num => true,
            TokenKind::Punct => matches!(t.text.as_str(), "(" | "{" | "[" | "-"),
            TokenKind::Eof => false,
        }
    }

    /// `(a: T, b?: U): R` or a parenthesised type. Deciding between the two
    /// needs one token of lookahead past the matching `)`, so a small scan
    /// replaces backtracking here.
    fn parse_fn_or_paren_type(&mut self) -> Result<Type, Diagnostic> {
        if let Some(close) = self.matching_close(self.idx) {
            if self.toks.get(close + 1).is_some_and(|t| t.is_punct("=>")) {
                let sig = self.parse_fn_sig(false)?;
                self.expect_punct("=>")?;
                let ret = self.parse_type()?;
                return Ok(Type::Fn {
                    params: sig.params,
                    ret: Box::new(ret),
                });
            }
        }
        self.expect_punct("(")?;
        let inner = self.parse_type()?;
        self.expect_punct(")")?;
        Ok(Type::Paren(Box::new(inner)))
    }

    /// Index of the token closing the bracket at `open` (which must be one of
    /// `(`, `[`, `{`).
    fn matching_close(&self, open: usize) -> Option<usize> {
        let mut depth = 0i32;
        let mut i = open;
        loop {
            let t = self.toks.get(i)?;
            if matches!(t.kind, TokenKind::Punct) {
                match t.text.as_str() {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(i);
                        }
                    }
                    _ => {}
                }
            }
            if matches!(t.kind, TokenKind::Eof) {
                return None;
            }
            i += 1;
        }
    }

    /// Parse a `(...)` parameter list with types only.
    fn parse_fn_params_only(&mut self) -> Result<Vec<FnParam>, Diagnostic> {
        self.expect_punct("(")?;
        let mut params = Vec::new();
        while !self.at_punct(")") {
            let rest = self.eat_punct("...");
            let name = if matches!(self.cur().kind, TokenKind::Ident)
                && !is_keyword(&self.cur().text)
                && (self.peek(1).is_punct(":")
                    || (self.peek(1).is_punct("?") && self.peek(2).is_punct(":")))
            {
                let n = self.bump().text;
                let _ = self.eat_punct("?");
                self.expect_punct(":")?;
                Some(n)
            } else {
                None
            };
            let optional = self.eat_punct("?");
            let ty = self.parse_type()?;
            params.push(FnParam {
                name,
                ty: Box::new(ty),
                rest,
                optional,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct(")")?;
        Ok(params)
    }

    /// Parse a parameter list with types; stops before `)`.
    fn parse_fn_sig(&mut self, _is_construct: bool) -> Result<FnSig, Diagnostic> {
        let type_params = self.parse_type_params_opt()?;
        self.expect_punct("(")?;
        let mut params = Vec::new();
        while !self.at_punct(")") {
            let rest = self.eat_punct("...");
            let name = if matches!(self.cur().kind, TokenKind::Ident)
                && !is_keyword(&self.cur().text)
                && (self.peek(1).is_punct(":")
                    || (self.peek(1).is_punct("?") && self.peek(2).is_punct(":")))
            {
                let n = self.bump().text;
                let _ = self.eat_punct("?");
                self.expect_punct(":")?;
                Some(n)
            } else {
                None
            };
            let optional = self.eat_punct("?");
            let ty = self.parse_type()?;
            params.push(FnParam {
                name,
                ty: Box::new(ty),
                rest,
                optional,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct(")")?;
        let ret = if self.eat_punct(":") {
            Some(Box::new(self.parse_type()?))
        } else {
            None
        };
        Ok(FnSig {
            type_params,
            params,
            ret,
        })
    }

    fn parse_type_args(&mut self) -> Result<Vec<Type>, Diagnostic> {
        self.expect_punct("<")?;
        let mut args = Vec::new();
        while !self.at_punct(">") {
            args.push(self.parse_type()?);
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_gt()?;
        Ok(args)
    }

    pub fn parse_type_params_opt(&mut self) -> Result<Vec<TypeParam>, Diagnostic> {
        if !self.at_punct("<") {
            return Ok(Vec::new());
        }
        self.bump();
        let mut out = Vec::new();
        while !self.at_punct(">") {
            let _ = self.eat_kw("const") || self.eat_kw("in") || self.eat_kw("out");
            let (name, _) = self.expect_ident("type parameter")?;
            let constraint = if self.eat_kw("extends") {
                Some(Box::new(self.parse_type()?))
            } else {
                None
            };
            let default = if self.eat_punct("=") {
                Some(Box::new(self.parse_type()?))
            } else {
                None
            };
            out.push(TypeParam {
                name,
                constraint,
                default,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_gt()?;
        Ok(out)
    }

    fn parse_type_member(&mut self) -> Result<TypeMember, Diagnostic> {
        let readonly = self.at_kw("readonly")
            && !self.line_break_after(1)
            && !self.peek(1).is_punct(":")
            && !self.peek(1).is_punct("?")
            && !self.type_starts_at(1);
        if readonly {
            self.bump();
        }
        if self.at_kw("new") && self.peek(1).is_punct("(") {
            self.bump();
            let sig = self.parse_fn_sig(true)?;
            return Ok(TypeMember::Construct { sig });
        }
        if self.at_punct("(") {
            let sig = self.parse_fn_sig(false)?;
            return Ok(TypeMember::Call { sig });
        }
        if self.at_punct("[") {
            self.bump();
            let (key, _) = self.expect_ident("index signature key")?;
            self.expect_punct(":")?;
            let key_ty = self.parse_type()?;
            self.expect_punct("]")?;
            self.expect_punct(":")?;
            let ty = self.parse_type()?;
            return Ok(TypeMember::Index {
                key,
                key_ty: Box::new(key_ty),
                ty: Box::new(ty),
            });
        }
        if (self.at_kw("get") || self.at_kw("set"))
            && !self.line_break_after(1)
            && (matches!(self.peek(1).kind, TokenKind::Ident)
                || matches!(self.peek(1).kind, TokenKind::Str)
                || matches!(self.peek(1).kind, TokenKind::Num))
        {
            self.bump();
        }
        let name = self.expect_prop_name()?;
        let optional = self.eat_punct("?");
        if self.at_punct("(") || self.at_punct("<") {
            let type_params = self.parse_type_params_opt()?;
            let params = self.parse_fn_params_only()?;
            let ret = if self.eat_punct(":") {
                Some(Box::new(self.parse_type()?))
            } else {
                None
            };
            return Ok(TypeMember::Method {
                name,
                optional,
                sig: FnSig {
                    type_params,
                    params,
                    ret,
                },
            });
        }
        let ty = if self.eat_punct(":") {
            Some(Box::new(self.parse_type()?))
        } else {
            None
        };
        Ok(TypeMember::Prop {
            name,
            optional,
            readonly,
            ty,
        })
    }
}