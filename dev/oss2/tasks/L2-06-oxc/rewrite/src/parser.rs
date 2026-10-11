//! Hand-written recursive-descent parser for the `oxcmini` JavaScript subset.
//!
//! The parser consumes the token vector produced by [`crate::lexer`] and builds
//! an [`crate::ast::Program`] whose nodes live in an [`crate::arena::Arena`].
//! Operator precedence is handled by precedence climbing; arrow functions are
//! recognised with a bounded speculative parse (checkpoint / rollback of the
//! token cursor) because `(...)` is ambiguous between a parameter list and a
//! parenthesised expression.

use crate::arena::Arena;
use crate::ast::*;
use crate::error::{OxcError, Result};
use crate::lexer::{tokenize, Lexed, Punct, Token, TokenKind, TokenValue};

/// Parses `source` into an arena-allocated AST.
///
/// The returned program (and every node it points at) borrows from `arena`, so
/// the arena must outlive the program.
pub fn parse<'a>(arena: &'a Arena, source: &str) -> Result<Program<'a>> {
    let lexed = tokenize(source)?;
    let mut parser = Parser { arena, source, lexed, pos: 0, last_span: Span::DUMMY, depth: 0 };
    let body = parser.parse_stmt_list(None)?;
    if parser.peek().kind != TokenKind::Eof {
        return Err(parser.error("unexpected token after program", parser.peek().span));
    }
    let span = match body.first() {
        Some(first) => first.span().merge(parser.last_span),
        None => Span::new(0, source.len() as u32, 1, 1),
    };
    Ok(Program { body, span })
}

/// Maximum nesting depth of statements and expressions.
///
/// The parser is recursive, so a pathological input (thousands of nested
/// parentheses) would exhaust the stack. `oxcmini` reports a normal parse
/// error instead of crashing.
pub const MAX_NESTING_DEPTH: u32 = 128;

/// Parser state: a cursor into the token vector.
struct Parser<'a, 's> {
    arena: &'a Arena,
    source: &'s str,
    lexed: Lexed,
    /// Index of the next token.
    pos: usize,
    /// Span of the most recently consumed token.
    last_span: Span,
    /// Current statement/expression nesting depth.
    depth: u32,
}

// ---------------------------------------------------------------------------
// Token cursor helpers
// ---------------------------------------------------------------------------

impl<'a, 's> Parser<'a, 's> {
    /// The token at `pos` (never past `Eof`).
    fn peek(&self) -> Token {
        self.peek_at(0)
    }

    /// The token `offset` positions ahead (clamped to `Eof`).
    fn peek_at(&self, offset: usize) -> Token {
        let index = (self.pos + offset).min(self.lexed.tokens.len() - 1);
        self.lexed.tokens[index]
    }

    /// Consumes and returns the current token.
    fn advance(&mut self) -> Token {
        let token = self.peek();
        if self.pos + 1 < self.lexed.tokens.len() {
            self.pos += 1;
        }
        self.last_span = token.span;
        token
    }

    /// Source text of a token.
    fn text(&self, token: &Token) -> &'s str {
        token.span.text(self.source)
    }

    /// Whether the current token is the given operator.
    fn at(&self, punct: Punct) -> bool {
        self.peek().is_punct(punct)
    }

    /// Whether the current token is the identifier/keyword `keyword`.
    fn at_kw(&self, keyword: &str) -> bool {
        let token = self.peek();
        token.kind == TokenKind::Ident && self.text(&token) == keyword
    }

    /// Whether the token `offset` ahead is the identifier `keyword`.
    fn at_kw_at(&self, offset: usize, keyword: &str) -> bool {
        let token = self.peek_at(offset);
        token.kind == TokenKind::Ident && self.text(&token) == keyword
    }

    /// Consumes the current token if it is `punct`.
    fn eat(&mut self, punct: Punct) -> bool {
        if self.at(punct) {
            self.advance();
            true
        } else {
            false
        }
    }

    /// Consumes and returns the span of the current token if it is `punct`.
    fn expect(&mut self, punct: Punct) -> Result<Span> {
        let token = self.peek();
        if token.is_punct(punct) {
            Ok(self.advance().span)
        } else {
            Err(self.error(&format!("expected `{}`", punct.as_str()), token.span))
        }
    }

    /// Consumes the current token if it is the keyword `keyword`.
    fn eat_kw(&mut self, keyword: &str) -> bool {
        if self.at_kw(keyword) {
            self.advance();
            true
        } else {
            false
        }
    }

    /// Consumes the current token, which must be the keyword `keyword`.
    fn expect_kw(&mut self, keyword: &str) -> Result<Span> {
        let token = self.peek();
        if token.kind == TokenKind::Ident && self.text(&token) == keyword {
            Ok(self.advance().span)
        } else {
            Err(self.error(&format!("expected `{keyword}`"), token.span))
        }
    }

    fn error(&self, message: &str, span: Span) -> OxcError {
        OxcError::new(message, span)
    }

    fn err<T>(&self, message: &str, span: Span) -> Result<T> {
        Err(self.error(message, span))
    }

    /// Allocates `expr` in the arena and returns a reference to it.
    fn expr(&self, expr: Expr<'a>) -> &'a Expr<'a> {
        &*self.arena.alloc(expr)
    }

    /// Allocates `stmt` in the arena and returns a reference to it.
    fn stmt(&self, stmt: Stmt<'a>) -> &'a Stmt<'a> {
        &*self.arena.alloc(stmt)
    }

    /// Interns the text of `token` in the arena.
    fn intern(&self, token: &Token) -> &'a str {
        self.arena.alloc_str(self.text(token))
    }

    /// Identifier of the current token, which must be an identifier.
    fn ident_here(&mut self) -> Result<Ident<'a>> {
        let token = self.peek();
        if token.kind != TokenKind::Ident {
            return self.err("expected an identifier", token.span);
        }
        self.advance();
        Ok(Ident { name: self.intern(&token), span: token.span })
    }

    /// Decoded numeric value of a number token.
    fn num_value(&self, token: &Token) -> f64 {
        match self.lexed.values[token.value.expect("number token carries a value") as usize] {
            TokenValue::Num(value) => value,
            TokenValue::Str(_) => unreachable!("number token carries a number"),
        }
    }

    /// Decoded string value of a string token.
    fn str_value(&self, token: &Token) -> String {
        match &self.lexed.values[token.value.expect("string token carries a value") as usize] {
            TokenValue::Str(value) => value.clone(),
            TokenValue::Num(_) => unreachable!("string token carries a string"),
        }
    }

    /// Ends a statement: `;`, `}`, `Eof` or a line terminator (restricted ASI).
    fn consume_semi(&mut self) -> Result<()> {
        if self.eat(Punct::Semi) {
            return Ok(());
        }
        let next = self.peek();
        if next.kind == TokenKind::Eof || next.is_punct(Punct::RBrace) || next.newline_before {
            return Ok(());
        }
        self.err("expected `;`", next.span)
    }
}

