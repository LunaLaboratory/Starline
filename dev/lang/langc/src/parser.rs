//! Lang構文解析器 (手書き再帰下降 + Pratt)。
//!
//! 注意 (実装上の確定・要ユーザー追認): 波括弧なしブロックは字下げ列で区切る
//! (formatterが正規形を強制する前提)。SYNTAX.md原則2「インデントは意味を
//! 持たない」の厳密化であり、例3のような `{}` なし例を通すために必要。

use crate::ast::*;
use crate::lexer::{SpTok, Tok};
use std::fmt;

/// 構文エラー。
#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "parse error at {}:{}: {}", self.line, self.col, self.msg)
    }
}

impl std::error::Error for ParseError {}

fn same_kind(a: &Tok, b: &Tok) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

pub struct Parser {
    toks: Vec<SpTok>,
    pos: usize,
}

impl Parser {
    pub fn new(toks: Vec<SpTok>) -> Self {
        Self { toks, pos: 0 }
    }

    fn peek(&self) -> &SpTok {
        &self.toks[self.pos]
    }

    fn peek_tok(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn bump(&mut self) -> SpTok {
        let t = self.toks[self.pos].clone();
        if !matches!(t.tok, Tok::Eof) {
            self.pos += 1;
        }
        t
    }

    fn err<T>(&self, msg: String) -> Result<T, ParseError> {
        Err(ParseError {
            line: self.peek().line,
            col: self.peek().col,
            msg,
        })
    }

    fn skip_nl(&mut self) {
        while matches!(self.peek_tok(), Tok::Newline) {
            self.bump();
        }
    }

    fn expect(&mut self, want: Tok, what: &str) -> Result<SpTok, ParseError> {
        if same_kind(self.peek_tok(), &want) {
            Ok(self.bump())
        } else {
            self.err(format!("expected {what}, found {:?}", self.peek_tok()))
        }
    }

    fn expect_ident(&mut self, what: &str) -> Result<(String, usize, usize), ParseError> {
        match self.peek().clone() {
            SpTok {
                tok: Tok::Ident(name),
                line,
                col,
            } => {
                self.bump();
                Ok((name, line, col))
            }
            _ => self.err(format!("expected {what}")),
        }
    }

    pub fn parse_program(mut self) -> Result<Vec<Item>, ParseError> {
        let mut items = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.peek_tok(), Tok::Eof) {
                break;
            }
            items.push(self.parse_item()?);
        }
        Ok(items)
    }

    fn parse_item(&mut self) -> Result<Item, ParseError> {
        match self.peek_tok() {
            Tok::Fn => Ok(Item::Fn(self.parse_fn()?)),
            Tok::Struct => Ok(Item::Struct(self.parse_struct()?)),
            Tok::Enum => Ok(Item::Enum(self.parse_enum()?)),
            _ => self.err("expected `fn`, `struct` or `enum`".into()),
        }
    }

    fn parse_fn(&mut self) -> Result<FnDef, ParseError> {
        let head = self.bump(); // fn
        let (name, _, _) = self.expect_ident("function name")?;
        self.expect(Tok::LParen, "`(`")?;
        let mut params = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.peek_tok(), Tok::RParen) {
                self.bump();
                break;
            }
            let (pname, _, _) = self.expect_ident("parameter name")?;
            self.expect(Tok::Colon, "`:`")?;
            let ty = self.parse_ty()?;
            params.push(Param { name: pname, ty });
            match self.peek_tok() {
                Tok::Comma => {
                    self.bump();
                }
                Tok::RParen => {}
                _ => return self.err("expected `,` or `)`".into()),
            }
        }
        let ret = if matches!(self.peek_tok(), Tok::Arrow) {
            self.bump();
            Some(self.parse_ty()?)
        } else {
            None
        };
        let body = self.parse_block(head.col)?;
        Ok(FnDef {
            name,
            params,
            ret,
            body,
        })
    }

    fn parse_struct(&mut self) -> Result<StructDef, ParseError> {
        let head = self.bump(); // struct
        let (name, _, _) = self.expect_ident("struct name")?;
        let mut fields = Vec::new();
        loop {
            self.skip_nl();
            match self.peek().clone() {
                SpTok {
                    tok: Tok::Ident(_),
                    line: _,
                    col,
                } if col > head.col => {
                    let (fname, _, _) = self.expect_ident("field name")?;
                    self.expect(Tok::Colon, "`:`")?;
                    let ty = self.parse_ty()?;
                    fields.push((fname, ty));
                }
                _ => break,
            }
        }
        Ok(StructDef { name, fields })
    }

    /// enum 宣言。variant は字下げレイアウトで並べる (struct と同じ流儀)。
    /// struct-variant の payload は `{ f: T, ... }` の inline 形式のみ
    /// (v0.2。複数行レイアウトは将来)。
    fn parse_enum(&mut self) -> Result<EnumDef, ParseError> {
        let head = self.bump(); // enum
        let (name, _, _) = self.expect_ident("enum name")?;
        // 型パラメータ (`enum Option[T]`)。使用側の `[]` と同じ括弧。
        let mut type_params = Vec::new();
        if matches!(self.peek_tok(), Tok::LBracket) {
            self.bump();
            loop {
                self.skip_nl();
                if matches!(self.peek_tok(), Tok::RBracket) {
                    self.bump();
                    break;
                }
                let (p, _, _) = self.expect_ident("type parameter name")?;
                if type_params.contains(&p) {
                    return self.err(format!("duplicate type parameter `{p}`"));
                }
                type_params.push(p);
                match self.peek_tok() {
                    Tok::Comma => {
                        self.bump();
                    }
                    Tok::RBracket => {}
                    _ => return self.err("expected `,` or `]`".into()),
                }
            }
        }
        let mut variants = Vec::new();
        loop {
            self.skip_nl();
            match self.peek().clone() {
                SpTok {
                    tok: Tok::Ident(_),
                    line: vline,
                    col,
                } if col > head.col => {
                    let (vname, _, _) = self.expect_ident("variant name")?;
                    if variants.iter().any(|v: &EnumVariant| v.name == vname) {
                        return self.err(format!("duplicate variant `{vname}`"));
                    }
                    let payload = if matches!(self.peek_tok(), Tok::LParen) {
                        self.bump();
                        let mut tys = Vec::new();
                        loop {
                            self.skip_nl();
                            if matches!(self.peek_tok(), Tok::RParen) {
                                self.bump();
                                break;
                            }
                            tys.push(self.parse_ty()?);
                            match self.peek_tok() {
                                Tok::Comma => {
                                    self.bump();
                                }
                                Tok::RParen => {}
                                _ => return self.err("expected `,` or `)`".into()),
                            }
                        }
                        VariantPayload::Tuple(tys)
                    } else if matches!(self.peek_tok(), Tok::LBrace)
                        && self.peek().line == vline
                    {
                        self.bump();
                        let mut fs = Vec::new();
                        loop {
                            self.skip_nl();
                            if matches!(self.peek_tok(), Tok::RBrace) {
                                self.bump();
                                break;
                            }
                            let (fname, _, _) = self.expect_ident("field name")?;
                            self.expect(Tok::Colon, "`:`")?;
                            let ty = self.parse_ty()?;
                            fs.push((fname, ty));
                            match self.peek_tok() {
                                Tok::Comma => {
                                    self.bump();
                                }
                                Tok::RBrace => {}
                                _ => return self.err("expected `,` or `}`".into()),
                            }
                        }
                        VariantPayload::Struct(fs)
                    } else {
                        VariantPayload::Unit
                    };
                    variants.push(EnumVariant {
                        name: vname,
                        payload,
                    });
                    if matches!(self.peek_tok(), Tok::Comma) {
                        self.bump();
                    }
                }
                _ => break,
            }
        }
        if variants.is_empty() {
            return self.err("enum needs at least one variant".into());
        }
        Ok(EnumDef {
            name,
            type_params,
            variants,
            line: head.line,
            col: head.col,
        })
    }

    /// ブロック。`{}` 式または字下げレイアウト。
    fn parse_block(&mut self, header_col: usize) -> Result<Block, ParseError> {
        if matches!(self.peek_tok(), Tok::LBrace) {
            self.bump();
            let mut stmts = Vec::new();
            loop {
                self.skip_nl();
                match self.peek_tok() {
                    Tok::RBrace => {
                        self.bump();
                        break;
                    }
                    Tok::Eof => return self.err("unclosed `{`".into()),
                    _ => {
                        let s = self.peek().clone();
                        stmts.push(self.parse_stmt(s.line, s.col)?);
                    }
                }
            }
            Ok(Block { stmts })
        } else {
            if !matches!(self.peek_tok(), Tok::Newline) {
                return self.err("expected newline or `{`".into());
            }
            let mut stmts = Vec::new();
            loop {
                self.skip_nl();
                match self.peek().clone() {
                    SpTok {
                        tok: Tok::Eof,
                        ..
                    }
                    | SpTok {
                        tok: Tok::RBrace,
                        ..
                    } => break,
                    s if s.col <= header_col => break,
                    s => stmts.push(self.parse_stmt(s.line, s.col)?),
                }
            }
            Ok(Block { stmts })
        }
    }

    fn parse_stmt(&mut self, line: usize, col: usize) -> Result<Sp<Stmt>, ParseError> {
        let mk = |node| Sp::new(node, line, col);
        match self.peek_tok() {
            Tok::Let => {
                self.bump();
                let mutable = if matches!(self.peek_tok(), Tok::Mut) {
                    self.bump();
                    true
                } else {
                    false
                };
                let (name, _, _) = self.expect_ident("variable name")?;
                let ty = if matches!(self.peek_tok(), Tok::Colon) {
                    self.bump();
                    Some(self.parse_ty()?)
                } else {
                    None
                };
                self.expect(Tok::Assign, "`=`")?;
                let init = self.parse_expr(0)?;
                Ok(mk(Stmt::Let {
                    mutable,
                    name,
                    ty,
                    init,
                }))
            }
            Tok::If => {
                let if_col = self.bump().col;
                let cond = self.parse_expr(0)?;
                let then = self.parse_block(if_col)?;
                self.skip_nl();
                let els = match self.peek().clone() {
                    SpTok {
                        tok: Tok::Else,
                        col: c,
                        ..
                    } if c == if_col => {
                        self.bump();
                        Some(self.parse_block(if_col)?)
                    }
                    _ => None,
                };
                Ok(mk(Stmt::If { cond, then, els }))
            }
            Tok::While => {
                let wcol = self.bump().col;
                let cond = self.parse_expr(0)?;
                let body = self.parse_block(wcol)?;
                Ok(mk(Stmt::While { cond, body }))
            }
            Tok::For => {
                let fcol = self.bump().col;
                let (var, _, _) = self.expect_ident("loop variable")?;
                self.expect(Tok::In, "`in`")?;
                let range = self.parse_expr(0)?;
                let body = self.parse_block(fcol)?;
                Ok(mk(Stmt::For { var, range, body }))
            }
            Tok::Return => {
                self.bump();
                let v = match self.peek_tok() {
                    Tok::Newline | Tok::Eof | Tok::RBrace => None,
                    _ => Some(self.parse_expr(0)?),
                };
                Ok(mk(Stmt::Return(v)))
            }
            Tok::Law => {
                self.bump();
                let e = self.parse_expr(0)?;
                Ok(mk(Stmt::Law(e)))
            }
            Tok::Unsafe => {
                self.bump();
                // `unsafe` の直後はブロック (`{}` または字下げ)。
                let b = self.parse_block(col)?;
                Ok(mk(Stmt::Unsafe(b)))
            }
            Tok::Par => {
                let (pline, pcol) = (line, col);
                self.bump();
                if matches!(self.peek_tok(), Tok::For) {
                    let f = self.peek().clone();
                    self.bump();
                    let (var, _, _) = self.expect_ident("loop variable")?;
                    self.expect(Tok::In, "`in`")?;
                    let range = self.parse_expr(0)?;
                    // `par for` が同行ならparの列、別行ならforの列を基準にする。
                    let hcol = if f.line == pline { pcol } else { f.col };
                    let body = self.parse_block(hcol)?;
                    Ok(mk(Stmt::ParFor { var, range, body }))
                } else {
                    let b = self.parse_block(col)?;
                    Ok(mk(Stmt::ParBlock(b)))
                }
            }
            Tok::LBrace => {
                let b = self.parse_block(col)?;
                Ok(mk(Stmt::Block(b)))
            }
            _ => {
                let e = self.parse_expr(0)?;
                if matches!(self.peek_tok(), Tok::Assign) {
                    self.bump();
                    let v = self.parse_expr(0)?;
                    match &e.node {
                        Expr::Ident(_) | Expr::Field { .. } | Expr::Deref(_) => {}
                        _ => return self.err("cannot assign to this expression".into()),
                    }
                    Ok(mk(Stmt::Assign { target: e, value: v }))
                } else {
                    Ok(mk(Stmt::Expr(e)))
                }
            }
        }
    }

    fn parse_ty(&mut self) -> Result<Sp<Ty>, ParseError> {
        let t = self.peek().clone();
        match &t.tok {
            Tok::Amp => {
                self.bump();
                let exclusive = if matches!(self.peek_tok(), Tok::Mut) {
                    self.bump();
                    true
                } else {
                    false
                };
                let inner = self.parse_ty()?;
                Ok(Sp::new(
                    Ty::Ref {
                        exclusive,
                        inner: Box::new(inner),
                    },
                    t.line,
                    t.col,
                ))
            }
            Tok::LParen => {
                self.bump();
                self.expect(Tok::RParen, "`)`")?;
                Ok(Sp::new(Ty::Unit, t.line, t.col))
            }
            Tok::Ident(name) if name == "ptr" => {
                self.bump();
                let inner = self.parse_ty()?;
                Ok(Sp::new(Ty::Ptr(Box::new(inner)), t.line, t.col))
            }
            Tok::Ident(name) => {
                let name = name.clone();
                self.bump();
                if matches!(self.peek_tok(), Tok::LBracket) {
                    self.bump();
                    let mut args = Vec::new();
                    loop {
                        self.skip_nl();
                        if matches!(self.peek_tok(), Tok::RBracket) {
                            self.bump();
                            break;
                        }
                        args.push(self.parse_ty()?);
                        match self.peek_tok() {
                            Tok::Comma => {
                                self.bump();
                            }
                            Tok::RBracket => {}
                            _ => return self.err("expected `,` or `]`".into()),
                        }
                    }
                    Ok(Sp::new(Ty::Generic(name, args), t.line, t.col))
                } else {
                    Ok(Sp::new(Ty::Named(name), t.line, t.col))
                }
            }
            _ => self.err("expected a type".into()),
        }
    }

    /// Pratt式。結合力: `..` < `||` < `&&` < 比較 < 加減 < 乗除。
    fn parse_expr(&mut self, min_bp: u8) -> Result<Sp<Expr>, ParseError> {
        let t = self.bump();
        let mut lhs = match &t.tok {
            Tok::IntLit(v) => Sp::new(Expr::Int(*v), t.line, t.col),
            Tok::FloatLit(v) => Sp::new(Expr::Float(*v), t.line, t.col),
            Tok::StrLit(s) => Sp::new(Expr::Str(s.clone()), t.line, t.col),
            Tok::CharLit(c) => Sp::new(Expr::Char(*c), t.line, t.col),
            Tok::Minus => {
                let e = self.parse_expr(60)?;
                Sp::new(
                    Expr::Unary {
                        op: UnOp::Neg,
                        expr: Box::new(e),
                    },
                    t.line,
                    t.col,
                )
            }
            Tok::Bang => {
                let e = self.parse_expr(60)?;
                Sp::new(
                    Expr::Unary {
                        op: UnOp::Not,
                        expr: Box::new(e),
                    },
                    t.line,
                    t.col,
                )
            }
            Tok::Amp => {
                let exclusive = if matches!(self.peek_tok(), Tok::Mut) {
                    self.bump();
                    true
                } else {
                    false
                };
                let e = self.parse_expr(60)?;
                Sp::new(
                    Expr::Borrow {
                        exclusive,
                        expr: Box::new(e),
                    },
                    t.line,
                    t.col,
                )
            }
            Tok::LParen => {
                let e = self.parse_expr(0)?;
                self.expect(Tok::RParen, "`)`")?;
                e
            }
            Tok::Ident(name) => {
                if name == "true" || name == "false" {
                    Sp::new(Expr::Bool(name == "true"), t.line, t.col)
                } else if matches!(self.peek_tok(), Tok::LBrace)
                    && self.peek().line == t.line
                    && self.brace_opens_struct_fields()
                {
                    self.parse_struct_lit(name.clone(), t.line, t.col)?
                } else {
                    Sp::new(Expr::Ident(name.clone()), t.line, t.col)
                }
            }
            Tok::Match => self.parse_match(t.line, t.col)?,
            _ => {
                return Err(ParseError {
                    line: t.line,
                    col: t.col,
                    msg: format!("unexpected {:?}", t.tok),
                });
            }
        };
        loop {
            let op = self.peek().clone();
            // 後置。
            match &op.tok {
                Tok::Caret => {
                    self.bump();
                    lhs = Sp::new(Expr::Deref(Box::new(lhs)), op.line, op.col);
                    continue;
                }
                Tok::Question => {
                    self.bump();
                    lhs = Sp::new(Expr::Propagate(Box::new(lhs)), op.line, op.col);
                    continue;
                }
                Tok::LParen => {
                    self.bump();
                    let mut args = Vec::new();
                    loop {
                        self.skip_nl();
                        if matches!(self.peek_tok(), Tok::RParen) {
                            self.bump();
                            break;
                        }
                        args.push(self.parse_expr(0)?);
                        match self.peek_tok() {
                            Tok::Comma => {
                                self.bump();
                            }
                            Tok::RParen => {}
                            _ => return self.err("expected `,` or `)`".into()),
                        }
                    }
                    lhs = Sp::new(
                        Expr::Call {
                            func: Box::new(lhs),
                            args,
                        },
                        op.line,
                        op.col,
                    );
                    continue;
                }
                Tok::Dot => {
                    self.bump();
                    let (field, fl, fc) = self.expect_ident("field name")?;
                    lhs = Sp::new(
                        Expr::Field {
                            base: Box::new(lhs),
                            field,
                        },
                        fl,
                        fc,
                    );
                    // `Shape.Rect { w: .., h: .. }` は enum struct-variant の構築。
                    // 素の field access (`p.x {`) との衝突を避けるため、
                    // 根が大文字始まりの Ident の単段 `E.V` に限定する
                    // (Lang の型名は大文字始まりの約束)。
                    if matches!(self.peek_tok(), Tok::LBrace) && self.peek().line == fl {
                        if let Expr::Field { base, field: vname } = &lhs.node {
                            if let Expr::Ident(ename) = &base.node {
                                if ename.starts_with(|c: char| c.is_ascii_uppercase()) {
                                    let es = self.parse_enum_struct_lit(
                                        ename.clone(),
                                        vname.clone(),
                                        lhs.line,
                                        lhs.col,
                                    )?;
                                    lhs = es;
                                    continue;
                                }
                            }
                        }
                    }
                    continue;
                }
                _ => {}
            }
            // 中置。
            let (bp, binop) = match &op.tok {
                Tok::DotDot => (5, None),
                Tok::OrOr => (10, Some(BinOp::Or)),
                Tok::AndAnd => (20, Some(BinOp::And)),
                Tok::Eq => (30, Some(BinOp::Eq)),
                Tok::BangEq => (30, Some(BinOp::Ne)),
                Tok::Lt => (30, Some(BinOp::Lt)),
                Tok::Gt => (30, Some(BinOp::Gt)),
                Tok::LtEq => (30, Some(BinOp::Le)),
                Tok::GtEq => (30, Some(BinOp::Ge)),
                Tok::Plus => (40, Some(BinOp::Add)),
                Tok::Minus => (40, Some(BinOp::Sub)),
                Tok::Star => (50, Some(BinOp::Mul)),
                Tok::Slash => (50, Some(BinOp::Div)),
                Tok::Percent => (50, Some(BinOp::Mod)),
                _ => break,
            };
            if bp < min_bp {
                break;
            }
            let opline = op.line;
            let opcol = op.col;
            self.bump();
            let rhs = self.parse_expr(bp + 1)?;
            lhs = match binop {
                Some(op) => Sp::new(
                    Expr::Binary {
                        op,
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    },
                    opline,
                    opcol,
                ),
                None => Sp::new(
                    Expr::Range {
                        lo: Box::new(lhs),
                        hi: Box::new(rhs),
                    },
                    opline,
                    opcol,
                ),
            };
        }
        Ok(lhs)
    }

    /// `E.V { f: v, ... }` (同行 `{}`)。呼び出し側で条件を確認済み。
    fn parse_enum_struct_lit(
        &mut self,
        enum_name: String,
        variant: String,
        line: usize,
        col: usize,
    ) -> Result<Sp<Expr>, ParseError> {
        self.bump(); // {
        let mut fields = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.peek_tok(), Tok::RBrace) {
                self.bump();
                break;
            }
            let (fname, _, _) = self.expect_ident("field name")?;
            self.expect(Tok::Colon, "`:`")?;
            let v = self.parse_expr(0)?;
            fields.push((fname, v));
            match self.peek_tok() {
                Tok::Comma => {
                    self.bump();
                }
                Tok::RBrace => {}
                _ => return self.err("expected `,` or `}`".into()),
            }
        }
        Ok(Sp::new(
            Expr::EnumStruct {
                enum_name,
                variant,
                fields,
            },
            line,
            col,
        ))
    }

    /// `match` 式。arm 本体は `{}` ブロックか単一式 (後者は1文ブロックに包む)。
    /// arm は改行区切り。カンマ区切りは拒否する (SPEC §6.1)。
    fn parse_match(&mut self, line: usize, col: usize) -> Result<Sp<Expr>, ParseError> {
        let scrutinee = self.parse_expr(0)?;
        self.skip_nl();
        self.expect(Tok::LBrace, "`{`")?;
        let mut arms = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.peek_tok(), Tok::RBrace) {
                self.bump();
                break;
            }
            if matches!(self.peek_tok(), Tok::Eof) {
                return self.err("unclosed `match`".into());
            }
            let p = self.peek().clone();
            let pat = self.parse_pattern()?;
            self.skip_nl();
            self.expect(Tok::FatArrow, "`=>`")?;
            self.skip_nl();
            let body = if matches!(self.peek_tok(), Tok::LBrace) {
                self.parse_block(p.col)?
            } else {
                let e = self.parse_expr(0)?;
                let (node, el, ec) = (e.node, e.line, e.col);
                Block {
                    stmts: vec![Sp::new(Stmt::Expr(Sp::new(node, el, ec)), el, ec)],
                }
            };
            arms.push(MatchArm { pat, body });
            if matches!(self.peek_tok(), Tok::Comma) {
                return self.err("match arms are newline-separated, not comma-separated".into());
            }
        }
        if arms.is_empty() {
            return self.err("match needs at least one arm".into());
        }
        Ok(Sp::new(
            Expr::Match {
                scrutinee: Box::new(scrutinee),
                arms,
            },
            line,
            col,
        ))
    }

    /// pattern。素の Ident は未解決名 (`Name`) として残し、
    /// unit variant か束縛かは checker が期待型から解決する (Phase A-2)。
    fn parse_pattern(&mut self) -> Result<Sp<Pattern>, ParseError> {
        let t = self.peek().clone();
        match &t.tok {
            Tok::Ident(name) if name == "_" => {
                self.bump();
                Ok(Sp::new(Pattern::Wild, t.line, t.col))
            }
            Tok::Ident(name) if name == "true" || name == "false" => {
                let b = name == "true";
                self.bump();
                Ok(Sp::new(Pattern::Bool(b), t.line, t.col))
            }
            Tok::Ident(name) => {
                let name = name.clone();
                self.bump();
                if matches!(self.peek_tok(), Tok::LParen) {
                    self.bump();
                    let mut sub = Vec::new();
                    loop {
                        self.skip_nl();
                        if matches!(self.peek_tok(), Tok::RParen) {
                            self.bump();
                            break;
                        }
                        sub.push(self.parse_pattern()?);
                        match self.peek_tok() {
                            Tok::Comma => {
                                self.bump();
                            }
                            Tok::RParen => {}
                            _ => return self.err("expected `,` or `)`".into()),
                        }
                    }
                    Ok(Sp::new(Pattern::Variant { name, sub }, t.line, t.col))
                } else if matches!(self.peek_tok(), Tok::LBrace) && self.peek().line == t.line {
                    self.bump();
                    let mut fields = Vec::new();
                    loop {
                        self.skip_nl();
                        if matches!(self.peek_tok(), Tok::RBrace) {
                            self.bump();
                            break;
                        }
                        let (fname, fl, fc) = self.expect_ident("field pattern")?;
                        if fname == "_" || fname == "true" || fname == "false" {
                            return self.err(
                                "struct pattern field needs a name (`f` or `f: pat`)".into(),
                            );
                        }
                        let pat = if matches!(self.peek_tok(), Tok::Colon) {
                            self.bump();
                            self.parse_pattern()?
                        } else {
                            Sp::new(Pattern::Name(fname.clone()), fl, fc)
                        };
                        fields.push((fname, pat));
                        match self.peek_tok() {
                            Tok::Comma => {
                                self.bump();
                            }
                            Tok::RBrace => {}
                            _ => return self.err("expected `,` or `}`".into()),
                        }
                    }
                    Ok(Sp::new(
                        Pattern::StructVariant { name, fields },
                        t.line,
                        t.col,
                    ))
                } else {
                    Ok(Sp::new(Pattern::Name(name), t.line, t.col))
                }
            }
            Tok::IntLit(v) => {
                let v = *v;
                self.bump();
                Ok(Sp::new(Pattern::Int(v), t.line, t.col))
            }
            Tok::Minus => {
                self.bump();
                match self.peek().clone() {
                    SpTok {
                        tok: Tok::IntLit(v),
                        ..
                    } => {
                        self.bump();
                        Ok(Sp::new(Pattern::Int(-v), t.line, t.col))
                    }
                    _ => self.err("expected integer after `-` in pattern".into()),
                }
            }
            _ => self.err("expected a pattern".into()),
        }
    }

    /// `{` の後が `}` または `name:` なら構造体フィールドとみなす。
    /// (`match x {` の `{` を構造体リテラルと誤認しないための先読み)
    fn brace_opens_struct_fields(&self) -> bool {
        let mut i = self.pos + 1;
        while i < self.toks.len() {
            match &self.toks[i].tok {
                Tok::Newline => i += 1,
                Tok::RBrace => return true,
                Tok::Ident(_) => {
                    let mut j = i + 1;
                    while j < self.toks.len() && matches!(self.toks[j].tok, Tok::Newline) {
                        j += 1;
                    }
                    return j < self.toks.len() && matches!(self.toks[j].tok, Tok::Colon);
                }
                _ => return false,
            }
        }
        false
    }

    fn parse_struct_lit(
        &mut self,
        name: String,
        line: usize,
        col: usize,
    ) -> Result<Sp<Expr>, ParseError> {
        self.bump(); // {
        let mut fields = Vec::new();
        loop {
            self.skip_nl();
            if matches!(self.peek_tok(), Tok::RBrace) {
                self.bump();
                break;
            }
            let (fname, _, _) = self.expect_ident("field name")?;
            self.expect(Tok::Colon, "`:`")?;
            let v = self.parse_expr(0)?;
            fields.push((fname, v));
            match self.peek_tok() {
                Tok::Comma => {
                    self.bump();
                }
                Tok::RBrace => {}
                _ => return self.err("expected `,` or `}`".into()),
            }
        }
        Ok(Sp::new(Expr::StructLit { name, fields }, line, col))
    }
}

