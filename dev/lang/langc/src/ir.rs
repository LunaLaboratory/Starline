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

/// 下ろし済み enum 定義。payload 型は `Param` を含みうる (generic)。
#[derive(Debug, Clone, PartialEq)]
pub struct IrEnumDef {
    pub params: Vec<String>,
    pub variants: Vec<(String, Vec<(Option<String>, SemTy)>)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrProgram {
    pub structs: HashMap<String, Vec<(String, SemTy)>>,
    /// enum 名 → 定義。
    pub enums: HashMap<String, IrEnumDef>,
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

/// 下ろし済み pattern。`Name` は解決済み (unit variant / 束縛)。
#[derive(Debug, Clone, PartialEq)]
pub enum IrPattern {
    Wild,
    Bool(bool),
    Int(i64),
    Variant { idx: usize, sub: Vec<IrPattern> },
    /// 束縛 (名前、payload 型)。codegen/interp がスロット確保に使う。
    Bind(String, SemTy),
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
    /// enum 値の構築。args は宣言順の payload (struct-variant は並べ替え済み)。
    EnumCons {
        enum_name: String,
        variant_idx: usize,
        args: Vec<IrE>,
    },
    /// `match`。arm 本体は IrBlock。pattern 束縛は本体スコープで有効。
    Match {
        scrutinee: Box<IrE>,
        arms: Vec<(IrPattern, IrBlock)>,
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
    /// enum 名 → 定義 (checker と同じ形)。
    enums: HashMap<String, IrEnumDef>,
    /// 型パラメータのスコープ (enum payload 解決中に設定)。
    ty_params: Vec<String>,
    sigs: HashMap<String, (Vec<SemTy>, SemTy)>,
    scopes: Vec<HashMap<String, SemTy>>,
    ret: SemTy,
}

impl Lower {
    fn new() -> Self {
        Self {
            structs: HashMap::new(),
            enums: HashMap::new(),
            ty_params: Vec::new(),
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
                    } else if self.enums.contains_key(n) {
                        let arity = self
                            .enums
                            .get(n)
                            .map(|d| d.params.len())
                            .unwrap_or(0);
                        if arity == 0 {
                            Ok(SemTy::Enum(n.clone(), Vec::new()))
                        } else {
                            self.err(
                                t.line,
                                t.col,
                                format!(
                                    "enum `{n}` expects {arity} type arguments; use `{n}[...]`"
                                ),
                            )
                        }
                    } else if self.ty_params.contains(n) {
                        Ok(SemTy::Param(n.clone()))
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
                // enum の総称使用 (`Option[i32]`)。arity を検査する。
                if self.enums.contains_key(n) {
                    let arity =
                        self.enums.get(n).map(|d| d.params.len()).unwrap_or(0);
                    if args.len() != arity {
                        return self.err(
                            t.line,
                            t.col,
                            format!(
                                "enum `{n}` expects {arity} type arguments, got {}",
                                args.len()
                            ),
                        );
                    }
                    let mut r = Vec::new();
                    for a in args {
                        r.push(self.resolve_ty(a)?);
                    }
                    Ok(SemTy::Enum(n.clone(), r))
                } else {
                    let mut r = Vec::new();
                    for a in args {
                        r.push(self.resolve_ty(a)?);
                    }
                    Ok(SemTy::Generic(n.clone(), r))
                }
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
                // `E.V`: E が enum 名で同名変数束縛がなければ unit variant。
                // (checker と同じ規則。変数名前空間を優先する)
                if let Expr::Ident(ename) = &base.node {
                    if self.enums.contains_key(ename) && self.lookup(ename).is_none() {
                        match self.enum_variant(ename, field) {
                            Some((idx, fs)) if fs.is_empty() => {
                                // 値がないため注釈からのみ決定できる。
                                let targs = match expected {
                                    Some(SemTy::Enum(n, eargs)) if n == ename => {
                                        eargs.clone()
                                    }
                                    _ => {
                                        let generic = self
                                            .enums
                                            .get(ename)
                                            .is_some_and(|d| !d.params.is_empty());
                                        if generic {
                                            return self.err(
                                                line,
                                                col,
                                                format!(
                                                    "cannot infer type arguments of `{ename}`; add a type annotation"
                                                ),
                                            );
                                        }
                                        Vec::new()
                                    }
                                };
                                return Ok(mk(
                                    IrENode::EnumCons {
                                        enum_name: ename.clone(),
                                        variant_idx: idx,
                                        args: Vec::new(),
                                    },
                                    SemTy::Enum(ename.clone(), targs),
                                ));
                            }
                            _ => {
                                return self.err(
                                    line,
                                    col,
                                    "enum variant shape mismatch (checker bug)".into(),
                                )
                            }
                        }
                    }
                }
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
                } else if let Expr::Field { base, field } = &func.node {
                    // `E.V(args)`: tuple variant の構築 (checker が形状保証)。
                    if let Expr::Ident(ename) = &base.node {
                        if self.enums.contains_key(ename) && self.lookup(ename).is_none() {
                            let (idx, def_fields) = match self.enum_variant(ename, field) {
                                Some((i, fs)) => (i, fs),
                                None => {
                                    return self.err(
                                        line,
                                        col,
                                        "enum variant shape mismatch (checker bug)".into(),
                                    )
                                }
                            };
                            let refs: Vec<&Sp<Expr>> = args.iter().collect();
                            let (ia, targs) = self.lower_enum_args(
                                ename,
                                expected,
                                &def_fields,
                                &refs,
                                line,
                                col,
                            )?;
                            return Ok(mk(
                                IrENode::EnumCons {
                                    enum_name: ename.clone(),
                                    variant_idx: idx,
                                    args: ia,
                                },
                                SemTy::Enum(ename.clone(), targs),
                            ));
                        }
                    }
                    self.err(line, col, "cannot call this expression".into())
                } else {
                    self.err(line, col, "cannot call this expression".into())
                }
            }
            Expr::Match { scrutinee, arms } => {
                let (is, it) = self.lower_expr(scrutinee, None)?;
                // 参照越しはたどる (`match &x`)。束縛は値型で行う
                // (checker が借用越しの非Copy束縛を拒否済み)。
                let match_ty = match &it {
                    SemTy::Ref { inner, .. } => (**inner).clone(),
                    other => other.clone(),
                };
                // pattern 用の置換表 (generic scrutinee の具体化)。
                let pmap: Vec<(String, SemTy)> = match &match_ty {
                    SemTy::Enum(n, args) => match self.enums.get(n).cloned() {
                        Some(def) if def.params.len() == args.len() => def
                            .params
                            .iter()
                            .cloned()
                            .zip(args.iter().cloned())
                            .collect(),
                        _ => Vec::new(),
                    },
                    _ => Vec::new(),
                };
                let mut iarms = Vec::new();
                let mut mty: Option<SemTy> = None;
                for arm in arms {
                    // arm 単位スコープ (非リーク)。lower_block が内側を作る。
                    self.scopes.push(HashMap::new());
                    let ipat = self.lower_pattern(&arm.pat, &match_ty, &pmap)?;
                    let ib = self.lower_block(&arm.body, expected)?;
                    self.scopes.pop();
                    if mty.is_none() {
                        mty = Some(Self::block_tail_ty(&ib));
                    }
                    iarms.push((ipat, ib));
                }
                let t = mty.unwrap_or(SemTy::Unit);
                Ok(mk(
                    IrENode::Match {
                        scrutinee: Box::new(is),
                        arms: iarms,
                    },
                    t,
                ))
            }
            Expr::EnumStruct {
                enum_name,
                variant,
                fields,
            } => {
                // struct-variant を宣言順に並べ替える (checker が形状保証)。
                let (idx, decl) = match self.enum_variant(enum_name, variant) {
                    Some((i, fs)) => (i, fs),
                    None => {
                        return self.err(
                            line,
                            col,
                            format!("unknown variant `{enum_name}.{variant}` (checker bug)"),
                        )
                    }
                };
                let mut fexprs = Vec::new();
                for (dname, _) in decl.iter().filter_map(|(n, t)| n.as_ref().map(|x| (x, t))) {
                    let (_, fe) = fields
                        .iter()
                        .find(|(f, _)| f == dname)
                        .ok_or_else(|| IrError {
                            line,
                            col,
                            msg: format!("missing field `{dname}` (checker bug)"),
                        })?;
                    fexprs.push(fe);
                }
                let (ifs, targs) = self.lower_enum_args(
                    enum_name,
                    expected,
                    &decl,
                    &fexprs,
                    line,
                    col,
                )?;
                Ok(mk(
                    IrENode::EnumCons {
                        enum_name: enum_name.clone(),
                        variant_idx: idx,
                        args: ifs,
                    },
                    SemTy::Enum(enum_name.clone(), targs),
                ))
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

    /// enum の variant を名前で引く (idx、payload [(field名?, 型)])。
    /// payload 型は定義のまま (`Param` を含みうる)。呼び出し側で置換する。
    fn enum_variant(
        &self,
        ename: &str,
        vname: &str,
    ) -> Option<(usize, Vec<(Option<String>, SemTy)>)> {
        self.enums.get(ename).and_then(|d| {
            d.variants
                .iter()
                .position(|(n, _)| n == vname)
                .and_then(|i| Some((i, d.variants.get(i)?.1.clone())))
        })
    }

    /// pattern の下ろし。`Name` は unit variant か束縛かに解決する
    /// (checker と同じ規則)。束縛は現在のスコープに入れる。
    /// expected は参照外し済みの match 対象型。
    fn lower_pattern(
        &mut self,
        pat: &Sp<Pattern>,
        expected: &SemTy,
        map: &[(String, SemTy)],
    ) -> Result<IrPattern, IrError> {
        let line = pat.line;
        let col = pat.col;
        match &pat.node {
            Pattern::Wild => Ok(IrPattern::Wild),
            Pattern::Bool(b) => Ok(IrPattern::Bool(*b)),
            Pattern::Int(v) => Ok(IrPattern::Int(*v)),
            Pattern::Name(n) => {
                if let SemTy::Enum(e, _) = expected {
                    if let Some((i, fs)) = self.enum_variant(e, n) {
                        if fs.is_empty() {
                            return Ok(IrPattern::Variant {
                                idx: i,
                                sub: Vec::new(),
                            });
                        }
                    }
                }
                self.bind(n.clone(), expected.clone());
                Ok(IrPattern::Bind(n.clone(), expected.clone()))
            }
            Pattern::Variant { name, sub } => {
                let (idx, fields) = match expected {
                    SemTy::Enum(e, _) => match self.enum_variant(e, name) {
                        Some((i, fs)) => (i, fs),
                        None => {
                            return self.err(line, col, format!("unknown variant `{e}.{name}`"))
                        }
                    },
                    _ => return self.err(line, col, "variant pattern for non-enum".into()),
                };
                // tuple payload のみ (checker が形状保証)。型を置換して再帰する。
                let mut isub = Vec::new();
                for (s, (_, t)) in sub.iter().zip(fields.iter()) {
                    let st = crate::checker::Checker::subst_ty_params(t, map);
                    isub.push(self.lower_pattern(s, &st, map)?);
                }
                Ok(IrPattern::Variant { idx, sub: isub })
            }
            Pattern::StructVariant { name, fields } => {
                let (idx, decl) = match expected {
                    SemTy::Enum(e, _) => match self.enum_variant(e, name) {
                        Some((i, fs)) => (i, fs),
                        None => {
                            return self.err(line, col, format!("unknown variant `{e}.{name}`"))
                        }
                    },
                    _ => return self.err(line, col, "variant pattern for non-enum".into()),
                };
                // 宣言順に並べ替える (checker が全フィールド存在を保証)。
                // 型を置換して再帰する。
                let mut isub = Vec::new();
                for (dname, dt) in decl.iter().filter_map(|(n, t)| n.as_ref().map(|x| (x, t))) {
                    let (_, s) = fields
                        .iter()
                        .find(|(f, _)| f == dname)
                        .ok_or_else(|| IrError {
                            line,
                            col,
                            msg: format!("missing field `{dname}` in pattern (checker bug)"),
                        })?;
                    let st = crate::checker::Checker::subst_ty_params(dt, map);
                    isub.push(self.lower_pattern(s, &st, map)?);
                }
                Ok(IrPattern::Variant { idx, sub: isub })
            }
        }
    }

    /// ブロック末尾式の型 (match 式全体の型付け用。空は Unit)。
    fn block_tail_ty(b: &IrBlock) -> SemTy {
        match b.stmts.last() {
            Some(s) => match &s.node {
                IrSNode::Expr(e) => e.ty.clone(),
                IrSNode::Return(_) => SemTy::Never,
                _ => SemTy::Unit,
            },
            None => SemTy::Unit,
        }
    }

    /// 定義 payload 型と値の型から型引数を推論する。
    /// (`Param(T)` → 値の具象型。checker が一致保証済みのため抽出のみ)
    fn match_infer_args(
        def_ty: &SemTy,
        val_ty: &SemTy,
        map: &mut Vec<(String, Option<SemTy>)>,
    ) -> Result<(), String> {
        match (def_ty, val_ty) {
            (SemTy::Param(p), vt) => {
                match map.iter_mut().find(|(k, _)| k == p) {
                    Some((_, slot)) => {
                        if slot.is_none() {
                            *slot = Some(vt.clone());
                        }
                        Ok(())
                    }
                    None => Err(format!("unknown type parameter `{p}`")),
                }
            }
            (SemTy::Ref { inner: a, .. }, SemTy::Ref { inner: b, .. })
            | (SemTy::Ptr(a), SemTy::Ptr(b)) => Self::match_infer_args(a, b, map),
            (SemTy::Generic(n1, a1), SemTy::Generic(n2, a2))
            | (SemTy::Enum(n1, a1), SemTy::Enum(n2, a2)) => {
                if n1 != n2 || a1.len() != a2.len() {
                    return Err("type shape mismatch (checker bug)".into());
                }
                for (x, y) in a1.iter().zip(a2.iter()) {
                    Self::match_infer_args(x, y, map)?;
                }
                Ok(())
            }
            (SemTy::Range(a1, b1), SemTy::Range(a2, b2)) => {
                Self::match_infer_args(a1, a2, map)?;
                Self::match_infer_args(b1, b2, map)
            }
            _ => Ok(()),
        }
    }

    /// tuple payload 値の2-phase lowering。
    /// phase1 (expected なし) → 型引数推論 → phase2 (置換型で再lower)。
    /// (リテラルの既定型を正しく付けるため。`Some(1)` の `1` 等)
    /// 戻り値: (値の IrE, 型引数)。
    fn lower_enum_args(
        &mut self,
        ename: &str,
        expected: Option<&SemTy>,
        def_fields: &[(Option<String>, SemTy)],
        args: &[&Sp<Expr>],
        line: usize,
        col: usize,
    ) -> Result<(Vec<IrE>, Vec<SemTy>), IrError> {
        let def = self.enums.get(ename).ok_or_else(|| IrError {
            line,
            col,
            msg: format!("unknown enum `{ename}` (checker bug)"),
        })?.clone();
        // 1) 型引数の決定。注釈があればそれを使い、なければ値から推論する。
        let map: Vec<(String, SemTy)> = match expected {
            Some(SemTy::Enum(n, eargs)) if n == ename && eargs.len() == def.params.len() => {
                def.params.iter().cloned().zip(eargs.iter().cloned()).collect()
            }
            _ if def.params.is_empty() => Vec::new(),
            _ => {
                let mut vtys = Vec::new();
                for a in args {
                    vtys.push(self.lower_expr(a, None)?.1);
                }
                let mut imap: Vec<(String, Option<SemTy>)> = def
                    .params
                    .iter()
                    .map(|p| (p.clone(), None))
                    .collect();
                for ((_, dt), vt) in def_fields.iter().zip(vtys.iter()) {
                    Self::match_infer_args(dt, vt, &mut imap).map_err(|msg| IrError {
                        line,
                        col,
                        msg,
                    })?;
                }
                let mut out = Vec::new();
                for (p, o) in imap {
                    match o {
                        Some(t) => out.push((p, t)),
                        None => {
                            return self.err(
                                line,
                                col,
                                format!(
                                    "cannot infer type argument `{p}` of `{ename}`; add a type annotation"
                                ),
                            )
                        }
                    }
                }
                out
            }
        };
        // 2) 置換型で下ろす。
        let mut ias = Vec::new();
        for ((_, dt), a) in def_fields.iter().zip(args.iter()) {
            let st = crate::checker::Checker::subst_ty_params(dt, &map);
            ias.push(self.lower_expr(a, Some(&st))?.0);
        }
        let targs = map.iter().map(|(_, t)| t.clone()).collect();
        Ok((ias, targs))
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
        // enum 名を先に集める (前方参照のため)。
        if let Item::Enum(e) = it {
            if !l.enums.contains_key(&e.name) {
                l.enums.insert(
                    e.name.clone(),
                    IrEnumDef {
                        params: e.type_params.clone(),
                        variants: Vec::new(),
                    },
                );
            }
        }
    }
    // enum payload を解決する (struct 解決の後なので struct 参照可)。
    // 空 variants が未処理の印。解決中は型パラメータをスコープに入れる。
    for it in items {
        if let Item::Enum(e) = it {
            let pending = l
                .enums
                .get(&e.name)
                .is_some_and(|d| d.variants.is_empty());
            if !pending {
                continue;
            }
            let saved = std::mem::take(&mut l.ty_params);
            l.ty_params = e.type_params.clone();
            let mut vs = Vec::new();
            for v in &e.variants {
                let mut fs = Vec::new();
                match &v.payload {
                    VariantPayload::Unit => {}
                    VariantPayload::Tuple(tys) => {
                        for t in tys {
                            fs.push((None, l.resolve_ty(t)?));
                        }
                    }
                    VariantPayload::Struct(flds) => {
                        for (n, t) in flds {
                            fs.push((Some(n.clone()), l.resolve_ty(t)?));
                        }
                    }
                }
                vs.push((v.name.clone(), fs));
            }
            l.ty_params = saved;
            if let Some(d) = l.enums.get_mut(&e.name) {
                d.variants = vs;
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
        enums: l.enums,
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
    fn enum_cons_lower() {
        let src = "enum Shape\n    Point\n    Circle(f64)\n    Rect { w: f64, h: f64 }\nfn main()\n    let c = Shape.Circle(1.0)\n    let p = Shape.Point\n    let r = Shape.Rect { h: 2.0, w: 1.0 }\n    print(1)\n";
        let p = ir(src);
        // enums 表。
        let sh = p.enums.get("Shape").expect("enums table");
        assert_eq!(sh.variants.len(), 3);
        assert_eq!(sh.variants[0].0, "Point");
        let main = p.fns.iter().find(|f| f.name == "main").unwrap();
        let init = |i: usize| -> &IrE {
            match &main.body.stmts[i].node {
                IrSNode::Let { init, .. } => init,
                s => panic!("expected let, got {s:?}"),
            }
        };
        match &init(0).node {
            IrENode::EnumCons {
                enum_name,
                variant_idx,
                args,
            } => {
                assert_eq!(enum_name, "Shape");
                assert_eq!(*variant_idx, 1);
                assert_eq!(args.len(), 1);
            }
            n => panic!("expected EnumCons, got {n:?}"),
        }
        match &init(1).node {
            IrENode::EnumCons {
                variant_idx, args, ..
            } => {
                assert_eq!(*variant_idx, 0);
                assert!(args.is_empty());
            }
            n => panic!("expected EnumCons, got {n:?}"),
        }
        // struct-variant は宣言順 (w, h) に並べ替えられる。値は 1.0, 2.0 の順。
        match &init(2).node {
            IrENode::EnumCons {
                variant_idx, args, ..
            } => {
                assert_eq!(*variant_idx, 2);
                assert_eq!(args.len(), 2);
                assert!(matches!(&args[0].node, IrENode::Float(v) if *v == 1.0));
                assert!(matches!(&args[1].node, IrENode::Float(v) if *v == 2.0));
            }
            n => panic!("expected EnumCons, got {n:?}"),
        }
    }

    #[test]
    fn match_lower() {
        let src = "enum E\n    A\n    B(i32)\nfn f(x: E) -> i32\n    match x {\n        A => 1\n        B(v) => v\n    }\nfn main()\n    print(1)\n";
        let p = ir(src);
        let f = p.fns.iter().find(|f| f.name == "f").unwrap();
        match &f.body.stmts[0].node {
            IrSNode::Expr(e) => match &e.node {
                IrENode::Match { scrutinee, arms } => {
                    assert!(matches!(&scrutinee.node, IrENode::Var(_)));
                    assert_eq!(arms.len(), 2);
                    assert!(matches!(&arms[0].0, IrPattern::Variant { idx: 0, .. }));
                    match &arms[1].0 {
                        IrPattern::Variant { idx, sub } => {
                            assert_eq!(*idx, 1);
                            assert!(matches!(sub[0], IrPattern::Bind(_, _)));
                        }
                        q => panic!("expected variant pattern, got {q:?}"),
                    }
                    // B(v) => v の本体は束縛を読む。
                    match &arms[1].1.stmts[0].node {
                        IrSNode::Expr(b) => assert!(matches!(&b.node, IrENode::Var(_))),
                        s => panic!("expected expr body, got {s:?}"),
                    }
                }
                n => panic!("expected Match, got {n:?}"),
            },
            s => panic!("expected expr, got {s:?}"),
        }
    }

    #[test]
    fn match_borrow_lower() {
        // `match &x` は scrutinee が Borrow のまま下りる (A-3 で参照越しに読む)。
        let src = "enum E\n    A(f64)\n    B\nfn f(x: E) -> f64\n    match &x {\n        A(v) => v\n        B => 0\n    }\nfn main()\n    print(1)\n";
        let p = ir(src);
        let f = p.fns.iter().find(|f| f.name == "f").unwrap();
        match &f.body.stmts[0].node {
            IrSNode::Expr(e) => match &e.node {
                IrENode::Match { scrutinee, arms } => {
                    assert!(matches!(&scrutinee.node, IrENode::Borrow { .. }));
                    assert_eq!(arms.len(), 2);
                }
                n => panic!("expected Match, got {n:?}"),
            },
            s => panic!("expected expr, got {s:?}"),
        }
    }

    #[test]
    fn generic_enum_lower() {
        // 型引数は使用側で具体化される (Bind の型が i32)。
        let src = "enum Option[T]\n    Some(T)\n    None\nfn f(x: Option[i32]) -> i32\n    match x {\n        Some(v) => v\n        None => 0\n    }\nfn main()\n    let y: Option[i32] = Option.Some(5)\n    print(f(y))\n";
        let p = ir(src);
        let def = p.enums.get("Option").expect("enums table");
        assert_eq!(def.params, vec!["T".to_string()]);
        let f = p.fns.iter().find(|f| f.name == "f").unwrap();
        match &f.body.stmts[0].node {
            IrSNode::Expr(e) => match &e.node {
                IrENode::Match { arms, .. } => match &arms[0].0 {
                    IrPattern::Variant { idx, sub } => {
                        assert_eq!(*idx, 0);
                        assert!(matches!(sub[0], IrPattern::Bind(_, _)));
                    }
                    q => panic!("expected variant pattern, got {q:?}"),
                },
                n => panic!("expected Match, got {n:?}"),
            },
            s => panic!("expected expr, got {s:?}"),
        }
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