// ---------------------------------------------------------------------------
// Statements
// ---------------------------------------------------------------------------

impl<'a, 's> Parser<'a, 's> {
    /// Parses statements until `closing` (or until `Eof` when `closing` is
    /// `None`).
    fn parse_stmt_list(&mut self, closing: Option<Punct>) -> Result<&'a [Stmt<'a>]> {
        let mut stmts: Vec<Stmt<'a>> = Vec::new();
        loop {
            let token = self.peek();
            if token.kind == TokenKind::Eof {
                break;
            }
            if let Some(punct) = closing {
                if token.is_punct(punct) {
                    break;
                }
            }
            stmts.push(*self.parse_stmt()?);
        }
        Ok(self.arena.alloc_slice(&stmts))
    }

    /// Parses a single statement.
    fn parse_stmt(&mut self) -> Result<&'a Stmt<'a>> {
        self.enter()?;
        let result = self.parse_stmt_inner();
        self.leave();
        result
    }

    fn parse_stmt_inner(&mut self) -> Result<&'a Stmt<'a>> {
        let token = self.peek();

        if token.is_punct(Punct::LBrace) {
            let block = self.parse_block()?;
            return Ok(self.stmt(Stmt::Block(block)));
        }
        if token.is_punct(Punct::Semi) {
            let span = self.advance().span;
            return Ok(self.stmt(Stmt::Empty(span)));
        }

        if token.kind == TokenKind::Ident {
            let keyword = self.text(&token);
            match keyword {
                "var" | "let" | "const" => {
                    let decl = self.parse_var_decl(false)?;
                    self.consume_semi()?;
                    return Ok(self.stmt(Stmt::Var(decl)));
                }
                "function" => {
                    let function = self.parse_function(true)?;
                    return Ok(self.stmt(Stmt::Function(function)));
                }
                "async" if self.at_kw_at(1, "function") => {
                    let function = self.parse_function(true)?;
                    return Ok(self.stmt(Stmt::Function(function)));
                }
                "class" => {
                    let class = self.parse_class(true)?;
                    return Ok(self.stmt(Stmt::Class(class)));
                }
                "if" => {
                    let if_stmt = self.parse_if()?;
                    return Ok(self.stmt(Stmt::If(if_stmt)));
                }
                "for" => return self.parse_for(),
                "while" => {
                    let while_stmt = self.parse_while()?;
                    return Ok(self.stmt(Stmt::While(while_stmt)));
                }
                "return" => return self.parse_return(),
                "debugger" => {
                    let span = self.advance().span;
                    self.consume_semi()?;
                    return Ok(self.stmt(Stmt::Debugger(span)));
                }
                "break" | "continue" => return self.parse_break_continue(),
                _ => {}
            }
        }

        let start = self.peek().span;
        let expr = self.parse_expr(true)?;
        self.consume_semi()?;
        let span = start.merge(self.last_span);
        Ok(self.stmt(Stmt::Expr { expr, span }))
    }

    fn parse_block(&mut self) -> Result<BlockStmt<'a>> {
        let start = self.expect(Punct::LBrace)?;
        let body = self.parse_stmt_list(Some(Punct::RBrace))?;
        let close = self.expect(Punct::RBrace)?;
        Ok(BlockStmt { body, span: start.merge(close) })
    }

    /// Parses `let a = 1, b = 2;` style declarations.
    ///
    /// `for_head` relaxes the "`const` must be initialised" rule, because in a
    /// `for (const x of y)` head the binding is initialised by the loop.
    fn parse_var_decl(&mut self, for_head: bool) -> Result<VarDecl<'a>> {
        let keyword = self.peek().span;
        let kind = if self.eat_kw("var") {
            DeclKind::Var
        } else if self.eat_kw("let") {
            DeclKind::Let
        } else if self.eat_kw("const") {
            DeclKind::Const
        } else {
            return self.err("expected a variable declaration keyword", keyword);
        };

        let mut decls = Vec::new();
        loop {
            let name = self.ident_here()?;
            let init = if self.eat(Punct::Eq) { Some(self.parse_assign(true)?) } else { None };
            if kind == DeclKind::Const && init.is_none() && !for_head {
                return self.err("`const` declarations must be initialised", name.span);
            }
            let span = name.span.merge(init.map_or(name.span, |e| e.span()));
            decls.push(Declarator { name, init, span });
            if !self.eat(Punct::Comma) {
                break;
            }
        }
        let span = keyword.merge(decls.last().expect("at least one declarator").span);
        Ok(VarDecl { kind, decls: self.arena.alloc_slice(&decls), span })
    }

    fn parse_if(&mut self) -> Result<IfStmt<'a>> {
        let start = self.expect_kw("if")?;
        self.expect(Punct::LParen)?;
        let test = self.parse_expr(true)?;
        self.expect(Punct::RParen)?;
        let consequent = self.parse_stmt()?;
        let alternate = if self.eat_kw("else") { Some(self.parse_stmt()?) } else { None };
        let span = start.merge(self.last_span);
        Ok(IfStmt { test, consequent, alternate, span })
    }

    fn parse_while(&mut self) -> Result<WhileStmt<'a>> {
        let start = self.expect_kw("while")?;
        self.expect(Punct::LParen)?;
        let test = self.parse_expr(true)?;
        self.expect(Punct::RParen)?;
        let body = self.parse_stmt()?;
        let span = start.merge(self.last_span);
        Ok(WhileStmt { test, body, span })
    }

    /// `for (...)`, including the `for ... in` form (`for ... of` is out of
    /// scope and reported as an error).
    fn parse_for(&mut self) -> Result<&'a Stmt<'a>> {
        let start = self.expect_kw("for")?;
        self.expect(Punct::LParen)?;

        let init = if self.at(Punct::Semi) {
            None
        } else if self.at_kw("var") || self.at_kw("let") || self.at_kw("const") {
            Some(ForInit::Var(self.parse_var_decl(true)?))
        } else {
            Some(ForInit::Expr(self.parse_expr(false)?))
        };

        if self.at_kw("of") {
            return self.err("`for ... of` is not supported by oxcmini", self.peek().span);
        }

        if self.at_kw("in") {
            self.advance();
            let right = self.parse_expr(true)?;
            self.expect(Punct::RParen)?;
            let body = self.parse_stmt()?;
            let left = match init {
                Some(ForInit::Var(mut decl)) => {
                    if decl.decls.len() != 1 || decl.decls[0].init.is_some() {
                        return self.err(
                            "`for ... in` needs a single declarator without initialiser",
                            decl.span,
                        );
                    }
                    decl.span = decl.span.merge(right.span());
                    ForInTarget::Var(decl)
                }
                Some(ForInit::Expr(expr)) => ForInTarget::Expr(expr),
                None => return self.err("`for ... in` needs a binding target", start),
            };
            let span = start.merge(self.last_span);
            return Ok(self.stmt(Stmt::ForIn(ForInStmt { left, right, body, span })));
        }

        self.expect(Punct::Semi)?;
        let test = if self.at(Punct::Semi) { None } else { Some(self.parse_expr(true)?) };
        self.expect(Punct::Semi)?;
        let update = if self.at(Punct::RParen) { None } else { Some(self.parse_expr(true)?) };
        self.expect(Punct::RParen)?;
        let body = self.parse_stmt()?;
        let span = start.merge(self.last_span);
        Ok(self.stmt(Stmt::For(ForStmt { init, test, update, body, span })))
    }

    fn parse_return(&mut self) -> Result<&'a Stmt<'a>> {
        let start = self.expect_kw("return")?;
        let value = if self.at(Punct::Semi)
            || self.at(Punct::RBrace)
            || self.peek().kind == TokenKind::Eof
            || self.peek().newline_before
        {
            None
        } else {
            Some(self.parse_expr(true)?)
        };
        self.consume_semi()?;
        let span = start.merge(self.last_span);
        Ok(self.stmt(Stmt::Return { value, span }))
    }

    fn parse_break_continue(&mut self) -> Result<&'a Stmt<'a>> {
        let token = self.peek();
        let start = self.advance().span;
        if self.peek().kind == TokenKind::Ident && !self.peek().newline_before {
            return self.err(
                "labelled `break`/`continue` is not supported by oxcmini",
                self.peek().span,
            );
        }
        self.consume_semi()?;
        let span = start.merge(self.last_span);
        let is_break = self.text(&token) == "break";
        Ok(self.stmt(if is_break { Stmt::Break(span) } else { Stmt::Continue(span) }))
    }
}

