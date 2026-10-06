//! Lang型検査・所有権・借用検査 (v0.1: 基本検査)。
//!
//! - 型: プリミティブ・構造体・参照・`ptr`・総称 (`[]`)。整数リテラル既定i32。
//! - 所有権: move意味論 (非Copy型)、Copy型は整数・浮動・bool・char・unit・共有参照・生ポインタ。
//! - 借用: 共有×複数または排他×1。loan範囲はholder最終使用までの基本解析。
//! - `unsafe` 外での生ポインタ参照外しを拒否。ローカル借用のreturnを拒否。
//! - 戻り値省略は `()` と解釈する (hello.lang対応。要追認)。

use crate::ast::*;
use std::collections::HashMap;
use std::fmt;

/// 検査エラー。
#[derive(Debug, Clone, PartialEq)]
pub struct CheckError {
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "check error at {}:{}: {}", self.line, self.col, self.msg)
    }
}

impl std::error::Error for CheckError {}

/// 意味論型。
#[derive(Debug, Clone, PartialEq)]
pub enum SemTy {
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
    Bool,
    Char,
    Str,
    Unit,
    Struct(String),
    Ref {
        exclusive: bool,
        inner: Box<SemTy>,
    },
    Ptr(Box<SemTy>),
    Generic(String, Vec<SemTy>),
    Range(Box<SemTy>, Box<SemTy>),
    InferInt(u32),
    InferGen(u32),
    Never,
    Error,
}

impl SemTy {
    fn is_copy(&self) -> bool {
        match self {
            SemTy::I32
            | SemTy::U32
            | SemTy::I64
            | SemTy::U64
            | SemTy::F32
            | SemTy::F64
            | SemTy::Bool
            | SemTy::Char
            | SemTy::Unit
            | SemTy::Error => true,
            SemTy::Ref { exclusive, .. } => !exclusive,
            SemTy::Ptr(_) => true,
            _ => false,
        }
    }

    fn is_int(&self) -> bool {
        matches!(
            self,
            SemTy::I32 | SemTy::U32 | SemTy::I64 | SemTy::U64 | SemTy::InferInt(_)
        )
    }

    fn is_float(&self) -> bool {
        matches!(self, SemTy::F32 | SemTy::F64)
    }
}

type SlotId = u32;

#[derive(Debug, Clone)]
struct Slot {
    ty: SemTy,
    mutable: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Holder {
    Temp,
    Slot(SlotId),
}

#[derive(Debug, Clone)]
enum Ev {
    Read(SlotId),
    /// 借用形成時の基底参照。loan競合の対象外、move検査の対象。
    BaseRead(SlotId),
    Write(SlotId),
    Move(SlotId),
    Borrow {
        lid: usize,
        var: SlotId,
        excl: bool,
        holder: Holder,
    },
    Bind(SlotId),
}

#[derive(Debug, Clone)]
struct FnSig {
    params: Vec<SemTy>,
    ret: SemTy,
}

pub struct Checker {
    structs: HashMap<String, Vec<(String, SemTy)>>,
    fns: HashMap<String, FnSig>,
    scopes: Vec<HashMap<String, SlotId>>,
    slots: HashMap<SlotId, Slot>,
    next_slot: SlotId,
    subst: HashMap<u32, SemTy>,
    next_tyvar: u32,
    next_loan: usize,
    int_vars: Vec<u32>,
    events: Vec<(usize, Ev)>,
    stmt_pos: Vec<(usize, usize, usize)>,
    stmt_idx: usize,
    in_unsafe: u32,
    ret_ty: SemTy,
    errors: Vec<CheckError>,
}

impl Checker {
    fn new() -> Self {
        Self {
            structs: HashMap::new(),
            fns: HashMap::new(),
            scopes: vec![HashMap::new()],
            slots: HashMap::new(),
            next_slot: 0,
            subst: HashMap::new(),
            next_tyvar: 0,
            next_loan: 0,
            int_vars: Vec::new(),
            events: Vec::new(),
            stmt_pos: Vec::new(),
            stmt_idx: 0,
            in_unsafe: 0,
            ret_ty: SemTy::Unit,
            errors: Vec::new(),
        }
    }

    fn err(&mut self, line: usize, col: usize, msg: String) {
        self.errors.push(CheckError { line, col, msg });
    }

    fn pos_of(&self, idx: usize) -> (usize, usize) {
        self.stmt_pos
            .iter()
            .rev()
            .find(|(i, _, _)| *i == idx)
            .map(|(_, l, c)| (*l, *c))
            .unwrap_or((0, 0))
    }

    fn fresh_int(&mut self) -> SemTy {
        let id = self.next_tyvar;
        self.next_tyvar += 1;
        self.int_vars.push(id);
        SemTy::InferInt(id)
    }

    fn fresh_gen(&mut self) -> SemTy {
        let id = self.next_tyvar;
        self.next_tyvar += 1;
        SemTy::InferGen(id)
    }

