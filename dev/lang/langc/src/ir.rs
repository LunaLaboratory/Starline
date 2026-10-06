//! Lang IR: 型検査済みASTを基にした構造化中間表現。
//!
//! 方針: checkerが保証済みの前提で、型を確定させる (推論残はi32/Unit既定)。
//! v0.1の実行器 (interp) と将来のLLVM backendがこのIRを消費する。
//! `par` はv0.1では順次実行として下ろす。`law` は実行時検査として残す。

use crate::ast::*;
use crate::checker::SemTy;
use crate::effect::Effect;
use std::collections::HashMap;
use std::fmt;

/// IR構築エラー (checker通過後なので基本的に起きない)。
#[derive(Debug, Clone, PartialEq)]
pub struct IrError {
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl fmt::Display for IrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ir error at {}:{}: {}", self.line, self.col, self.msg)
    }
}

impl std::error::Error for IrError {}

#[derive(Debug, Clone, PartialEq)]
pub struct IrE {
    pub node: IrENode,
    pub ty: SemTy,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrS {
    pub node: IrSNode,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrBlock {
    pub stmts: Vec<IrS>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrFn {
    pub name: String,
    pub params: Vec<(String, SemTy)>,
    /// 戻り値型 (実行器は使用しない。LLVM backend用に保持)。
    #[allow(dead_code)]
    pub ret: SemTy,
    pub body: IrBlock,
    /// 副作用分類 (Phase 3)。par の並列安全性判定に使う。
    pub effect: Effect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrProgram {
    pub structs: HashMap<String, Vec<(String, SemTy)>>,
    pub fns: Vec<IrFn>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IrSNode {
    Let {
        mutable: bool,
        name: String,
        ty: SemTy,
        init: IrE,
    },
    Assign {
        target: IrE,
        value: IrE,
    },
    Law {
        cond: IrE,
        /// 条件式の正規形 (違反メッセージ用)。
        src: String,
    },
    Unsafe(IrBlock),
    ParBlock(IrBlock),
    ParFor {
        var: String,
        range: IrE,
        body: IrBlock,
    },
    If {
        cond: IrE,
        then: IrBlock,
        els: Option<IrBlock>,
    },
    While {
        cond: IrE,
        body: IrBlock,
    },
    For {
        var: String,
        range: IrE,
        body: IrBlock,
    },
    Return(Option<IrE>),
    Block(IrBlock),
    Expr(IrE),
}

#[derive(Debug, Clone, PartialEq)]
pub enum IrENode {
    Int(i64),
    Float(f64),
    Str(String),
    Char(char),
    Bool(bool),
    Var(String),
    Call {
        func: String,
        args: Vec<IrE>,
    },
    /// 組込み `print`。任意引数。
    Print(Vec<IrE>),
    /// 組込み `Ok`/`Err`。
    Ok(Box<IrE>),
    Err(Box<IrE>),
    Field {
        base: Box<IrE>,
        field: String,
    },
    Deref(Box<IrE>),
    Propagate(Box<IrE>),
    Unary {
        op: UnOp,
        expr: Box<IrE>,
    },
    Binary {
        op: BinOp,
        lhs: Box<IrE>,
        rhs: Box<IrE>,
    },
    StructLit {
        name: String,
        fields: Vec<(String, IrE)>,
    },
    Range {
        lo: Box<IrE>,
        hi: Box<IrE>,
    },
    Borrow {
        exclusive: bool,
        expr: Box<IrE>,
    },
}

struct Lower {
    structs: HashMap<String, Vec<(String, SemTy)>>,
    /// enum 名の集合 (Phase A-2b で variant 表へ拡張する)。
    enum_names: Vec<String>,
    sigs: HashMap<String, (Vec<SemTy>, SemTy)>,
    scopes: Vec<HashMap<String, SemTy>>,
    ret: SemTy,
}

impl Lower {
    fn new() -> Self {
        Self {
            structs: HashMap::new(),
            enum_names: Vec::new(),
            sigs: HashMap::new(),
            scopes: vec![HashMap::new()],
            ret: SemTy::Unit,
        }
    }

    fn err<T>(&self, line: usize, col: usize, msg: String) -> Result<T, IrError> {
        Err(IrError { line, col, msg })
    }

    fn lookup(&self, name: &str) -> Option<SemTy> {
        for s in self.scopes.iter().rev() {
            if let Some(t) = s.get(name) {
                return Some(t.clone());
            }
        }
        None
    }

    fn bind(&mut self, name: String, ty: SemTy) {
        self.scopes.last_mut().unwrap().insert(name, ty);
    }

    fn resolve_ty(&self, t: &Sp<Ty>) -> Result<SemTy, IrError> {
        match &t.node {
            Ty::Unit => Ok(SemTy::Unit),
            Ty::Named(n) => match n.as_str() {
                "i32" => Ok(SemTy::I32),
                "u32" => Ok(SemTy::U32),
                "i64" => Ok(SemTy::I64),
                "u64" => Ok(SemTy::U64),
                "f32" => Ok(SemTy::F32),
                "f64" => Ok(SemTy::F64),
                "bool" => Ok(SemTy::Bool),
                "char" => Ok(SemTy::Char),
                "str" => Ok(SemTy::Str),
                _ => {
                    if self.structs.contains_key(n) {
                        Ok(SemTy::Struct(n.clone()))
                    } else if self.enum_names.contains(n) {
                        Ok(SemTy::Enum(n.clone()))
                    } else {
                        self.err(t.line, t.col, format!("unknown type `{n}`"))
                    }
                }
            },
            Ty::Ref { exclusive, inner } => Ok(SemTy::Ref {
                exclusive: *exclusive,
                inner: Box::new(self.resolve_ty(inner)?),
            }),
            Ty::Ptr(inner) => Ok(SemTy::Ptr(Box::new(self.resolve_ty(inner)?))),
            Ty::Generic(n, args) => {
                let mut r = Vec::new();
                for a in args {
                    r.push(self.resolve_ty(a)?);
                }
                Ok(SemTy::Generic(n.clone(), r))
            }
        }
    }

    /// 式の下ろし。expectedは `Ok`/`Err`・return位置の推論用。
    fn lower_expr(&mut self, e: &Sp<Expr>, expected: Option<&SemTy>) -> Result<(IrE, SemTy), IrError> {
        let line = e.line;
        let col = e.col;
        let mk = |node: IrENode, ty: SemTy| {
            (
                IrE {
                    node,
                    ty: ty.clone(),
                    line,
                    col,
                },
                ty,
            )
        };
        match &e.node {
            Expr::Int(v) => {
                let t = match expected {
                    Some(SemTy::I32) => SemTy::I32,
                    Some(SemTy::U32) => SemTy::U32,
                    Some(SemTy::I64) => SemTy::I64,
                    Some(SemTy::U64) => SemTy::U64,
                    Some(SemTy::F32) => SemTy::F32,
                    Some(SemTy::F64) => SemTy::F64,
                    _ => SemTy::I32,
                };
                Ok(mk(IrENode::Int(*v), t))
            }
            Expr::Float(v) => Ok(mk(IrENode::Float(*v), SemTy::F64)),
            Expr::Str(s) => Ok(mk(IrENode::Str(s.clone()), SemTy::Str)),
            Expr::Char(c) => Ok(mk(IrENode::Char(*c), SemTy::Char)),
            Expr::Bool(b) => Ok(mk(IrENode::Bool(*b), SemTy::Bool)),
            Expr::Ident(n) => match self.lookup(n) {
                Some(t) => Ok(mk(IrENode::Var(n.clone()), t)),
                None => self.err(line, col, format!("unknown variable `{n}`")),
            },
            Expr::Unary { op, expr } => {
                let (ie, it) = self.lower_expr(expr, None)?;
                Ok(mk(
                    IrENode::Unary {
                        op: op.clone(),
                        expr: Box::new(ie),
                    },
                    it,
                ))
            }
            Expr::Binary { op, lhs, rhs } => {
                let is_cmp = matches!(
                    op,
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge
                );
                let is_logic = matches!(op, BinOp::Or | BinOp::And);
                let (il, lt) = self.lower_expr(lhs, None)?;
                let (ir, _) = self.lower_expr(rhs, Some(&lt))?;
                let t = if is_cmp || is_logic { SemTy::Bool } else { lt };
                Ok(mk(
                    IrENode::Binary {
                        op: op.clone(),
                        lhs: Box::new(il),
                        rhs: Box::new(ir),
                    },
                    t,
                ))
            }
            Expr::Range { lo, hi } => {
                let (il, lt) = self.lower_expr(lo, Some(&SemTy::I32))?;
                let (ir, rt) = self.lower_expr(hi, Some(&lt))?;
                Ok(mk(
                    IrENode::Range {
                        lo: Box::new(il),
                        hi: Box::new(ir),
                    },
                    SemTy::Range(Box::new(lt), Box::new(rt)),
                ))
            }
            Expr::Field { base, field } => {
                let (ib, bt) = self.lower_expr(base, None)?;
                let st = match bt {
                    SemTy::Ref { inner, .. } => (*inner).clone(),
                    other => other,
                };
                match st {
                    SemTy::Struct(name) => {
                        let ft = self
                            .structs
                            .get(&name)
                            .and_then(|fs| fs.iter().find(|(f, _)| f == field))
                            .map(|(_, t)| t.clone());
                        match ft {
                            Some(t) => Ok(mk(
                                IrENode::Field {
                                    base: Box::new(ib),
                                    field: field.clone(),
                                },
                                t,
                            )),
                            None => self.err(line, col, format!("unknown field `{field}`")),
                        }
                    }
                    _ => self.err(line, col, "field access on non-struct".into()),
                }
            }
            Expr::Deref(inner) => {
                let (ii, it) = self.lower_expr(inner, None)?;
                match it {
                    SemTy::Ptr(t) => {
                        let t = (*t).clone();
                        Ok(mk(IrENode::Deref(Box::new(ii)), t))
                    }
                    _ => self.err(line, col, "can only deref `ptr T`".into()),
                }
            }
            Expr::Borrow { exclusive, expr } => {
                let (ie, it) = self.lower_expr(expr, None)?;
                Ok(mk(
                    IrENode::Borrow {
                        exclusive: *exclusive,
                        expr: Box::new(ie),
                    },
                    SemTy::Ref {
                        exclusive: *exclusive,
                        inner: Box::new(it),
                    },
                ))
            }
            Expr::Propagate(inner) => {
                let (ii, it) = self.lower_expr(inner, None)?;
                match it {
                    SemTy::Generic(n, args) if n == "Result" && args.len() == 2 => {
                        let t = args[0].clone();
                        Ok(mk(IrENode::Propagate(Box::new(ii)), t))
                    }
                    _ => self.err(line, col, "`?` needs `Result[T, E]`".into()),
                }
            }
            Expr::Call { func, args } => {
                if let Expr::Ident(n) = &func.node {
                    if n == "print" {
                        let mut ia = Vec::new();
                        for a in args {
                            ia.push(self.lower_expr(a, None)?.0);
                        }
                        return Ok(mk(IrENode::Print(ia), SemTy::Unit));
                    }
                    if n == "Ok" || n == "Err" {
                        if args.len() != 1 {
                            return self.err(line, col, format!("`{n}` takes 1 argument"));
                        }
                        // expectedから型を拾う (なければ内側優先・他方はUnit既定)。
                        let (inner_t, other) = match expected {
                            Some(SemTy::Generic(g, gs)) if g == "Result" && gs.len() == 2 => {
                                if n == "Ok" {
                                    (gs[0].clone(), gs[1].clone())
                                } else {
                                    (gs[1].clone(), gs[0].clone())
                                }
                            }
                            _ => (self.lower_expr(&args[0], None)?.1, SemTy::Unit),
                        };
                        let (ie, _) = self.lower_expr(&args[0], Some(&inner_t))?;
                        let node = if n == "Ok" {
                            IrENode::Ok(Box::new(ie))
                        } else {
                            IrENode::Err(Box::new(ie))
                        };
                        let t = if n == "Ok" {
                            SemTy::Generic("Result".into(), vec![inner_t, other])
                        } else {
                            SemTy::Generic("Result".into(), vec![other, inner_t])
                        };
                        return Ok(mk(node, t));
                    }
                    match self.sigs.get(n).cloned() {
                        Some((ps, ret)) => {
                            let mut ia = Vec::new();
                            for (a, p) in args.iter().zip(ps.iter()) {
                                ia.push(self.lower_expr(a, Some(p))?.0);
                            }
                            Ok(mk(
                                IrENode::Call {
                                    func: n.clone(),
                                    args: ia,
                                },
                                ret,
                            ))
                        }
                        None => self.err(line, col, format!("unknown function `{n}`")),
                    }
                } else {
                    self.err(line, col, "cannot call this expression".into())
                }
            }
            Expr::Match { .. } | Expr::EnumStruct { .. } => {
                self.err(line, col, "enum/match: parsed; IR lowering lands in Phase A-2".into())
            }
            Expr::StructLit { name, fields } => {
                let mut ifs = Vec::new();
                for (fname, fexpr) in fields {
                    let ft = self
                        .structs
                        .get(name)
                        .and_then(|fs| fs.iter().find(|(f, _)| f == fname))
                        .map(|(_, t)| t.clone());
                    match ft {
                        Some(t) => {
                            ifs.push((fname.clone(), self.lower_expr(fexpr, Some(&t))?.0));
                        }
                        None => {
                            return self.err(line, col, format!("unknown field `{fname}`"));
                        }
                    }
                }
                Ok(mk(
                    IrENode::StructLit {
                        name: name.clone(),
                        fields: ifs,
                    },
                    SemTy::Struct(name.clone()),
                ))
            }
        }
    }

    fn lower_block(&mut self, b: &Block, expected: Option<&SemTy>) -> Result<IrBlock, IrError> {
        self.scopes.push(HashMap::new());
        let mut stmts = Vec::new();
        let n = b.stmts.len();
        for (i, s) in b.stmts.iter().enumerate() {
            let exp = if i + 1 == n { expected } else { None };
            if let Some(ls) = self.lower_stmt(s, exp)? {
                stmts.push(ls);
            }
        }
        self.scopes.pop();
        Ok(IrBlock { stmts })
    }

    fn lower_stmt(&mut self, s: &Sp<Stmt>, expected: Option<&SemTy>) -> Result<Option<IrS>, IrError> {
        let line = s.line;
        let col = s.col;
        let mk = |node: IrSNode| Some(IrS { node, line, col });
        match &s.node {
            Stmt::Let {
                mutable,
                name,
                ty,
                init,
            } => {
                let at = match ty {
                    Some(t) => Some(self.resolve_ty(t)?),
                    None => None,
                };
                let (ie, mut it) = self.lower_expr(init, at.as_ref())?;
                if let Some(a) = at {
                    it = a;
                }
                self.bind(name.clone(), it.clone());
                Ok(mk(IrSNode::Let {
                    mutable: *mutable,
                    name: name.clone(),
                    ty: it,
                    init: ie,
                }))
            }
            Stmt::Assign { target, value } => {
                let (iv, _) = self.lower_expr(value, None)?;
                let (it, _) = self.lower_expr_place(target)?;
                Ok(mk(IrSNode::Assign { target: it, value: iv }))
            }
            Stmt::Law(e) => {
                let (ie, _) = self.lower_expr(e, Some(&SemTy::Bool))?;
                // v0.1静的検査: 定数式は畳み込む。真なら消去、偽ならコンパイルエラー。
                match const_eval(&ie) {
                    Some(Const::Bool(true)) => return Ok(None),
                    Some(Const::Bool(false)) => {
                        return self.err(
                            e.line,
                            e.col,
                            format!("law never holds: {}", crate::fmt::format_expr(e)),
                        );
                    }
                    _ => {}
                }
                Ok(mk(IrSNode::Law {
                    cond: ie,
                    src: crate::fmt::format_expr(e),
                }))
            }
            Stmt::Unsafe(b) => Ok(mk(IrSNode::Unsafe(self.lower_block(b, expected)?))),
            Stmt::ParBlock(b) => Ok(mk(IrSNode::ParBlock(self.lower_block(b, expected)?))),
            Stmt::ParFor { var, range, body } => {
                let (ir, _) = self.lower_expr(range, None)?;
                self.scopes.push(HashMap::new());
                self.bind(var.clone(), SemTy::I32);
                let ib = self.lower_block(body, None)?;
                self.scopes.pop();
                Ok(mk(IrSNode::ParFor {
                    var: var.clone(),
                    range: ir,
                    body: ib,
                }))
            }
            Stmt::If { cond, then, els } => {
                let (ic, _) = self.lower_expr(cond, Some(&SemTy::Bool))?;
                let it = self.lower_block(then, expected)?;
                let ie = match els {
                    Some(b) => Some(self.lower_block(b, expected)?),
                    None => None,
                };
                Ok(mk(IrSNode::If {
                    cond: ic,
                    then: it,
                    els: ie,
                }))
            }
            Stmt::While { cond, body } => {
                let (ic, _) = self.lower_expr(cond, Some(&SemTy::Bool))?;
                let ib = self.lower_block(body, None)?;
                Ok(mk(IrSNode::While { cond: ic, body: ib }))
            }
            Stmt::For { var, range, body } => {
                let (ir, _) = self.lower_expr(range, None)?;
                self.scopes.push(HashMap::new());
                self.bind(var.clone(), SemTy::I32);
                let ib = self.lower_block(body, None)?;
                self.scopes.pop();
                Ok(mk(IrSNode::For {
                    var: var.clone(),
                    range: ir,
                    body: ib,
                }))
            }
            Stmt::Return(v) => {
                let iv = match v {
                    Some(e) => Some(self.lower_expr(e, Some(&self.ret.clone()))?.0),
                    None => None,
                };
                Ok(mk(IrSNode::Return(iv)))
            }
            Stmt::Block(b) => Ok(mk(IrSNode::Block(self.lower_block(b, expected)?))),
            Stmt::Expr(e) => {
                let (ie, _) = self.lower_expr(e, expected)?;
                Ok(mk(IrSNode::Expr(ie)))
            }
        }
    }

    /// 代入対象の下ろし (型は値側とcheckerが一致保証済み)。
    fn lower_expr_place(&mut self, e: &Sp<Expr>) -> Result<(IrE, SemTy), IrError> {
        self.lower_expr(e, None)
    }
}

/// 定数値 (law静的検査用)。
#[derive(Debug, Clone, PartialEq)]
enum Const {
    Int(i64),
    Float(f64),
    Bool(bool),
}

/// IR式の定数畳み込み。非定数ならNone。
fn const_eval(e: &IrE) -> Option<Const> {
    match &e.node {
        IrENode::Int(v) => Some(Const::Int(*v)),
        IrENode::Float(v) => Some(Const::Float(*v)),
        IrENode::Bool(b) => Some(Const::Bool(*b)),
        IrENode::Unary { op, expr } => {
            let v = const_eval(expr)?;
            match (op, v) {
                (UnOp::Neg, Const::Int(i)) => Some(Const::Int(-i)),
                (UnOp::Neg, Const::Float(f)) => Some(Const::Float(-f)),
                (UnOp::Not, Const::Bool(b)) => Some(Const::Bool(!b)),
                _ => None,
            }
        }
        IrENode::Binary { op, lhs, rhs } => {
            let oc = (*op).clone();
            let l = const_eval(lhs)?;
            let r = const_eval(rhs)?;
            let num = |c: &Const| match c {
                Const::Int(i) => Some(*i as f64),
                Const::Float(f) => Some(*f),
                _ => None,
            };
            match (oc, l, r) {
                (BinOp::Add, Const::Int(a), Const::Int(b)) => Some(Const::Int(a + b)),
                (BinOp::Sub, Const::Int(a), Const::Int(b)) => Some(Const::Int(a - b)),
                (BinOp::Mul, Const::Int(a), Const::Int(b)) => Some(Const::Int(a * b)),
                (BinOp::Div, Const::Int(a), Const::Int(b)) => {
                    if b == 0 {
                        None
                    } else {
                        Some(Const::Int(a / b))
                    }
                }
                (BinOp::Mod, Const::Int(a), Const::Int(b)) => {
                    if b == 0 {
                        None
                    } else {
                        Some(Const::Int(a % b))
                    }
                }
                (BinOp::Add, l, r) => Some(Const::Float(num(&l)? + num(&r)?)),
                (BinOp::Sub, l, r) => Some(Const::Float(num(&l)? - num(&r)?)),
                (BinOp::Mul, l, r) => Some(Const::Float(num(&l)? * num(&r)?)),
                (BinOp::Div, l, r) => Some(Const::Float(num(&l)? / num(&r)?)),
                (BinOp::Eq, l, r) => Some(Const::Bool(l == r)),
                (BinOp::Ne, l, r) => Some(Const::Bool(l != r)),
                (BinOp::Lt, l, r) => Some(Const::Bool(num(&l)? < num(&r)?)),
                (BinOp::Gt, l, r) => Some(Const::Bool(num(&l)? > num(&r)?)),
                (BinOp::Le, l, r) => Some(Const::Bool(num(&l)? <= num(&r)?)),
                (BinOp::Ge, l, r) => Some(Const::Bool(num(&l)? >= num(&r)?)),
                (BinOp::Or, Const::Bool(a), Const::Bool(b)) => Some(Const::Bool(a || b)),
                (BinOp::And, Const::Bool(a), Const::Bool(b)) => Some(Const::Bool(a && b)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// checker済みASTをLang IRに下ろす。
pub fn lower(items: &[Item]) -> Result<IrProgram, IrError> {
    let mut l = Lower::new();
    for it in items {
        if let Item::Struct(s) = it {
            let mut fs = Vec::new();
            for (n, t) in &s.fields {
                fs.push((n.clone(), l.resolve_ty(t)?));
            }
            l.structs.insert(s.name.clone(), fs);
        }
        // enum 名だけ先に集める (型注釈の前方参照のため。variant 表は A-2b)。
        if let Item::Enum(e) = it {
            if !l.enum_names.contains(&e.name) {
                l.enum_names.push(e.name.clone());
            }
        }
    }
    for it in items {
        if let Item::Fn(f) = it {
            let mut ps = Vec::new();
            for p in &f.params {
                ps.push(l.resolve_ty(&p.ty)?);
            }
            let ret = match &f.ret {
                Some(t) => l.resolve_ty(t)?,
                None => SemTy::Unit,
            };
            l.sigs
                .insert(f.name.clone(), (ps, ret));
        }
    }
    // Phase 3: 副作用解析は AST 上で行い、その結果を IrFn に埋め込む。
    let effs = crate::effect::EffectAnalyzer::analyze(items);
    let mut fns = Vec::new();
    for it in items {
        if let Item::Fn(f) = it {
            let (ps_t, ret) = l.sigs.get(&f.name).cloned().unwrap();
            l.ret = ret.clone();
            l.scopes.push(HashMap::new());
            for (p, pt) in f.params.iter().zip(ps_t.iter()) {
                l.bind(p.name.clone(), pt.clone());
            }
            let body = l.lower_block(&f.body, Some(&ret))?;
            l.scopes.pop();
            let params = f
                .params
                .iter()
                .zip(ps_t.iter())
                .map(|(p, t)| (p.name.clone(), t.clone()))
                .collect();
            let effect = effs
                .get(&f.name)
                .copied()
                .unwrap_or(Effect::Unknown);
            fns.push(IrFn {
                name: f.name.clone(),
                params,
                ret,
                body,
                effect,
            });
        }
    }
    Ok(IrProgram {
        structs: l.structs,
        fns,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checker::check;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn ir(src: &str) -> IrProgram {
        let items = parse(lex(src).unwrap()).unwrap();
        check(&items).unwrap();
        lower(&items).unwrap()
    }

    #[test]
    fn hello_lower() {
        let p = ir("fn main()\n    print(\"hi\")\n");
        assert_eq!(p.fns.len(), 1);
    }

    #[test]
    fn result_lower() {
        let p = ir("struct E\n    c: i32\nfn f(x: i32) -> Result[i32, E]\n    if x == 0\n        return Err(E { c: 1 })\n    Ok(x)\n");
        assert_eq!(p.fns.len(), 1);
    }

    #[test]
    fn law_const_true_erased() {
        let p = ir("fn f()\n    law 10 > 0\n    print(1)\n");
        assert!(p.fns[0].body.stmts.len() == 1);
    }

    #[test]
    fn law_const_false_rejected() {
        let items = parse(lex("fn f()\n    law 1 > 2\n    print(1)\n").unwrap()).unwrap();
        check(&items).unwrap();
        let e = lower(&items).unwrap_err();
        assert!(e.to_string().contains("law never holds"));
    }
}