// ---------------------------------------------------------------------------
// Functions and classes
// ---------------------------------------------------------------------------

impl<'a, 's> Parser<'a, 's> {
    /// Parses `function [*] name?(params) { ... }` plus an optional leading
    /// `async` keyword.
    fn parse_function(&mut self, require_id: bool) -> Result<Function<'a>> {
        let r#async = self.at_kw("async");
        let start = if r#async { self.advance().span } else { self.peek().span };
        self.expect_kw("function")?;
        let generator = self.eat(Punct::Star);

        let id = if self.peek().kind == TokenKind::Ident {
            Some(self.ident_here()?)
        } else if require_id {
            return self.err("expected a function name", self.peek().span);
        } else {
            None
        };

        let params = self.parse_params()?;
        let body = self.parse_block()?;
        let span = start.merge(body.span);
        Ok(Function { id, params, body, r#async, generator, span })
    }

    fn parse_params(&mut self) -> Result<&'a [Ident<'a>]> {
        self.expect(Punct::LParen)?;
        let mut params = Vec::new();
        while !self.at(Punct::RParen) {
            if self.at(Punct::DotDotDot) {
                return self.err("rest parameters are not supported by oxcmini", self.peek().span);
            }
            params.push(self.ident_here()?);
            if !self.eat(Punct::Comma) {
                break;
            }
        }
        self.expect(Punct::RParen)?;
        Ok(self.arena.alloc_slice(&params))
    }