    fn resolve(&self, t: &SemTy) -> SemTy {
        match t {
            SemTy::InferInt(id) | SemTy::InferGen(id) => match self.subst.get(id) {
                Some(u) => self.resolve(u),
                None => t.clone(),
            },
            SemTy::Ref { exclusive, inner } => SemTy::Ref {
                exclusive: *exclusive,
                inner: Box::new(self.resolve(inner)),
            },
            SemTy::Ptr(inner) => SemTy::Ptr(Box::new(self.resolve(inner))),
            SemTy::Generic(n, args) => {
                SemTy::Generic(n.clone(), args.iter().map(|a| self.resolve(a)).collect())
            }
            SemTy::Range(a, b) => {
                SemTy::Range(Box::new(self.resolve(a)), Box::new(self.resolve(b)))
            }
            _ => t.clone(),
        }
    }

    fn occurs(&self, id: u32, t: &SemTy) -> bool {
        match self.resolve(t) {
            SemTy::InferInt(i) | SemTy::InferGen(i) => i == id,
            SemTy::Ref { inner, .. } | SemTy::Ptr(inner) => self.occurs(id, &inner),
            SemTy::Generic(_, args) => args.iter().any(|a| self.occurs(id, a)),
            SemTy::Range(a, b) => self.occurs(id, &a) || self.occurs(id, &b),
            _ => false,
        }
    }

    fn bind(&mut self, id: u32, t: &SemTy, line: usize, col: usize) {
        if self.occurs(id, t) {
            self.err(line, col, "infinite type".into());
            return;
        }
        self.subst.insert(id, t.clone());
    }

    /// substのInfer辺りをたどり、targetに到達可能か調べる (循環検出用)。
    fn reaches(&self, mut cur: u32, target: u32) -> bool {
        let mut n = 0;
        loop {
            if cur == target {
                return true;
            }
            match self.subst.get(&cur) {
                Some(SemTy::InferInt(x)) | Some(SemTy::InferGen(x)) => {
                    cur = *x;
                }
                _ => return false,
            }
            n += 1;
            if n > 10_000 {
                return true;
            }
        }
    }

    /// 単一化。失敗時はエラーを記録しfalse。
    fn unify(&mut self, a: &SemTy, b: &SemTy, line: usize, col: usize) -> bool {
        let a = self.resolve(a);
        let b = self.resolve(b);
        match (&a, &b) {
            (SemTy::Error, _) | (_, SemTy::Error) => true,
            (SemTy::Never, _) | (_, SemTy::Never) => true,
            (SemTy::InferInt(id), t) | (t, SemTy::InferInt(id)) => {
                let id = *id;
                if t.is_int() || t.is_float() || matches!(t, SemTy::InferInt(_) | SemTy::InferGen(_))
                {
                    // 既に同値クラスなら何もしない (循環bindの回避)。
                    if let SemTy::InferInt(o) | SemTy::InferGen(o) = &t {
                        if self.reaches(*o, id) {
                            return true;
                        }
                    }
                    self.bind(id, &t, line, col);
                    true
                } else {
                    self.err(line, col, format!("expected number, found {t:?}"));
                    false
                }
            }
            (SemTy::InferGen(id), t) | (t, SemTy::InferGen(id)) => {
                let id = *id;
                if let SemTy::InferInt(o) | SemTy::InferGen(o) = &t {
                    if self.reaches(*o, id) {
                        return true;
                    }
                }
                self.bind(id, &t, line, col);
                true
            }
            (
                SemTy::Ref {
                    exclusive: e1,
                    inner: i1,
                },
                SemTy::Ref {
                    exclusive: e2,
                    inner: i2,
                },
            ) => {
                if e1 != e2 {
                    self.err(line, col, "borrow kind mismatch".into());
                    return false;
                }
                self.unify(i1, i2, line, col)
            }
            (SemTy::Ptr(i1), SemTy::Ptr(i2)) => self.unify(i1, i2, line, col),
            (SemTy::Generic(n1, a1), SemTy::Generic(n2, a2)) => {
                if n1 != n2 || a1.len() != a2.len() {
                    self.err(line, col, format!("type mismatch: {a:?} vs {b:?}"));
                    return false;
                }
                a1.iter()
                    .zip(a2.iter())
                    .all(|(x, y)| self.unify(x, y, line, col))
            }
            (SemTy::Range(a1, b1), SemTy::Range(a2, b2)) => {
                self.unify(a1, a2, line, col) && self.unify(b1, b2, line, col)
            }
            _ => {
                if a == b {
                    true
                } else {
                    self.err(line, col, format!("type mismatch: {a:?} vs {b:?}"));
                    false
                }
            }
        }
    }

    fn lookup(&self, name: &str) -> Option<SlotId> {
        for scope in self.scopes.iter().rev() {
            if let Some(id) = scope.get(name) {
                return Some(*id);
            }
        }
        None
    }

    fn bind_slot(&mut self, name: String, ty: SemTy, mutable: bool) -> SlotId {
        let id = self.next_slot;
        self.next_slot += 1;
        self.slots.insert(id, Slot { ty, mutable });
        self.scopes.last_mut().unwrap().insert(name, id);
        self.events.push((self.stmt_idx, Ev::Bind(id)));
        id
    }