/// 字句列を構文解析する。
pub fn parse(toks: Vec<SpTok>) -> Result<Vec<Item>, ParseError> {
    Parser::new(toks).parse_program()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    fn items(src: &str) -> Vec<Item> {
        parse(lex(src).unwrap()).unwrap()
    }

    #[test]
    fn hello() {
        let v = items("fn main()\n    print(\"hi\")\n");
        assert_eq!(v.len(), 1);
        match &v[0] {
            Item::Fn(f) => {
                assert_eq!(f.name, "main");
                assert_eq!(f.body.stmts.len(), 1);
            }
            _ => panic!("expected fn"),
        }
    }

    #[test]
    fn ownership_example() {
        let src = "struct Point\n    x: i32\n    y: i32\n\nfn move_x(p: &mut Point, dx: i32)\n    p.x = p.x + dx\n\nfn main()\n    let mut pt = Point { x: 1, y: 2 }\n    move_x(&mut pt, 5)\n    print(pt.x)\n";
        let v = items(src);
        assert_eq!(v.len(), 3);
        match &v[1] {
            Item::Fn(f) => {
                assert_eq!(f.params.len(), 2);
                match &f.params[0].ty.node {
                    Ty::Ref { exclusive: true, .. } => {}
                    t => panic!("expected &mut, got {t:?}"),
                }
            }
            _ => panic!("expected fn"),
        }
    }

    #[test]
    fn unsafe_deref_assign() {
        let v = items("fn poke(p: ptr i32, v: i32)\n    unsafe\n        p^ = v\n");
        match &v[0] {
            Item::Fn(f) => match &f.body.stmts[0].node {
                Stmt::Unsafe(b) => match &b.stmts[0].node {
                    Stmt::Assign { target, .. } => {
                        assert!(matches!(target.node, Expr::Deref(_)));
                    }
                    s => panic!("expected assign, got {s:?}"),
                },
                s => panic!("expected unsafe, got {s:?}"),
            },
            _ => panic!("expected fn"),
        }
    }

    #[test]
    fn precedence() {
        // 1 + 2 * 3 → Add(1, Mul(2,3))
        let v = items("fn f() -> i32\n    1 + 2 * 3\n");
        match &v[0] {
            Item::Fn(f) => match &f.body.stmts[0].node {
                Stmt::Expr(e) => match &e.node {
                    Expr::Binary { op: BinOp::Add, rhs, .. } => {
                        assert!(matches!(rhs.node, Expr::Binary { .. }));
                    }
                    e => panic!("expected add, got {e:?}"),
                },
                s => panic!("expected expr, got {s:?}"),
            },
            _ => panic!("expected fn"),
        }
    }

    #[test]
    fn enum_decl_shapes() {
        let src = "enum Shape\n    Point\n    Circle(f64)\n    Rect { w: f64, h: f64 }\n";
        let v = items(src);
        assert_eq!(v.len(), 1);
        match &v[0] {
            Item::Enum(e) => {
                assert_eq!(e.name, "Shape");
                assert_eq!(e.variants.len(), 3);
                assert!(matches!(&e.variants[0].payload, VariantPayload::Unit));
                match &e.variants[1].payload {
                    VariantPayload::Tuple(tys) => assert_eq!(tys.len(), 1),
                    p => panic!("expected tuple payload, got {p:?}"),
                }
                match &e.variants[2].payload {
                    VariantPayload::Struct(fs) => assert_eq!(fs.len(), 2),
                    p => panic!("expected struct payload, got {p:?}"),
                }
            }
            _ => panic!("expected enum"),
        }
    }

    #[test]
    fn generic_enum_decl() {
        let v = items("enum Option[T]\n    Some(T)\n    None\n");
        match &v[0] {
            Item::Enum(e) => {
                assert_eq!(e.name, "Option");
                assert_eq!(e.type_params, vec!["T".to_string()]);
                assert_eq!(e.variants.len(), 2);
            }
            _ => panic!("expected enum"),
        }
    }

    #[test]
    fn enum_rejects_empty_and_duplicates() {
        assert!(parse(lex("enum E\n").unwrap()).is_err());
        assert!(parse(lex("enum E\n    A\n    A\n").unwrap()).is_err());
    }

    #[test]
    fn match_expr_shapes() {
        let src = "fn f(x: i32) -> i32\n    match x {\n        0 => 10\n        1 => 20\n        _ => 30\n    }\n";
        let v = items(src);
        match &v[0] {
            Item::Fn(f) => match &f.body.stmts[0].node {
                Stmt::Expr(e) => match &e.node {
                    Expr::Match { arms, .. } => {
                        assert_eq!(arms.len(), 3);
                        assert!(matches!(&arms[0].pat.node, Pattern::Int(0)));
                        assert!(matches!(&arms[2].pat.node, Pattern::Wild));
                    }
                    e => panic!("expected match, got {e:?}"),
                },
                s => panic!("expected expr, got {s:?}"),
            },
            _ => panic!("expected fn"),
        }
    }

    #[test]
    fn match_variant_and_struct_patterns() {
        let src = "fn f(s: Shape) -> f64\n    match s {\n        Point => 0\n        Circle(r) => r\n        Rect { w, h } => w\n    }\n";
        let v = items(src);
        match &v[0] {
            Item::Fn(f) => match &f.body.stmts[0].node {
                Stmt::Expr(e) => match &e.node {
                    Expr::Match { arms, .. } => {
                        assert_eq!(arms.len(), 3);
                        // 素の `Point` は未解決名 (checker が unit variant と解決する)。
                        assert!(matches!(&arms[0].pat.node, Pattern::Name(n) if n == "Point"));
                        match &arms[1].pat.node {
                            Pattern::Variant { name, sub } => {
                                assert_eq!(name, "Circle");
                                assert_eq!(sub.len(), 1);
                                assert!(matches!(&sub[0].node, Pattern::Name(n) if n == "r"));
                            }
                            p => panic!("expected variant pattern, got {p:?}"),
                        }
                        match &arms[2].pat.node {
                            Pattern::StructVariant { name, fields } => {
                                assert_eq!(name, "Rect");
                                assert_eq!(fields.len(), 2);
                            }
                            p => panic!("expected struct pattern, got {p:?}"),
                        }
                    }
                    e => panic!("expected match, got {e:?}"),
                },
                s => panic!("expected expr, got {s:?}"),
            },
            _ => panic!("expected fn"),
        }
    }

    #[test]
    fn match_rejects_comma_separated_arms() {
        let src = "fn f(x: i32) -> i32\n    match x {\n        0 => 1,\n        _ => 2\n    }\n";
        assert!(parse(lex(src).unwrap()).is_err());
    }

    #[test]
    fn enum_struct_construction() {
        let src = "fn f()\n    Shape.Rect { w: 1.0, h: 2.0 }\n";
        let v = items(src);
        match &v[0] {
            Item::Fn(f) => match &f.body.stmts[0].node {
                Stmt::Expr(e) => match &e.node {
                    Expr::EnumStruct {
                        enum_name,
                        variant,
                        fields,
                    } => {
                        assert_eq!(enum_name, "Shape");
                        assert_eq!(variant, "Rect");
                        assert_eq!(fields.len(), 2);
                    }
                    e => panic!("expected enum struct lit, got {e:?}"),
                },
                s => panic!("expected expr, got {s:?}"),
            },
            _ => panic!("expected fn"),
        }
    }

    #[test]
    fn result_propagate_and_law_par() {
        let src = "fn div(a: i32, b: i32) -> Result[i32, DivErr]\n    if b == 0\n        return Err(DivZero)\n    Ok(a / b)\n\nfn calc(a: i32, b: i32) -> Result[i32, DivErr]\n    let q = div(a, b)?\n    q * 2\n\nfn g(n: i32)\n    law n != 0\n    par for i in 0..n\n        print(i)\n";
        let v = items(src);
        assert_eq!(v.len(), 3);
    }

    #[test]
    fn nested_if_else_layout() {
        // elseは列が一致するifに付く。
        let src = "fn f(a: i32) -> i32\n    if a > 0\n        if a > 10\n            1\n    else\n        2\n";
        let v = items(src);
        match &v[0] {
            Item::Fn(f) => match &f.body.stmts[0].node {
                Stmt::If { then, els, .. } => {
                    assert!(matches!(&then.stmts[0].node, Stmt::If { els: None, .. }));
                    assert!(els.is_some());
                }
                s => panic!("expected if, got {s:?}"),
            },
            _ => panic!("expected fn"),
        }
    }

    #[test]
    fn errors() {
        assert!(parse(lex("fn \n").unwrap()).is_err()); // 名前なし
        assert!(parse(lex("fn f()\n    1 = 2\n").unwrap()).is_err()); // 代入不可
        assert!(parse(lex("fn f()\n    *p\n").unwrap()).is_err()); // * の単項なし
        assert!(parse(lex("fn f() { print(1)\n").unwrap()).is_err()); // 閉じなし
        assert!(parse(lex("struct S\n    x: i32\n    y:\n").unwrap()).is_err());
    }
}