    /// Parses `class Name?( extends Base)? { ... }`.
    fn parse_class(&mut self, require_id: bool) -> Result<ClassDecl<'a>> {
        let start = self.expect_kw("class")?;
        let id = if self.peek().kind == TokenKind::Ident {
            self.ident_here()?
        } else if require_id {
            return self.err("expected a class name", self.peek().span);
        } else {
            Ident { name: "", span: start }
        };
        let super_class = if self.eat_kw("extends") { Some(self.parse_lhs()?) } else { None };
        let body = self.parse_class_body()?;
        let span = start.merge(self.last_span);
        Ok(ClassDecl { id, super_class, body, span })
    }

    fn parse_class_body(&mut self) -> Result<&'a [ClassMember<'a>]> {
        self.expect(Punct::LBrace)?;
        let mut members = Vec::new();
        while !self.at(Punct::RBrace) {
            members.push(self.parse_class_member()?);
            self.eat(Punct::Semi);
        }
        self.expect(Punct::RBrace)?;
        Ok(self.arena.alloc_slice(&members))
    }

    /// One class member. `static`, `async` and `*` are recognised only when
    /// they are followed by a member key, so `static() {}` and `async = 1`
    /// remain members named `static`/`async`.
    fn parse_class_member(&mut self) -> Result<ClassMember<'a>> {
        let start = self.peek().span;
        let is_static = self.at_kw("static") && self.starts_member_key(1);
        if is_static {
            self.advance();
        }
        let r#async = self.at_kw("async") && self.starts_member_key(1);
        if r#async {
            self.advance();
        }
        let generator = self.eat(Punct::Star);

        let key = self.parse_property_key()?;

        let kind = if self.at(Punct::LParen) {
            let params = self.parse_params()?;
            let body = self.parse_block()?;
            let is_constructor = key.name() == Some("constructor");
            ClassMemberKind::Method {
                key,
                params,
                body,
                r#async,
                generator,
                kind: if is_constructor { MethodKind::Constructor } else { MethodKind::Method },
            }
        } else {
            let value = if self.eat(Punct::Eq) { Some(self.parse_assign(true)?) } else { None };
            ClassMemberKind::Property { key, value }
        };

        let span = start.merge(self.last_span);
        Ok(ClassMember { kind, span, is_static })
    }

    /// Whether the token `offset` ahead can start a member key.
    fn starts_member_key(&self, offset: usize) -> bool {
        let token = self.peek_at(offset);
        matches!(token.kind, TokenKind::Ident | TokenKind::Str | TokenKind::Num) || token.is_punct(Punct::Star)
    }

    /// Parses an identifier / string / numeric property key.
    fn parse_property_key(&mut self) -> Result<PropertyKey<'a>> {
        let token = self.peek();
        match token.kind {
            TokenKind::Ident => {
                self.advance();
                Ok(PropertyKey::Ident(Ident { name: self.intern(&token), span: token.span }))
            }
            TokenKind::Str => {
                self.advance();
                let value = self.str_value(&token);
                Ok(PropertyKey::Str(self.arena.alloc_str(&value), token.span))
            }
            TokenKind::Num => {
                self.advance();
                Ok(PropertyKey::Number(self.num_value(&token), token.span))
            }
            _ => self.err("expected a property key", token.span),
        }
    }

    /// Parses the key of a member access (`a.key`), allowing keywords.
    fn parse_member_key(&mut self) -> Result<Ident<'a>> {
        let token = self.peek();
        if token.kind == TokenKind::Ident {
            self.advance();
            Ok(Ident { name: self.intern(&token), span: token.span })
        } else {
            self.err("expected a property name after `.`", token.span)
        }
    }
}

// ---------------------------------------------------------------------------
// Expressions
// ---------------------------------------------------------------------------

/// Binary operator families (arithmetic/comparison vs. short-circuiting).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinKind {
    /// Plain binary operator.
    Binary(BinaryOp),
    /// Short-circuiting operator.
    Logical(LogicalOp),
}