    fn from_ast_ty(&mut self, t: &Sp<Ty>) -> SemTy {
        match &t.node {
            Ty::Unit => SemTy::Unit,
            Ty::Named(n) => match n.as_str() {
                "i32" => SemTy::I32,
                "u32" => SemTy::U32,
                "i64" => SemTy::I64,
                "u64" => SemTy::U64,
                "f32" => SemTy::F32,
                "f64" => SemTy::F64,
                "bool" => SemTy::Bool,
                "char" => SemTy::Char,
                "str" => SemTy::Str,
                _ => {
                    if self.structs.contains_key(n) {
                        SemTy::Struct(n.clone())
                    } else {
                        self.err(t.line, t.col, format!("unknown type `{n}`"));
                        SemTy::Error
                    }
                }
            },
            Ty::Ref { exclusive, inner } => SemTy::Ref {
                exclusive: *exclusive,
                inner: Box::new(self.from_ast_ty(inner)),
            },
            Ty::Ptr(inner) => SemTy::Ptr(Box::new(self.from_ast_ty(inner))),
            Ty::Generic(n, args) => {
                SemTy::Generic(n.clone(), args.iter().map(|a| self.from_ast_ty(a)).collect())
            }
        }
    }

    /// place式の根スロット。
    fn place_root(&mut self, e: &Sp<Expr>) -> Option<SlotId> {
        match &e.node {
            Expr::Ident(n) => {
                let id = self.lookup(n);
                if id.is_none() {
                    self.err(e.line, e.col, format!("unknown variable `{n}`"));
                }
                id
            }
            Expr::Field { base, .. } => self.place_root(base),
            Expr::Deref(inner) => self.place_root(inner),
            _ => None,
        }
    }

    /// place式の (根スロット, 型)。イベントを出さない。
    fn place_ty(&mut self, e: &Sp<Expr>) -> Option<(SlotId, SemTy)> {
        match &e.node {
            Expr::Ident(n) => match self.lookup(n) {
                Some(s) => Some((s, self.slots[&s].ty.clone())),
                None => {
                    self.err(e.line, e.col, format!("unknown variable `{n}`"));
                    None
                }
            },
            Expr::Field { base, field } => {
                let (root, bt) = match self.place_ty(base)? {
                    v => v,
                };
                // 参照越しは自動でたどる。
                let st = match self.resolve(&bt) {
                    SemTy::Ref { inner, .. } => self.resolve(&inner),
                    other => other,
                };
                match st {
                    SemTy::Struct(name) => match self.structs.get(&name).cloned() {
                        Some(fs) => match fs.iter().find(|(f, _)| f == field) {
                            Some((_, ft)) => Some((root, ft.clone())),
                            None => {
                                self.err(e.line, e.col, format!("unknown field `{field}`"));
                                None
                            }
                        },
                        None => {
                            self.err(e.line, e.col, format!("unknown struct `{name}`"));
                            None
                        }
                    },
                    SemTy::Error => Some((root, SemTy::Error)),
                    _ => {
                        self.err(e.line, e.col, "field access on non-struct".into());
                        None
                    }
                }
            }
            Expr::Deref(inner) => {
                let it = self.check_expr(inner, None);
                self.use_value(inner, &it);
                match self.resolve(&it) {
                    SemTy::Ptr(t) => {
                        if self.in_unsafe == 0 {
                            self.err(e.line, e.col, "raw deref outside `unsafe`".into());
                        }
                        self.place_root(inner).map(|r| (r, (*t).clone()))
                    }
                    SemTy::Error => None,
                    _ => {
                        self.err(e.line, e.col, "can only deref `ptr T`".into());
                        None
                    }
                }
            }
            _ => None,
        }
    }

    /// 値使用。アクセスされる型のCopy性でRead/Moveを分ける。
    /// 借用式自体は移動ではない (Borrowイベント側で記録済み)。
    fn use_value(&mut self, e: &Sp<Expr>, accessed: &SemTy) {
        if matches!(e.node, Expr::Borrow { .. }) {
            return;
        }
        if let Some(s) = self.place_root(e) {
            if self.resolve(accessed).is_copy() {
                self.events.push((self.stmt_idx, Ev::Read(s)));
            } else {
                self.events.push((self.stmt_idx, Ev::Move(s)));
            }
        }
    }

    fn check_expr(&mut self, e: &Sp<Expr>, expected: Option<&SemTy>) -> SemTy {
        let line = e.line;
        let col = e.col;
        let t = match &e.node {
            Expr::Int(_) => self.fresh_int(),
            Expr::Float(_) => SemTy::F64,
            Expr::Str(_) => SemTy::Str,
            Expr::Char(_) => SemTy::Char,
            Expr::Bool(_) => SemTy::Bool,
            Expr::Ident(n) => match self.lookup(n) {
                Some(s) => {
                    let ty = self.slots[&s].ty.clone();
                    self.use_value(e, &ty);
                    ty
                }
                None => {
                    self.err(line, col, format!("unknown variable `{n}`"));
                    SemTy::Error
                }
            },
            Expr::Unary { op, expr } => {
                let it = self.check_expr(expr, None);
                match op {
                    UnOp::Neg => {
                        let r = self.resolve(&it);
                        if !(r.is_int() || r == SemTy::F64) {
                            self.err(line, col, "cannot negate this type".into());
                            SemTy::Error
                        } else {
                            it
                        }
                    }
                    UnOp::Not => {
                        self.unify(&it, &SemTy::Bool, line, col);
                        SemTy::Bool
                    }
                }
            }
            Expr::Binary { op, lhs, rhs } => {
                let lt = self.check_expr(lhs, None);
                let rt = self.check_expr(rhs, None);
                match op {
                    BinOp::Or | BinOp::And => {
                        self.unify(&lt, &SemTy::Bool, line, col);
                        self.unify(&rt, &SemTy::Bool, line, col);
                        SemTy::Bool
                    }
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => {
                        self.unify(&lt, &rt, line, col);
                        SemTy::Bool
                    }
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                        if !self.unify(&lt, &rt, line, col) {
                            SemTy::Error
                        } else {
                            let r = self.resolve(&lt);
                            if !(r.is_int() || r == SemTy::F64) {
                                self.err(line, col, "arithmetic on non-number".into());
                                SemTy::Error
                            } else {
                                r
                            }
                        }
                    }
                }
            }
            Expr::Range { lo, hi } => {
                let lt = self.check_expr(lo, None);
                let rt = self.check_expr(hi, None);
                if !self.resolve(&lt).is_int() {
                    self.err(line, col, "range bound must be integer".into());
                }
                if !self.resolve(&rt).is_int() {
                    self.err(line, col, "range bound must be integer".into());
                }
                self.unify(&lt, &rt, line, col);
                SemTy::Range(Box::new(lt), Box::new(rt))
            }
            Expr::Field { base, field } => {
                let mark = self.events.len();
                let bt = self.check_expr(base, None);
                // 参照越しは自動でたどる (`p.x` where p: `&mut P`)。
                // base検査で出た同一stmtのroot使用はReadに格下げする
                // (参照越しの読取はholderを移動しない)。
                let st = match self.resolve(&bt) {
                    SemTy::Ref { inner, .. } => {
                        if let Some(r) = self.place_root(base) {
                            for (_, ev) in self.events.iter_mut().skip(mark) {
                                if let Ev::Move(s) = ev {
                                    if *s == r {
                                        *ev = Ev::Read(*s);
                                    }
                                }
                            }
                        }
                        self.resolve(&inner)
                    }
                    other => other,
                };
                match st {
                    SemTy::Struct(name) => match self.structs.get(&name).cloned() {
                        Some(fields) => match fields.iter().find(|(f, _)| f == field) {
                            Some((_, ft)) => {
                                // フィールド型のCopy性で判定し直す。
                                // base検査で出た同一stmtのroot使用を格下げ/据え置きする。
                                if let Some(r) = self.place_root(base) {
                                    if self.resolve(ft).is_copy() {
                                        for (_, ev) in self.events.iter_mut().skip(mark) {
                                            if let Ev::Move(s) = ev {
                                                if *s == r {
                                                    *ev = Ev::Read(*s);
                                                }
                                            }
                                        }
                                    } else {
                                        self.events.push((self.stmt_idx, Ev::Move(r)));
                                    }
                                }
                                ft.clone()
                            }
                            None => {
                                self.err(line, col, format!("unknown field `{field}`"));
                                SemTy::Error
                            }
                        },
                        None => {
                            self.err(line, col, format!("unknown struct `{name}`"));
                            SemTy::Error
                        }
                    },
                    SemTy::Error => SemTy::Error,
                    _ => {
                        self.err(line, col, "field access on non-struct".into());
                        SemTy::Error
                    }
                }
            }
            Expr::Deref(inner) => {
                let it = self.check_expr(inner, None);
                match self.resolve(&it) {
                    SemTy::Ptr(t) => {
                        if self.in_unsafe == 0 {
                            self.err(line, col, "raw deref outside `unsafe`".into());
                        }
                        // アクセスされる指し先型のCopy性で判定する。
                        self.use_value(inner, &t);
                        (*t).clone()
                    }
                    SemTy::Error => SemTy::Error,
                    _ => {
                        self.err(line, col, "can only deref `ptr T`".into());
                        SemTy::Error
                    }
                }
            }
            Expr::Borrow { exclusive, expr } => self.check_borrow(line, col, *exclusive, expr),
            Expr::Propagate(inner) => {
                let it = self.check_expr(inner, None);
                match self.resolve(&it) {
                    SemTy::Generic(n, args) if n == "Result" && args.len() == 2 => {
                        let ety =
                            SemTy::Generic("Result".into(), vec![SemTy::Error, args[1].clone()]);
                        self.unify(&ety, &self.ret_ty.clone(), line, col);
                        args[0].clone()
                    }
                    SemTy::Error => SemTy::Error,
                    _ => {
                        self.err(line, col, "`?` needs `Result[T, E]`".into());
                        SemTy::Error
                    }
                }
            }
            Expr::Call { func, args } => {
                if let Expr::Ident(n) = &func.node {
                    if n == "print" {
                        for a in args {
                            let at = self.check_expr(a, None);
                            self.use_value(a, &at);
                        }
                        SemTy::Unit
                    } else if n == "Ok" || n == "Err" {
                        if args.len() != 1 {
                            self.err(line, col, format!("`{n}` takes 1 argument"));
                            return SemTy::Error;
                        }
                        let at = self.check_expr(&args[0], None);
                        self.use_value(&args[0], &at);
                        if n == "Ok" {
                            SemTy::Generic("Result".into(), vec![at, self.fresh_gen()])
                        } else {
                            SemTy::Generic("Result".into(), vec![self.fresh_gen(), at])
                        }
                    } else {
                        self.check_call(n, line, col, args)
                    }
                } else {
                    self.err(line, col, "cannot call this expression".into());
                    SemTy::Error
                }
            }
            Expr::Match { .. } | Expr::EnumStruct { .. } => {
                self.err(line, col, "enum/match: parsed; semantic checking lands in Phase A-2".into());
                SemTy::Error
            }
            Expr::StructLit { name, fields } => {
                let def = match self.structs.get(name).cloned() {
                    Some(d) => d,
                    None => {
                        self.err(line, col, format!("unknown struct `{name}`"));
                        Vec::new()
                    }
                };
                for (fname, fexpr) in fields {
                    match def.iter().find(|(f, _)| f == fname) {
                        Some((_, ft)) => {
                            let vt = self.check_expr(fexpr, Some(ft));
                            self.use_value(fexpr, &vt);
                            self.unify(&vt, ft, fexpr.line, fexpr.col);
                        }
                        None => {
                            self.err(line, col, format!("unknown field `{fname}`"));
                        }
                    }
                }
                for (fname, _) in &def {
                    if !fields.iter().any(|(f, _)| f == fname) {
                        self.err(line, col, format!("missing field `{fname}`"));
                    }
                }
                SemTy::Struct(name.clone())
            }
        };
        if let Some(exp) = expected {
            self.unify(&t, exp, line, col);
        }
        t
    }