impl<'a, 's> Parser<'a, 's> {
    /// Enters a nesting level, refusing to recurse past [`MAX_NESTING_DEPTH`].
    fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_NESTING_DEPTH {
            let span = self.peek().span;
            self.depth -= 1;
            return self.err(&format!("nesting deeper than {MAX_NESTING_DEPTH} is not supported"), span);
        }
        Ok(())
    }

    /// Leaves a nesting level.
    fn leave(&mut self) {
        self.depth -= 1;
    }

    /// Parses a comma-separated expression sequence.
    fn parse_expr(&mut self, allow_in: bool) -> Result<&'a Expr<'a>> {
        self.enter()?;
        let result = self.parse_expr_inner(allow_in);
        self.leave();
        result
    }

    fn parse_expr_inner(&mut self, allow_in: bool) -> Result<&'a Expr<'a>> {
        let first = self.parse_assign(allow_in)?;
        if !self.at(Punct::Comma) {
            return Ok(first);
        }
        let start = first.span();
        let mut items: Vec<Expr<'a>> = vec![*first];
        while self.eat(Punct::Comma) {
            items.push(*self.parse_assign(allow_in)?);
        }
        let span = start.merge(items.last().expect("non-empty").span());
        let items = self.arena.alloc_slice(&items);
        Ok(self.expr(Expr::Sequence { items, span }))
    }

    /// Assignment (right associative) and arrow functions.
    fn parse_assign(&mut self, allow_in: bool) -> Result<&'a Expr<'a>> {
        if let Some(arrow) = self.try_parse_arrow()? {
            return Ok(arrow);
        }
        let left = self.parse_conditional(allow_in)?;
        let Some(op) = self.assign_op() else { return Ok(left) };
        let op_span = self.peek().span;
        self.advance();
        let value = self.parse_assign(allow_in)?;
        if !left.is_simple_target() {
            return self.err("invalid assignment target", op_span);
        }
        let span = left.span().merge(value.span());
        Ok(self.expr(Expr::Assign(AssignExpr { target: left, op, value, span })))
    }

    /// `test ? consequent : alternate`
    fn parse_conditional(&mut self, allow_in: bool) -> Result<&'a Expr<'a>> {
        let test = self.parse_binary(0, allow_in)?;
        if !self.at(Punct::Question) {
            return Ok(test);
        }
        self.advance();
        let consequent = self.parse_assign(true)?;
        self.expect(Punct::Colon)?;
        let alternate = self.parse_assign(allow_in)?;
        let span = test.span().merge(alternate.span());
        Ok(self.expr(Expr::Cond(CondExpr { test, consequent, alternate, span })))
    }

    /// Precedence climbing over binary and logical operators.
    ///
    /// Precedence table (higher binds tighter), matching the ECMAScript
    /// specification for the supported operators:
    /// 1 `??`, 2 `||`, 3 `&&`, 4 `|`, 5 `^`, 6 `&`, 7 `== != === !==`,
    /// 8 `< <= > >= instanceof in`, 9 `<< >> >>>`, 10 `+ -`, 11 `* / %`,
    /// 12 `**` (right associative).
    fn parse_binary(&mut self, min_prec: u8, allow_in: bool) -> Result<&'a Expr<'a>> {
        let mut left = self.parse_unary()?;
        loop {
            let Some(kind) = self.binary_op(allow_in) else { break };
            let (prec, right_assoc) = match kind {
                BinKind::Binary(op) => (binary_prec(op), op == BinaryOp::Pow),
                BinKind::Logical(LogicalOp::Nullish) => (1, false),
                BinKind::Logical(LogicalOp::Or) => (2, false),
                BinKind::Logical(LogicalOp::And) => (3, false),
            };
            if prec < min_prec {
                break;
            }
            let op_token = self.peek();
            self.advance();
            let next_min = if right_assoc { prec } else { prec + 1 };
            let right = self.parse_binary(next_min, allow_in)?;
            let op_span = op_token.span;
            let span = left.span().merge(right.span());
            left = match kind {
                BinKind::Binary(op) => self.expr(Expr::Binary(BinaryExpr {
                    left,
                    op,
                    right,
                    op_span,
                    span,
                })),
                BinKind::Logical(op) => {
                    self.expr(Expr::Logical(LogicalExpr { left, op, right, span }))
                }
            };
        }
        Ok(left)
    }

    /// Prefix operators and prefix `++`/`--`.
    fn parse_unary(&mut self) -> Result<&'a Expr<'a>> {
        let token = self.peek();
        let op = match token.kind {
            TokenKind::Ident => match self.text(&token) {
                "typeof" => Some(UnaryOp::Typeof),
                "void" => Some(UnaryOp::Void),
                "delete" => Some(UnaryOp::Delete),
                "await" => {
                    return self.err("`await` is not supported by oxcmini", token.span);
                }
                "yield" => {
                    return self.err("`yield` is not supported by oxcmini", token.span);
                }
                _ => None,
            },
            TokenKind::Punct(punct) => match punct {
                Punct::Bang => Some(UnaryOp::Not),
                Punct::Minus => Some(UnaryOp::Neg),
                Punct::Plus => Some(UnaryOp::Plus),
                Punct::Tilde => Some(UnaryOp::BitNot),
                _ => None,
            },
            _ => None,
        };

        if let Some(op) = op {
            let start = self.advance().span;
            let argument = self.parse_unary()?;
            let span = start.merge(argument.span());
            return Ok(self.expr(Expr::Unary(UnaryExpr { op, argument, span })));
        }

        if token.is_punct(Punct::PlusPlus) || token.is_punct(Punct::MinusMinus) {
            let op = if token.is_punct(Punct::PlusPlus) { UpdateOp::Inc } else { UpdateOp::Dec };
            let start = self.advance().span;
            let argument = self.parse_unary()?;
            if !argument.is_simple_target() {
                return self.err("invalid update target", start);
            }
            let span = start.merge(argument.span());
            return Ok(self.expr(Expr::Update(UpdateExpr { op, argument, prefix: true, span })));
        }

        self.parse_postfix()
    }

    /// Postfix `++`/`--` (never across a line terminator).
    fn parse_postfix(&mut self) -> Result<&'a Expr<'a>> {
        let mut expr = self.parse_lhs()?;
        loop {
            let token = self.peek();
            if !token.is_punct(Punct::PlusPlus) && !token.is_punct(Punct::MinusMinus) {
                break;
            }
            if token.newline_before || !expr.is_simple_target() {
                break;
            }
            let op = if token.is_punct(Punct::PlusPlus) { UpdateOp::Inc } else { UpdateOp::Dec };
            self.advance();
            let span = expr.span().merge(self.last_span);
            expr = self.expr(Expr::Update(UpdateExpr { op, argument: expr, prefix: false, span }));
        }
        Ok(expr)
    }

    /// Member accesses, optional chains and calls (all left associative).
    fn parse_lhs(&mut self) -> Result<&'a Expr<'a>> {
        let mut expr = if self.at_kw("new") { self.parse_new()? } else { self.parse_primary()? };
        loop {
            let token = self.peek();
            if token.is_punct(Punct::Dot) {
                self.advance();
                let key = self.parse_member_key()?;
                let span = expr.span().merge(key.span);
                expr = self.expr(Expr::Member(MemberExpr {
                    object: expr,
                    property: MemberProp::Ident(key),
                    optional: false,
                    span,
                }));
            } else if token.is_punct(Punct::LBracket) {
                self.advance();
                let index = self.parse_expr(true)?;
                let close = self.expect(Punct::RBracket)?;
                let span = expr.span().merge(close);
                expr = self.expr(Expr::Member(MemberExpr {
                    object: expr,
                    property: MemberProp::Computed(index),
                    optional: false,
                    span,
                }));
            } else if token.is_punct(Punct::QuestionDot) {
                self.advance();
                if self.at(Punct::LParen) {
                    let arguments = self.parse_args()?;
                    let span = expr.span().merge(self.last_span);
                    expr = self.expr(Expr::Call(CallExpr {
                        callee: expr,
                        arguments,
                        optional: true,
                        span,
                    }));
                } else if self.at(Punct::LBracket) {
                    self.advance();
                    let index = self.parse_expr(true)?;
                    let close = self.expect(Punct::RBracket)?;
                    let span = expr.span().merge(close);
                    expr = self.expr(Expr::Member(MemberExpr {
                        object: expr,
                        property: MemberProp::Computed(index),
                        optional: true,
                        span,
                    }));
                } else {
                    let key = self.parse_member_key()?;
                    let span = expr.span().merge(key.span);
                    expr = self.expr(Expr::Member(MemberExpr {
                        object: expr,
                        property: MemberProp::Ident(key),
                        optional: true,
                        span,
                    }));
                }
            } else if token.is_punct(Punct::LParen) {
                let arguments = self.parse_args()?;
                let span = expr.span().merge(self.last_span);
                expr = self.expr(Expr::Call(CallExpr {
                    callee: expr,
                    arguments,
                    optional: false,
                    span,
                }));
            } else {
                break;
            }
        }
        Ok(expr)
    }

    /// `new Callee(args)` — the callee is a member chain without calls.
    fn parse_new(&mut self) -> Result<&'a Expr<'a>> {
        let start = self.advance().span;
        let mut callee = if self.at_kw("new") { self.parse_new()? } else { self.parse_primary()? };
        loop {
            let token = self.peek();
            if token.is_punct(Punct::Dot) {
                self.advance();
                let key = self.parse_member_key()?;
                let span = callee.span().merge(key.span);
                callee = self.expr(Expr::Member(MemberExpr {
                    object: callee,
                    property: MemberProp::Ident(key),
                    optional: false,
                    span,
                }));
            } else if token.is_punct(Punct::LBracket) {
                self.advance();
                let index = self.parse_expr(true)?;
                let close = self.expect(Punct::RBracket)?;
                let span = callee.span().merge(close);
                callee = self.expr(Expr::Member(MemberExpr {
                    object: callee,
                    property: MemberProp::Computed(index),
                    optional: false,
                    span,
                }));
            } else {
                break;
            }
        }
        let arguments = if self.at(Punct::LParen) { self.parse_args()? } else { &[] };
        let span = start.merge(self.last_span);
        Ok(self.expr(Expr::New(NewExpr { callee, arguments, span })))
    }

    /// Parses `...expr`.
    fn parse_spread(&mut self) -> Result<&'a Expr<'a>> {
        let start = self.expect(Punct::DotDotDot)?;
        let argument = self.parse_assign(true)?;
        let span = start.merge(argument.span());
        Ok(self.expr(Expr::Spread(SpreadElement { argument, span })))
    }

    fn parse_args(&mut self) -> Result<&'a [Expr<'a>]> {
        self.expect(Punct::LParen)?;
        let mut args: Vec<Expr<'a>> = Vec::new();
        while !self.at(Punct::RParen) {
            if self.at(Punct::DotDotDot) {
                let spread = self.parse_spread()?;
                args.push(*spread);
            } else {
                args.push(*self.parse_assign(true)?);
            }
            if !self.eat(Punct::Comma) {
                break;
            }
        }
        self.expect(Punct::RParen)?;
        Ok(self.arena.alloc_slice(&args))
    }

    /// Primary expressions: literals, identifiers, parenthesised expressions,
    /// array/object literals, functions, classes and (via [`Self::try_parse_arrow`])
    /// arrow functions.
    fn parse_primary(&mut self) -> Result<&'a Expr<'a>> {
        let token = self.peek();
        match token.kind {
            TokenKind::Num => {
                self.advance();
                let value = self.num_value(&token);
                Ok(self.expr(Expr::Number(NumberLit { value, span: token.span })))
            }
            TokenKind::Str => {
                self.advance();
                let value = self.str_value(&token);
                let value = self.arena.alloc_str(&value);
                Ok(self.expr(Expr::Str(StrLit { value, span: token.span })))
            }
            TokenKind::Punct(punct) => match punct {
                Punct::LParen => {
                    // Parentheses do not create a node; the inner span is kept.
                    self.advance();
                    let expr = self.parse_expr(true)?;
                    self.expect(Punct::RParen)?;
                    Ok(expr)
                }
                Punct::LBracket => self.parse_array(),
                Punct::LBrace => self.parse_object(),
                _ => self.err("unexpected token", token.span),
            },
            TokenKind::Ident => {
                let keyword = self.text(&token);
                match keyword {
                    "true" => {
                        self.advance();
                        Ok(self.expr(Expr::Bool(BoolLit { value: true, span: token.span })))
                    }
                    "false" => {
                        self.advance();
                        Ok(self.expr(Expr::Bool(BoolLit { value: false, span: token.span })))
                    }
                    "null" => {
                        self.advance();
                        Ok(self.expr(Expr::Null(token.span)))
                    }
                    "this" => {
                        self.advance();
                        Ok(self.expr(Expr::This(token.span)))
                    }
                    "function" => {
                        let function = self.parse_function(false)?;
                        Ok(self.expr(Expr::Function(function)))
                    }
                    "class" => {
                        let class = self.parse_class(false)?;
                        Ok(self.expr(Expr::Class(ClassExpr {
                            id: if class.id.name.is_empty() { None } else { Some(class.id) },
                            super_class: class.super_class,
                            body: class.body,
                            span: class.span,
                        })))
                    }
                    "super" => self.err("`super` is not supported by oxcmini", token.span),
                    _ => {
                        if is_reserved(keyword) {
                            return self.err(&format!("unexpected keyword `{keyword}`"), token.span);
                        }
                        self.advance();
                        let name = self.intern(&token);
                        Ok(self.expr(Expr::Ident(Ident { name, span: token.span })))
                    }
                }
            }
            TokenKind::Eof => self.err("unexpected end of input", token.span),
        }
    }

    fn parse_array(&mut self) -> Result<&'a Expr<'a>> {
        let start = self.expect(Punct::LBracket)?;
        let mut elements: Vec<Option<&'a Expr<'a>>> = Vec::new();
        while !self.at(Punct::RBracket) {
            if self.at(Punct::Comma) {
                self.advance();
                elements.push(None);
                continue;
            }
            if self.at(Punct::DotDotDot) {
                elements.push(Some(self.parse_spread()?));
            } else {
                elements.push(Some(self.parse_assign(true)?));
            }
            if !self.eat(Punct::Comma) {
                break;
            }
        }
        let close = self.expect(Punct::RBracket)?;
        let span = start.merge(close);
        let elements = self.arena.alloc_slice(&elements);
        Ok(self.expr(Expr::Array(ArrayExpr { elements, span })))
    }

    fn parse_object(&mut self) -> Result<&'a Expr<'a>> {
        let start = self.expect(Punct::LBrace)?;
        let mut properties = Vec::new();
        while !self.at(Punct::RBrace) {
            properties.push(self.parse_property()?);
            if !self.eat(Punct::Comma) {
                break;
            }
        }
        let close = self.expect(Punct::RBrace)?;
        let span = start.merge(close);
        let properties = self.arena.alloc_slice(&properties);
        Ok(self.expr(Expr::Object(ObjectExpr { properties, span })))
    }

    fn parse_property(&mut self) -> Result<Property<'a>> {
        let start = self.peek().span;

        if self.at(Punct::DotDotDot) {
            self.advance();
            let argument = self.parse_assign(true)?;
            let span = start.merge(argument.span());
            return Ok(Property {
                key: PropertyKey::Ident(Ident { name: "", span: Span::DUMMY }),
                value: Some(self.expr(Expr::Spread(SpreadElement { argument, span }))),
                span,
                shorthand: false,
                method: false,
                spread: true,
            });
        }

        let key = self.parse_property_key()?;

        if self.at(Punct::Colon) {
            self.advance();
            let value = self.parse_assign(true)?;
            let span = start.merge(value.span());
            return Ok(Property {
                key,
                value: Some(value),
                span,
                shorthand: false,
                method: false,
                spread: false,
            });
        }

        if self.at(Punct::LParen) {
            let params = self.parse_params()?;
            let body = self.parse_block()?;
            let span = start.merge(body.span);
            let function = Function { id: None, params, body, r#async: false, generator: false, span };
            return Ok(Property {
                key,
                value: Some(self.expr(Expr::Function(function))),
                span,
                shorthand: false,
                method: true,
                spread: false,
            });
        }

        match key {
            PropertyKey::Ident(ident) => {
                if self.at(Punct::Eq) {
                    return self
                        .err("shorthand property defaults are not supported", self.peek().span);
                }
                Ok(Property {
                    key,
                    value: Some(self.expr(Expr::Ident(ident))),
                    span: start.merge(ident.span),
                    shorthand: true,
                    method: false,
                    spread: false,
                })
            }
            _ => self.err("expected `:` after property key", self.peek().span),
        }
    }

    /// Speculative arrow-function parse: `x => ...`, `(...) => ...`,
    /// `async x => ...` and `async (...) => ...`. Returns `None` (with the
    /// cursor restored) when the tokens do not form an arrow function.
    fn try_parse_arrow(&mut self) -> Result<Option<&'a Expr<'a>>> {
        let checkpoint = self.pos;
        let result = self.try_parse_arrow_inner();
        match result {
            Ok(Some(expr)) => Ok(Some(expr)),
            _ => {
                self.pos = checkpoint;
                self.last_span = self.peek_at(0).span;
                Ok(None)
            }
        }
    }

    fn try_parse_arrow_inner(&mut self) -> Result<Option<&'a Expr<'a>>> {
        let start = self.peek().span;

        let r#async = if self.at_kw("async") {
            let next = self.peek_at(1);
            let can_be_async_arrow =
                !next.newline_before && (next.is_punct(Punct::LParen) || next.kind == TokenKind::Ident);
            if !can_be_async_arrow {
                return Ok(None);
            }
            self.advance();
            true
        } else {
            false
        };

        let params = if self.peek().kind == TokenKind::Ident {
            let token = self.advance();
            let name = self.intern(&token);
            self.arena.alloc_slice(&[Ident { name, span: token.span }])
        } else if self.at(Punct::LParen) {
            self.parse_params()?
        } else {
            return Ok(None);
        };

        if !self.at(Punct::Arrow) {
            return Ok(None);
        }
        self.advance();

        let body = if self.at(Punct::LBrace) {
            ArrowBody::Block(self.parse_block()?)
        } else {
            ArrowBody::Expr(self.parse_assign(true)?)
        };
        let span = start.merge(self.last_span);
        Ok(Some(self.expr(Expr::Arrow(ArrowExpr { params, body, r#async, span }))))
    }

    /// Assignment operator at the cursor, if any.
    fn assign_op(&self) -> Option<AssignOp> {
        let punct = self.peek().punct()?;
        Some(match punct {
            Punct::Eq => AssignOp::Assign,
            Punct::PlusEq => AssignOp::Add,
            Punct::MinusEq => AssignOp::Sub,
            Punct::StarEq => AssignOp::Mul,
            Punct::SlashEq => AssignOp::Div,
            Punct::PercentEq => AssignOp::Mod,
            Punct::StarStarEq => AssignOp::Pow,
            Punct::ShlEq => AssignOp::Shl,
            Punct::ShrEq => AssignOp::Shr,
            Punct::UShrEq => AssignOp::UShr,
            Punct::AndEq => AssignOp::BitAnd,
            Punct::OrEq => AssignOp::BitOr,
            Punct::CaretEq => AssignOp::BitXor,
            Punct::AmpEq => AssignOp::And,
            Punct::PipeEq => AssignOp::Or,
            Punct::QuestionQuestionEq => AssignOp::Nullish,
            _ => return None,
        })
    }

    /// Binary/logical operator at the cursor, if any.
    fn binary_op(&self, allow_in: bool) -> Option<BinKind> {
        let token = self.peek();
        match token.kind {
            TokenKind::Punct(punct) => Some(match punct {
                Punct::Plus => BinKind::Binary(BinaryOp::Add),
                Punct::Minus => BinKind::Binary(BinaryOp::Sub),
                Punct::Star => BinKind::Binary(BinaryOp::Mul),
                Punct::Slash => BinKind::Binary(BinaryOp::Div),
                Punct::Percent => BinKind::Binary(BinaryOp::Mod),
                Punct::StarStar => BinKind::Binary(BinaryOp::Pow),
                Punct::EqEq => BinKind::Binary(BinaryOp::Eq),
                Punct::NotEq => BinKind::Binary(BinaryOp::Ne),
                Punct::EqEqEq => BinKind::Binary(BinaryOp::StrictEq),
                Punct::NotEqEq => BinKind::Binary(BinaryOp::StrictNe),
                Punct::Lt => BinKind::Binary(BinaryOp::Lt),
                Punct::LtEq => BinKind::Binary(BinaryOp::Le),
                Punct::Gt => BinKind::Binary(BinaryOp::Gt),
                Punct::GtEq => BinKind::Binary(BinaryOp::Ge),
                Punct::Shl => BinKind::Binary(BinaryOp::Shl),
                Punct::Shr => BinKind::Binary(BinaryOp::Shr),
                Punct::UShr => BinKind::Binary(BinaryOp::UShr),
                Punct::And => BinKind::Binary(BinaryOp::BitAnd),
                Punct::Or => BinKind::Binary(BinaryOp::BitOr),
                Punct::Caret => BinKind::Binary(BinaryOp::BitXor),
                Punct::Amp => BinKind::Logical(LogicalOp::And),
                Punct::Pipe => BinKind::Logical(LogicalOp::Or),
                Punct::QuestionQuestion => BinKind::Logical(LogicalOp::Nullish),
                _ => return None,
            }),
            TokenKind::Ident => match self.text(&token) {
                "instanceof" => Some(BinKind::Binary(BinaryOp::Instanceof)),
                "in" if allow_in => Some(BinKind::Binary(BinaryOp::In)),
                _ => None,
            },
            _ => None,
        }
    }
}

/// Precedence of the binary operators (see [`Parser::parse_binary`]).
fn binary_prec(op: BinaryOp) -> u8 {
    match op {
        BinaryOp::Eq | BinaryOp::Ne | BinaryOp::StrictEq | BinaryOp::StrictNe => 7,
        BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge | BinaryOp::In
        | BinaryOp::Instanceof => 8,
        BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr => 9,
        BinaryOp::Add | BinaryOp::Sub => 10,
        BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => 11,
        BinaryOp::Pow => 12,
        BinaryOp::BitOr => 4,
        BinaryOp::BitXor => 5,
        BinaryOp::BitAnd => 6,
    }
}

/// Reserved words that may not be used as plain identifiers in expression
/// position (the mutually exclusive future-reserved words are intentionally
/// left out: they are accepted as identifiers, like sloppy-mode engines do).
fn is_reserved(word: &str) -> bool {
    matches!(
        word,
        "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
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
            | "function"
            | "if"
            | "import"
            | "in"
            | "instanceof"
            | "new"
            | "null"
            | "return"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typeof"
            | "var"
            | "void"
            | "while"
            | "with"
    )
}