    /// 借用式。holderはTemp。`let` 初期化時は呼び出し側でSlotに置換する。
    fn check_borrow(
        &mut self,
        line: usize,
        col: usize,
        exclusive: bool,
        inner: &Sp<Expr>,
    ) -> SemTy {
        let mark = self.events.len();
        let pt = self.place_ty(inner);
        // 内部検査で出た同一stmtのroot使用は形成時参照として格下げする。
        if let Some((root, _)) = &pt {
            for (_, ev) in self.events.iter_mut().skip(mark) {
                if let Ev::Read(s) | Ev::Move(s) = ev {
                    if *s == *root {
                        *ev = Ev::BaseRead(*s);
                    }
                }
            }
        }
        match pt {
            Some((root, it)) => {
                if exclusive && !self.slots.get(&root).is_some_and(|s| s.mutable) {
                    self.err(line, col, "cannot borrow immutable as `&mut`".into());
                }
                self.events.push((self.stmt_idx, Ev::BaseRead(root)));
                let lid = self.next_loan;
                self.next_loan += 1;
                self.events.push((
                    self.stmt_idx,
                    Ev::Borrow {
                        lid,
                        var: root,
                        excl: exclusive,
                        holder: Holder::Temp,
                    },
                ));
                SemTy::Ref {
                    exclusive,
                    inner: Box::new(it),
                }
            }
            None => {
                self.err(line, col, "cannot borrow this expression".into());
                SemTy::Error
            }
        }
    }

    fn check_call(&mut self, name: &str, line: usize, col: usize, args: &[Sp<Expr>]) -> SemTy {
        let sig = match self.fns.get(name).cloned() {
            Some(s) => s,
            None => {
                self.err(line, col, format!("unknown function `{name}`"));
                return SemTy::Error;
            }
        };
        if args.len() != sig.params.len() {
            self.err(
                line,
                col,
                format!(
                    "`{name}` takes {} args, got {}",
                    sig.params.len(),
                    args.len()
                ),
            );
            return SemTy::Error;
        }
        for (a, p) in args.iter().zip(sig.params.iter()) {
            let at = self.check_expr(a, Some(p));
            self.use_value(a, &at);
            self.unify(&at, p, a.line, a.col);
        }
        sig.ret
    }

    fn check_block(&mut self, b: &Block) -> SemTy {
        self.scopes.push(HashMap::new());
        let mut tail = SemTy::Unit;
        let n = b.stmts.len();
        for (i, s) in b.stmts.iter().enumerate() {
            self.stmt_idx += 1;
            self.stmt_pos.push((self.stmt_idx, s.line, s.col));
            tail = self.check_stmt(s, i + 1 == n);
        }
        self.scopes.pop();
        tail
    }

    /// is_tail: ブロック末尾か。末尾式はブロックの値になる。
    fn check_stmt(&mut self, s: &Sp<Stmt>, is_tail: bool) -> SemTy {
        let line = s.line;
        let col = s.col;
        match &s.node {
            Stmt::Let {
                mutable,
                name,
                ty,
                init,
            } => {
                let at = ty.as_ref().map(|t| self.from_ast_ty(t));
                let vt = self.check_expr(init, at.as_ref());
                if !matches!(init.node, Expr::Borrow { .. }) {
                    self.use_value(init, &vt);
                }
                let bound = at.unwrap_or(vt.clone());
                if ty.is_some() {
                    self.unify(&vt, &bound, line, col);
                }
                // 借用初期化のholderをこのslotに置換する (bindより先)。
                let is_borrow = matches!(init.node, Expr::Borrow { .. });
                if is_borrow {
                    self.retarget_borrow(self.next_slot);
                }
                self.bind_slot(name.clone(), bound, *mutable);
                SemTy::Unit
            }
            Stmt::Assign { target, value } => {
                let vt = self.check_expr(value, None);
                self.use_value(value, &vt);
                match self.place_ty(target) {
                    Some((v, tt)) => {
                        // 書込可否: 可変束縛 / 生ptr参照外し / &mut越し。
                        let slot_mut = self.slots.get(&v).is_some_and(|s| s.mutable);
                        let through_mut = self.slots.get(&v).is_some_and(|s| {
                            matches!(self.resolve(&s.ty), SemTy::Ref { exclusive: true, .. })
                        });
                        if !matches!(target.node, Expr::Deref(_)) && !slot_mut && !through_mut {
                            self.err(line, col, "cannot assign to immutable".into());
                        }
                        self.events.push((self.stmt_idx, Ev::Write(v)));
                        self.unify(&vt, &tt, line, col);
                    }
                    None => {
                        self.err(line, col, "bad assignment target".into());
                    }
                }
                SemTy::Unit
            }
            Stmt::Law(e) => {
                let t = self.check_expr(e, Some(&SemTy::Bool));
                self.use_value(e, &t);
                self.unify(&t, &SemTy::Bool, line, col);
                SemTy::Unit
            }
            Stmt::Unsafe(b) => {
                self.in_unsafe += 1;
                let t = self.check_block(b);
                self.in_unsafe -= 1;
                if !is_tail {
                    self.unify(&t, &SemTy::Unit, line, col);
                    SemTy::Unit
                } else {
                    t
                }
            }
            Stmt::ParBlock(b) => {
                let t = self.check_block(b);
                self.unify(&t, &SemTy::Unit, line, col);
                SemTy::Unit
            }
            Stmt::ParFor { var, range, body } => {
                self.check_for(var, range, body, line, col);
                SemTy::Unit
            }
            Stmt::If { cond, then, els } => {
                let ct = self.check_expr(cond, Some(&SemTy::Bool));
                self.use_value(cond, &ct);
                self.unify(&ct, &SemTy::Bool, line, col);
                let tt = self.check_block(then);
                let et = match els {
                    Some(b) => self.check_block(b),
                    None => SemTy::Unit,
                };
                if self.unify(&tt, &et, line, col) {
                    if is_tail {
                        tt
                    } else {
                        SemTy::Unit
                    }
                } else {
                    SemTy::Error
                }
            }
            Stmt::While { cond, body } => {
                let ct = self.check_expr(cond, Some(&SemTy::Bool));
                self.use_value(cond, &ct);
                self.unify(&ct, &SemTy::Bool, line, col);
                let bt = self.check_block(body);
                self.unify(&bt, &SemTy::Unit, line, col);
                SemTy::Unit
            }
            Stmt::For { var, range, body } => {
                self.check_for(var, range, body, line, col);
                SemTy::Unit
            }
            Stmt::Return(v) => {
                if let Some(e) = v {
                    if contains_borrow(e) {
                        self.err(line, col, "cannot return borrow of local".into());
                    }
                    let t = self.check_expr(e, Some(&self.ret_ty.clone()));
                    self.use_value(e, &t);
                    self.unify(&t, &self.ret_ty.clone(), line, col);
                } else {
                    self.unify(&SemTy::Unit, &self.ret_ty.clone(), line, col);
                }
                SemTy::Never
            }
            Stmt::Block(b) => {
                let t = self.check_block(b);
                if !is_tail {
                    self.unify(&t, &SemTy::Unit, line, col);
                    SemTy::Unit
                } else {
                    t
                }
            }
            Stmt::Expr(e) => {
                let t = self.check_expr(e, None);
                self.use_value(e, &t);
                if !is_tail && self.resolve(&t) != SemTy::Unit {
                    self.err(line, col, "unused value".into());
                }
                t
            }
        }
    }

    /// 直前のTemp借用イベントをSlot holderに置換する。
    fn retarget_borrow(&mut self, slot: SlotId) {
        if let Some((idx, ev)) = self.events.last_mut() {
            if *idx == self.stmt_idx {
                if let Ev::Borrow { holder, .. } = ev {
                    *holder = Holder::Slot(slot);
                }
            }
        }
    }

    /// 推論残 (InferInt) を i32 に確定させる (Copy判定を正しくするため)。
    fn resolve_default_int(&mut self, t: &SemTy) -> SemTy {
        let r = self.resolve(t);
        if matches!(r, SemTy::InferInt(_)) {
            SemTy::I32
        } else {
            r
        }
    }

    fn check_for(&mut self, var: &str, range: &Sp<Expr>, body: &Block, line: usize, col: usize) {
        let rt = self.check_expr(range, None);
        self.use_value(range, &rt);
        match self.resolve(&rt) {
            SemTy::Range(lo, hi) => {
                if !lo.is_int() || !hi.is_int() {
                    self.err(line, col, "range must be integer".into());
                }
                self.scopes.push(HashMap::new());
                // ループ変数の型を確定させてから束縛する。未解決 (InferInt) のままだと
                // Copy判定が誤り (InferInt は非Copy扱い) になり move誤検出が出る。
                let lo_t = self.resolve_default_int(&lo);
                self.bind_slot(var.into(), lo_t, false);
                let bt = self.check_block(body);
                self.unify(&bt, &SemTy::Unit, line, col);
                self.scopes.pop();
            }
            SemTy::Error => {
                self.scopes.push(HashMap::new());
                self.bind_slot(var.into(), SemTy::Error, false);
                let bt = self.check_block(body);
                self.unify(&bt, &SemTy::Unit, line, col);
                self.scopes.pop();
            }
            _ => {
                self.err(line, col, "for needs `lo..hi` range".into());
            }
        }
    }

    /// loan範囲の検証 (基本借用検査)。
    fn verify_loans(&mut self) {
        struct Loan {
            lid: usize,
            var: SlotId,
            excl: bool,
            start: usize,
            end: usize,
        }
        let mut loans: Vec<Loan> = Vec::new();
        for (i, (idx, ev)) in self.events.iter().enumerate() {
            if let Ev::Borrow {
                lid,
                var,
                excl,
                holder,
            } = ev
            {
                let mut end = *idx;
                if let Holder::Slot(h) = holder {
                    for (_, (j, e2)) in self.events.iter().enumerate().skip(i + 1) {
                        if *j <= *idx {
                            continue;
                        }
                        match e2 {
                            Ev::Read(s) | Ev::Move(s) | Ev::Bind(s) => {
                                if *s == *h {
                                    end = *j;
                                }
                            }
                            Ev::Borrow {
                                holder: Holder::Slot(s),
                                ..
                            } => {
                                if *s == *h {
                                    end = *j;
                                }
                            }
                            Ev::Write(s) => {
                                if *s == *h {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                loans.push(Loan {
                    lid: *lid,
                    var: *var,
                    excl: *excl,
                    start: *idx,
                    end,
                });
            }
        }
        for (idx, ev) in &self.events {
            let (v, is_write, is_excl, self_lid) = match ev {
                Ev::Read(_) | Ev::BaseRead(_) => continue,
                Ev::Write(s) | Ev::Move(s) => (*s, true, true, None),
                Ev::Borrow { lid, var, excl, .. } => (*var, true, *excl, Some(*lid)),
                Ev::Bind(_) => continue,
            };
            for loan in &loans {
                if loan.var != v || *idx < loan.start || *idx > loan.end {
                    continue;
                }
                if Some(loan.lid) == self_lid {
                    continue; // 自loanの生成イベント。
                }
                let conflict = if is_write {
                    if is_excl {
                        true
                    } else {
                        loan.excl
                    }
                } else {
                    loan.excl
                };
                if conflict {
                    let (l, c) = self.pos_of(*idx);
                    self.errors.push(CheckError {
                        line: l,
                        col: c,
                        msg: format!("borrow conflict on var#{v}"),
                    });
                    break;
                }
            }
        }
        // move後使用の検査 (逐次)。
        let mut moved: Vec<SlotId> = Vec::new();
        for (idx, ev) in &self.events {
            let (l, c) = self.pos_of(*idx);
            match ev {
                Ev::Move(s) => {
                    if !moved.contains(s) {
                        moved.push(*s);
                    }
                }
                Ev::Write(s) | Ev::Bind(s) => {
                    moved.retain(|m| m != s);
                }
                Ev::Read(s) | Ev::BaseRead(s) => {
                    if moved.contains(s) {
                        self.errors.push(CheckError {
                            line: l,
                            col: c,
                            msg: format!("use of moved var#{s}"),
                        });
                    }
                }
                Ev::Borrow { var: s, .. } => {
                    if moved.contains(s) {
                        self.errors.push(CheckError {
                            line: l,
                            col: c,
                            msg: format!("borrow of moved var#{s}"),
                        });
                    }
                }
            }
        }
    }

    fn default_ints(&mut self) {
        for id in std::mem::take(&mut self.int_vars) {
            if !self.subst.contains_key(&id) {
                self.subst.insert(id, SemTy::I32);
            }
        }
    }

    fn check_fn(&mut self, f: &crate::ast::FnDef) {
        let sig = self.fns.get(&f.name).cloned().unwrap();
        self.ret_ty = sig.ret.clone();
        self.scopes.push(HashMap::new());
        for (p, pt) in f.params.iter().zip(sig.params.iter()) {
            self.bind_slot(p.name.clone(), pt.clone(), false);
        }
        let tail = self.check_block(&f.body);
        self.unify(&tail, &sig.ret, 0, 0);
        self.scopes.pop();
        self.default_ints();
    }

    fn check_program(&mut self, items: &[Item]) {
        for it in items {
            if let Item::Struct(s) = it {
                let mut fields = Vec::new();
                for (n, t) in &s.fields {
                    fields.push((n.clone(), self.from_ast_ty(t)));
                }
                self.structs.insert(s.name.clone(), fields);
            }
        }
        for it in items {
            if let Item::Fn(f) = it {
                let params = f.params.iter().map(|p| self.from_ast_ty(&p.ty)).collect();
                // 戻り値省略は `()` と解釈する (hello.lang対応。要追認)。
                let ret = f
                    .ret
                    .as_ref()
                    .map(|t| self.from_ast_ty(t))
                    .unwrap_or(SemTy::Unit);
                self.fns.insert(
                    f.name.clone(),
                    FnSig {
                        params,
                        ret,
                    },
                );
            }
        }
        for it in items {
            if let Item::Fn(f) = it {
                self.check_fn(f);
            }
            // enum 宣言自体は Phase A-2 で検査する。ここでは存在だけ受理する。
            if let Item::Enum(e) = it {
                self.err(e.line, e.col, "enum declarations are parsed; semantic checking lands in Phase A-2".into());
            }
        }
        self.verify_loans();
    }
}

fn contains_borrow(e: &Sp<Expr>) -> bool {
    match &e.node {
        Expr::Borrow { .. } => true,
        Expr::Unary { expr, .. }
        | Expr::Deref(expr)
        | Expr::Propagate(expr)
        | Expr::Field { base: expr, .. } => contains_borrow(expr),
        Expr::Binary { lhs, rhs, .. } => contains_borrow(lhs) || contains_borrow(rhs),
        Expr::Call { func, args } => contains_borrow(func) || args.iter().any(contains_borrow),
        Expr::StructLit { fields, .. } => fields.iter().any(|(_, v)| contains_borrow(v)),
        Expr::Range { lo, hi } => contains_borrow(lo) || contains_borrow(hi),
        _ => false,
    }
}

/// プログラム全体を検査する。
pub fn check(items: &[Item]) -> Result<(), Vec<CheckError>> {
    let mut c = Checker::new();
    c.check_program(items);
    if c.errors.is_empty() {
        Ok(())
    } else {
        Err(c.errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn check_src(src: &str) -> Result<(), Vec<CheckError>> {
        check(&parse(lex(src).unwrap()).unwrap())
    }

    #[test]
    fn hello_ok() {
        assert!(check_src("fn main()\n    print(\"hi\")\n").is_ok());
    }

    #[test]
    fn result_infer_ok() {
        // Ok/Errの型推論: 戻り値注釈からE/Tが定まる。
        let src = "struct E\n    c: i32\nfn f(x: i32) -> Result[i32, E]\n    if x == 0\n        return Err(E { c: 1 })\n    Ok(x)\n";
        assert!(check_src(src).is_ok());
    }

    #[test]
    fn move_error() {
        let src = "struct P\n    x: i32\nfn f(p: P) -> i32\n    print(p)\n    p.x\n";
        assert!(check_src(src).is_err());
    }

    #[test]
    fn double_mut_borrow_immutable() {
        // 不変束縛を&mut借用しようとして弾かれる。
        let src = "fn f(x: i32)\n    let a = &mut x\n    let b = &mut x\n    print(a)\n    print(b)\n";
        assert!(check_src(src).is_err());
    }

    #[test]
    fn alias_mut_borrow() {
        let src = "fn f()\n    let mut x = 1\n    let a = &mut x\n    let b = &mut x\n    print(a)\n    print(b)\n";
        assert!(check_src(src).is_err());
    }

    #[test]
    fn sequential_borrows_ok() {
        let src = "struct P\n    x: i32\nfn g(p: &mut P)\n    print(p.x)\nfn f()\n    let mut pt = P { x: 1 }\n    g(&mut pt)\n    print(pt.x)\n";
        assert!(check_src(src).is_ok());
    }

    #[test]
    fn return_local_borrow() {
        let src = "fn f() -> &i32\n    let x = 1\n    return &x\n";
        assert!(check_src(src).is_err());
    }

    #[test]
    fn unsafe_deref_ok_and_outside_err() {
        let ok = "fn poke(p: ptr i32, v: i32)\n    unsafe\n        p^ = v\n";
        assert!(check_src(ok).is_ok());
        let ng = "fn poke(p: ptr i32, v: i32)\n    p^ = v\n";
        assert!(check_src(ng).is_err());
    }

    #[test]
    fn type_mismatch_and_arity() {
        assert!(check_src("fn f(x: i32)\n    print(x)\nfn g()\n    f(\"s\")\n").is_err());
        assert!(check_src("fn f(x: i32)\n    print(x)\nfn g()\n    f(1, 2)\n").is_err());
        assert!(check_src("fn f() -> i32\n    \"s\"\n").is_err());
    }

    #[test]
    fn law_bool_and_unknown_fn() {
        assert!(check_src("fn f(n: i32)\n    law n != 0\n    print(n)\n").is_ok());
        assert!(check_src("fn f(n: i32)\n    law n + 1\n    print(n)\n").is_err());
        assert!(check_src("fn f()\n    nosuch(1)\n").is_err());
    }
}
