//! Lang型検査・所有権・借用検査 (v0.1: 基本検査)。
//!
//! - 型: プリミティブ・構造体・参照・`ptr`・総称 (`[]`)。整数リテラル既定i32。
//! - 所有権: move意味論 (非Copy型)、Copy型は整数・浮動・bool・char・unit・共有参照・生ポインタ。
//! - 借用: 共有×複数または排他×1。loan範囲はholder最終使用までの基本解析。
//! - `unsafe` 外での生ポインタ参照外しを拒否。ローカル借用のreturnを拒否。
//! - 戻り値省略は `()` と解釈する (hello.lang対応。要追認)。

use crate::ast::*;
use std::collections::{HashMap, HashSet};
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
    /// ユーザ enum。Phase B: 型引数を持つ。
    /// move 型 (非Copy)。payload が Copy でも enum 値は移動する。
    Enum(String, Vec<SemTy>),
    /// enum 型パラメータ。宣言内の rigid な変数。具象型との単一化は不可。
    Param(String),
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

#[derive(Debug, Clone)]
struct EnumVariantSem {
    name: String,
    /// Tuple payload は (None, ty)、struct payload は (Some(field), ty)。
    fields: Vec<(Option<String>, SemTy)>,
}

#[derive(Debug, Clone)]
struct EnumDefSem {
    params: Vec<String>,
    variants: Vec<EnumVariantSem>,
}

/// `match` 対象の種別 (v0.2: enum / bool / 整数)。
#[derive(Debug, Clone)]
enum MatchOn {
    Enum(String),
    Bool,
    Int,
}

/// coverage 用 pattern キー。束縛は irrefutable なので Wild 扱い。
#[derive(Debug, Clone, Copy, PartialEq)]
enum PatKey {
    Wild,
    Variant(usize),
    Bool(bool),
    Int(i64),
}

/// 網羅・到達不能の追跡 (pattern coverage analysis)。
enum Coverage {
    Enum { seen: Vec<bool>, wild: bool },
    Bool { t: bool, f: bool, wild: bool },
    Int { seen: HashSet<i64>, wild: bool },
}

pub struct Checker {
    structs: HashMap<String, Vec<(String, SemTy)>>,
    enums: HashMap<String, EnumDefSem>,
    /// 型パラメータのスコープ (enum payload 解決中に設定)。
    ty_param_scope: Vec<String>,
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
            enums: HashMap::new(),
            ty_param_scope: Vec::new(),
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
            SemTy::Enum(n, args) => {
                SemTy::Enum(n.clone(), args.iter().map(|a| self.resolve(a)).collect())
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
            SemTy::Enum(_, args) => args.iter().any(|a| self.occurs(id, a)),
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
            // gen と int 変数の組は int 側に寄せる。int 既定・解決を int 側に
            // 集約するため (逆向きだと int 側の束縛が失われ、pin 時に辿れない)。
            (SemTy::InferGen(id), SemTy::InferInt(oid))
            | (SemTy::InferInt(oid), SemTy::InferGen(id)) => {
                let (id, oid) = (*id, *oid);
                if self.reaches(oid, id) {
                    return true;
                }
                self.bind(id, &SemTy::InferInt(oid), line, col);
                true
            }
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
            (SemTy::Enum(n1, a1), SemTy::Enum(n2, a2)) => {
                if n1 != n2 || a1.len() != a2.len() {
                    self.err(line, col, format!("type mismatch: {a:?} vs {b:?}"));
                    return false;
                }
                a1.iter()
                    .zip(a2.iter())
                    .all(|(x, y)| self.unify(x, y, line, col))
            }
            (SemTy::Param(p1), SemTy::Param(p2)) => {
                if p1 == p2 {
                    true
                } else {
                    self.err(line, col, format!("type mismatch: {a:?} vs {b:?}"));
                    false
                }
            }
            (SemTy::Param(p), t) | (t, SemTy::Param(p)) => {
                self.err(
                    line,
                    col,
                    format!("type parameter `{p}` does not match {t:?}"),
                );
                false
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

    /// 型パラメータ置換 ([(T, 実際型)] を適用)。定義表の `Param` を具体化する。
    /// ir.rs の lowering も使う。
    pub fn subst_ty_params(ty: &SemTy, map: &[(String, SemTy)]) -> SemTy {
        match ty {
            SemTy::Param(n) => map
                .iter()
                .find(|(k, _)| k == n)
                .map(|(_, t)| t.clone())
                .unwrap_or_else(|| ty.clone()),
            SemTy::Ref { exclusive, inner } => SemTy::Ref {
                exclusive: *exclusive,
                inner: Box::new(Self::subst_ty_params(inner, map)),
            },
            SemTy::Ptr(inner) => SemTy::Ptr(Box::new(Self::subst_ty_params(inner, map))),
            SemTy::Generic(n, args) => SemTy::Generic(
                n.clone(),
                args.iter().map(|a| Self::subst_ty_params(a, map)).collect(),
            ),
            SemTy::Range(a, b) => SemTy::Range(
                Box::new(Self::subst_ty_params(a, map)),
                Box::new(Self::subst_ty_params(b, map)),
            ),
            SemTy::Enum(n, args) => SemTy::Enum(
                n.clone(),
                args.iter().map(|a| Self::subst_ty_params(a, map)).collect(),
            ),
            _ => ty.clone(),
        }
    }

    /// 型が enum `name` 自体に言及するか (直接再帰の検出用)。
    /// 参照越し (`&List`) も再帰とみなす (Phase A の規則。`Box` は将来)。
    fn ty_mentions_enum(t: &SemTy, name: &str) -> bool {
        match t {
            SemTy::Enum(n, args) => {
                n == name || args.iter().any(|a| Self::ty_mentions_enum(a, name))
            }
            SemTy::Ref { inner, .. } | SemTy::Ptr(inner) => Self::ty_mentions_enum(inner, name),
            SemTy::Generic(_, args) => args.iter().any(|a| Self::ty_mentions_enum(a, name)),
            SemTy::Range(a, b) => {
                Self::ty_mentions_enum(a, name) || Self::ty_mentions_enum(b, name)
            }
            _ => false,
        }
    }

    /// enum の variant を名前で引く。
    fn enum_variant(&self, ename: &str, vname: &str) -> Option<(usize, EnumVariantSem)> {
        self.enums.get(ename).and_then(|d| {
            d.variants
                .iter()
                .position(|v| v.name == vname)
                .and_then(|i| Some((i, d.variants.get(i)?.clone())))
        })
    }

    /// enum 構築・match 時の型引数を決める。expected が同 enum の具体型なら
    /// それを使い、否则 fresh な推論変数で埋める (値からの推論用)。
    fn enum_type_args(&mut self, ename: &str, expected: Option<&SemTy>) -> Vec<SemTy> {
        let arity = self.enums.get(ename).map(|d| d.params.len()).unwrap_or(0);
        if arity == 0 {
            return Vec::new();
        }
        if let Some(e) = expected {
            if let SemTy::Enum(n, args) = self.resolve(e) {
                if n == ename && args.len() == arity {
                    return args;
                }
            }
        }
        (0..arity).map(|_| self.fresh_gen()).collect()
    }

    /// 型引数を確定させる。値から定まるものは使い、定まらない整数は i32 既定、
    /// 本当に不明なものは注釈要求 error (v0.2 の正直な制限)。
    /// 戻り値: 確定した引数列。error 時は空で呼び出し側が型を Error にする。
    fn pin_enum_args(
        &mut self,
        ename: &str,
        args: Vec<SemTy>,
        line: usize,
        col: usize,
    ) -> Option<Vec<SemTy>> {
        let mut out = Vec::new();
        for (i, a) in args.iter().enumerate() {
            match self.resolve(a) {
                SemTy::InferInt(_) => out.push(SemTy::I32),
                SemTy::InferGen(_) => {
                    self.err(
                        line,
                        col,
                        format!(
                            "cannot infer type argument {} of `{ename}`; add a type annotation",
                            i
                        ),
                    );
                    return None;
                }
                SemTy::Param(p) => {
                    self.err(
                        line,
                        col,
                        format!("unresolved type parameter `{p}` for `{ename}`"),
                    );
                    return None;
                }
                t => out.push(t),
            }
        }
        Some(out)
    }

    /// 構築・match 用の置換表を作り、引数を確定させる。
    /// 戻り値 None = error 済み (呼び出し側は Error 型で継続する)。
    fn enum_subst_map(
        &mut self,
        ename: &str,
        expected: Option<&SemTy>,
        line: usize,
        col: usize,
    ) -> Option<Vec<(String, SemTy)>> {
        let params = self.enums.get(ename).map(|d| d.params.clone()).unwrap_or_default();
        let args = self.enum_type_args(ename, expected);
        let pinned = self.pin_enum_args(ename, args, line, col)?;
        Some(params.into_iter().zip(pinned.into_iter()).collect())
    }

    /// 型が言及する enum 名を集める (相互再帰検出用)。
    fn mentioned_enums(t: &SemTy, out: &mut Vec<String>) {
        match t {
            SemTy::Enum(n, args) => {
                if !out.contains(n) {
                    out.push(n.clone());
                }
                for a in args {
                    Self::mentioned_enums(a, out);
                }
            }
            SemTy::Ref { inner, .. } | SemTy::Ptr(inner) => Self::mentioned_enums(inner, out),
            SemTy::Generic(_, args) => {
                for a in args {
                    Self::mentioned_enums(a, out);
                }
            }
            SemTy::Range(a, b) => {
                Self::mentioned_enums(a, out);
                Self::mentioned_enums(b, out);
            }
            _ => {}
        }
    }

    /// enum 依存グラフの循環検出。A↔B のような相互再帰は有限サイズに
    /// ならないため error (直接再帰は登録時に拒否済み)。
    fn check_enum_cycles(&mut self, items: &[Item]) {
        fn reaches(
            enums: &HashMap<String, EnumDefSem>,
            cur: &str,
            target: &str,
            seen: &mut Vec<String>,
        ) -> bool {
            if cur == target {
                return true;
            }
            if seen.contains(&cur.to_string()) {
                return false;
            }
            seen.push(cur.to_string());
            match enums.get(cur) {
                Some(def) => {
                    let mut ds = Vec::new();
                    for v in &def.variants {
                        for (_, pt) in &v.fields {
                            Checker::mentioned_enums(pt, &mut ds);
                        }
                    }
                    ds.iter().any(|d| reaches(enums, d, target, seen))
                }
                None => false,
            }
        }
        for it in items {
            if let Item::Enum(e) = it {
                let mut ds = Vec::new();
                if let Some(def) = self.enums.get(&e.name) {
                    for v in &def.variants {
                        for (_, pt) in &v.fields {
                            Self::mentioned_enums(pt, &mut ds);
                        }
                    }
                }
                // 自分に戻ってくる依存があれば循環。
                // 直接自己言及 (d == 自分) は登録時に報告済みのため除外する。
                let cyclic = ds
                    .iter()
                    .filter(|d| *d != &e.name)
                    .any(|d| reaches(&self.enums, d, &e.name, &mut Vec::new()));
                if cyclic {
                    self.err(
                        e.line,
                        e.col,
                        format!(
                            "recursive enum cycle involving `{}` needs indirection (`Box`, later)",
                            e.name
                        ),
                    );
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
                    } else if self.enums.contains_key(n) {
                        let arity =
                            self.enums.get(n).map(|d| d.params.len()).unwrap_or(0);
                        if arity == 0 {
                            SemTy::Enum(n.clone(), Vec::new())
                        } else {
                            self.err(
                                t.line,
                                t.col,
                                format!(
                                    "enum `{n}` expects {arity} type arguments; use `{n}[...]`"
                                ),
                            );
                            SemTy::Error
                        }
                    } else if self.ty_param_scope.contains(n) {
                        SemTy::Param(n.clone())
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
                // enum の総称使用 (`Option[i32]`)。arity を検査する。
                if self.enums.contains_key(n) {
                    let arity = self.enums.get(n).map(|d| d.params.len()).unwrap_or(0);
                    if args.len() != arity {
                        self.err(
                            t.line,
                            t.col,
                            format!(
                                "enum `{n}` expects {arity} type arguments, got {}",
                                args.len()
                            ),
                        );
                        return SemTy::Error;
                    }
                    SemTy::Enum(
                        n.clone(),
                        args.iter().map(|a| self.from_ast_ty(a)).collect(),
                    )
                } else {
                    SemTy::Generic(n.clone(), args.iter().map(|a| self.from_ast_ty(a)).collect())
                }
            }
        }
    }

    /// `E.V` / `E.V(..)` / `E.V {..}` (E が enum 名で同名変数束縛がない) か。
    fn is_enum_cons(&self, e: &Sp<Expr>) -> bool {
        match &e.node {
            Expr::EnumStruct { .. } => true,
            Expr::Field { base, .. } => {
                matches!(&base.node, Expr::Ident(n) if self.enums.contains_key(n) && self.lookup(n).is_none())
            }
            Expr::Call { func, .. } => match &func.node {
                Expr::Field { base, .. } => {
                    matches!(&base.node, Expr::Ident(n) if self.enums.contains_key(n) && self.lookup(n).is_none())
                }
                _ => false,
            },
            _ => false,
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
        // enum 構築 (`E.V` / `E.V(..)` / `E.V {..}`) は place ではない。
        // (`E.V` の Field をたどると型名 `E` を変数と誤認する)
        if self.is_enum_cons(e) {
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

    /// coverage に arm を記録する。到達不能なら error。
    fn mark_cover(&mut self, cov: &mut Coverage, key: PatKey, line: usize, col: usize) {
        let dup = match (cov, key) {
            (Coverage::Enum { seen, wild }, PatKey::Variant(i)) => {
                if *wild || seen[i] {
                    true
                } else {
                    seen[i] = true;
                    false
                }
            }
            (Coverage::Bool { t, f, wild }, PatKey::Bool(b)) => {
                let s = if b { t } else { f };
                if *wild || *s {
                    true
                } else {
                    *s = true;
                    false
                }
            }
            (Coverage::Int { seen, wild }, PatKey::Int(v)) => {
                if *wild || seen.contains(&v) {
                    true
                } else {
                    seen.insert(v);
                    false
                }
            }
            (c, PatKey::Wild) => {
                let w = match c {
                    Coverage::Enum { wild, .. }
                    | Coverage::Bool { wild, .. }
                    | Coverage::Int { wild, .. } => wild,
                };
                if *w {
                    true
                } else {
                    *w = true;
                    false
                }
            }
            // 型とキーの不一致は check_pattern 側で error 済み。coverage は進めない。
            _ => return,
        };
        if dup {
            self.err(line, col, "unreachable match arm".into());
        }
    }

    /// pattern を期待型に対して検査し、束縛を現在のスコープに入れる。
    /// `borrowed` が真 (match &x) の場合、非Copy payload の束縛は拒否する
    /// (借用内容の move-out 防止)。
    fn check_pattern(
        &mut self,
        pat: &Sp<Pattern>,
        expected: &SemTy,
        on: Option<&MatchOn>,
        borrowed: bool,
        map: &[(String, SemTy)],
    ) -> PatKey {
        let line = pat.line;
        let col = pat.col;
        match &pat.node {
            Pattern::Wild => PatKey::Wild,
            Pattern::Bool(b) => {
                if matches!(on, Some(_)) && !matches!(on, Some(MatchOn::Bool)) {
                    self.err(line, col, "bool pattern for non-bool".into());
                }
                PatKey::Bool(*b)
            }
            Pattern::Int(v) => {
                if matches!(on, Some(_)) && !matches!(on, Some(MatchOn::Int)) {
                    self.err(line, col, "integer pattern for non-integer".into());
                }
                PatKey::Int(*v)
            }
            Pattern::Name(n) => {
                // 期待型が enum で unit variant なら variant 参照、否则束縛。
                if let Some(MatchOn::Enum(e)) = on {
                    if let Some((i, v)) = self.enum_variant(e, n) {
                        if !v.fields.is_empty() {
                            self.err(
                                line,
                                col,
                                format!("variant `{e}.{n}` takes arguments"),
                            );
                            return PatKey::Wild;
                        }
                        return PatKey::Variant(i);
                    }
                }
                let r = self.resolve(expected);
                if borrowed && !(r.is_copy() || r.is_int() || r.is_float()) {
                    self.err(line, col, "cannot bind non-Copy payload through borrow".into());
                }
                self.bind_slot(n.clone(), expected.clone(), false);
                PatKey::Wild
            }
            Pattern::Variant { name, sub } => {
                let (e, idx, fields) = match on {
                    Some(MatchOn::Enum(e)) => match self.enum_variant(e, name) {
                        Some((i, v)) => (e.clone(), i, v.fields),
                        None => {
                            self.err(line, col, format!("unknown variant `{e}.{name}`"));
                            return PatKey::Wild;
                        }
                    },
                    Some(_) => {
                        self.err(line, col, "variant pattern for non-enum".into());
                        return PatKey::Wild;
                    }
                    None => {
                        // 回復系: 中身だけ検査する。
                        for s in sub {
                            self.check_pattern(s, &SemTy::Error, None, borrowed, map);
                        }
                        return PatKey::Wild;
                    }
                };
                let is_unit = fields.is_empty();
                let is_tuple = !is_unit && fields.iter().all(|(n, _)| n.is_none());
                if is_unit {
                    if !sub.is_empty() {
                        self.err(line, col, format!("unit variant `{e}.{name}` takes no sub-patterns"));
                    }
                } else if is_tuple {
                    if sub.len() != fields.len() {
                        self.err(
                            line,
                            col,
                            format!(
                                "variant `{e}.{name}` takes {} sub-patterns, got {}",
                                fields.len(),
                                sub.len()
                            ),
                        );
                    }
                    for (s, (_, t)) in sub.iter().zip(fields.iter()) {
                        let st = Self::subst_ty_params(t, map);
                        self.check_pattern(s, &st, on, borrowed, map);
                    }
                } else {
                    self.err(line, col, format!("use `{name} {{ ... }}` form for struct variant"));
                }
                PatKey::Variant(idx)
            }
            Pattern::StructVariant { name, fields } => {
                let (e, idx, decl) = match on {
                    Some(MatchOn::Enum(e)) => match self.enum_variant(e, name) {
                        Some((i, v)) => {
                            if v.fields.is_empty()
                                || !v.fields.iter().all(|(n, _)| n.is_some())
                            {
                                self.err(
                                    line,
                                    col,
                                    format!("variant `{e}.{name}` is not a struct variant"),
                                );
                                return PatKey::Wild;
                            }
                            (e.clone(), i, v.fields)
                        }
                        None => {
                            self.err(line, col, format!("unknown variant `{e}.{name}`"));
                            return PatKey::Wild;
                        }
                    },
                    Some(_) => {
                        self.err(line, col, "variant pattern for non-enum".into());
                        return PatKey::Wild;
                    }
                    None => {
                        for (_, s) in fields {
                            self.check_pattern(s, &SemTy::Error, None, borrowed, map);
                        }
                        return PatKey::Wild;
                    }
                };
                // struct-variant pattern は全フィールド必須 (構築と同じ規則)。
                let mut seen_names: Vec<String> = Vec::new();
                for (fname, sub) in fields {
                    if seen_names.contains(fname) {
                        self.err(line, col, format!("duplicate field `{fname}` in pattern"));
                        continue;
                    }
                    seen_names.push(fname.clone());
                    match decl.iter().find(|(n, _)| n.as_ref() == Some(fname)) {
                        Some((_, ft)) => {
                            let st = Self::subst_ty_params(ft, map);
                            self.check_pattern(sub, &st, on, borrowed, map);
                        }
                        None => {
                            self.err(line, col, format!("unknown field `{fname}`"));
                        }
                    }
                }
                for (dname, _) in decl.iter().filter_map(|(n, t)| n.as_ref().map(|x| (x, t))) {
                    if !seen_names.contains(dname) {
                        self.err(line, col, format!("missing field `{dname}` in pattern"));
                    }
                }
                let _ = e;
                PatKey::Variant(idx)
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
                // `E.V` (E が enum 名で同名変数束縛がない) は unit variant の構築。
                // 変数名前空間を優先し、同名変数がある場合は field access 扱いにする。
                if let Expr::Ident(ename) = &base.node {
                    if self.enums.contains_key(ename) && self.lookup(ename).is_none() {
                        let t = match self.enum_variant(ename, field) {
                            Some((_, v)) if v.fields.is_empty() => {
                                match self.enum_subst_map(ename, expected, line, col) {
                                    Some(map) => {
                                        let args = map.iter().map(|(_, t)| t.clone()).collect();
                                        SemTy::Enum(ename.clone(), args)
                                    }
                                    None => SemTy::Error,
                                }
                            }
                            Some(_) => {
                                self.err(
                                    line,
                                    col,
                                    format!("variant `{ename}.{field}` takes arguments"),
                                );
                                SemTy::Error
                            }
                            None => {
                                self.err(
                                    line,
                                    col,
                                    format!("unknown variant `{ename}.{field}`"),
                                );
                                SemTy::Error
                            }
                        };
                        if let Some(exp) = expected {
                            self.unify(&t, exp, line, col);
                        }
                        return t;
                    }
                }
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
                } else if let Expr::Field { base, field } = &func.node {
                    // `E.V(args)` (E が enum 名で同名変数束縛がない) は tuple variant の構築。
                    if let Expr::Ident(ename) = &base.node {
                        if self.enums.contains_key(ename) && self.lookup(ename).is_none() {
                            let en = ename.clone();
                            let vn = field.clone();
                            match self.enum_variant(&en, &vn) {
                                Some((_, v)) => {
                                    let is_unit = v.fields.is_empty();
                                    let is_tuple =
                                        !is_unit && v.fields.iter().all(|(n, _)| n.is_none());
                                    if is_unit {
                                        self.err(
                                            line,
                                            col,
                                            format!(
                                                "unit variant `{en}.{vn}` takes no arguments; use `{en}.{vn}`"
                                            ),
                                        );
                                        SemTy::Error
                                    } else if !is_tuple {
                                        self.err(
                                            line,
                                            col,
                                            format!(
                                                "struct variant `{en}.{vn}` needs `{{ ... }}`; use `{en}.{vn} {{ ... }}`"
                                            ),
                                        );
                                        SemTy::Error
                                    } else {
                                        // expected が具体的ならそれを使い、
                                        // 否则 fresh 変数で値から推論する (2段階)。
                                        let arity = self
                                            .enums
                                            .get(&en)
                                            .map(|d| d.params.len())
                                            .unwrap_or(0);
                                        let (map, inferred) = match expected {
                                            Some(SemTy::Enum(n, eargs))
                                                if n == &en && eargs.len() == arity =>
                                            {
                                                let m = self
                                                    .enums
                                                    .get(&en)
                                                    .map(|d| {
                                                        d.params
                                                            .clone()
                                                            .into_iter()
                                                            .zip(eargs.iter().cloned())
                                                            .collect()
                                                    })
                                                    .unwrap_or_default();
                                                (m, false)
                                            }
                                            _ => {
                                                let eparams = self
                                                    .enums
                                                    .get(&en)
                                                    .map(|d| d.params.clone())
                                                    .unwrap_or_default();
                                                let m: Vec<(String, SemTy)> = eparams
                                                    .into_iter()
                                                    .map(|p| (p, self.fresh_gen()))
                                                    .collect();
                                                (m, true)
                                            }
                                        };
                                        let pts: Vec<SemTy> = v
                                            .fields
                                            .iter()
                                            .map(|(_, t)| Self::subst_ty_params(t, &map))
                                            .collect();
                                        if args.len() != pts.len() {
                                            self.err(
                                                line,
                                                col,
                                                format!(
                                                    "variant `{en}.{vn}` takes {} arguments, got {}",
                                                    pts.len(),
                                                    args.len()
                                                ),
                                            );
                                        }
                                        for (a, pt) in args.iter().zip(pts.iter()) {
                                            // expected を付けずに検査し、payload 型→値型の
                                            // 順で単一化する。逆順だと値のリテラル型変数が
                                            // fresh 変数に束縛され、pin 時に具体化できない。
                                            // (具体型同士・注釈ありの場合も結果は同じ)
                                            let at = self.check_expr(a, None);
                                            self.use_value(a, &at);
                                            self.unify(pt, &at, a.line, a.col);
                                        }
                                        // 推論した型引数を確定させる (整数既定・不明は注釈要求)。
                                        let eargs = if inferred {
                                            match self.pin_enum_args(
                                                &en,
                                                map.into_iter().map(|(_, t)| t).collect(),
                                                line,
                                                col,
                                            ) {
                                                Some(p) => p,
                                                None => return SemTy::Error,
                                            }
                                        } else {
                                            map.into_iter().map(|(_, t)| t).collect()
                                        };
                                        SemTy::Enum(en, eargs)
                                    }
                                }
                                None => {
                                    self.err(
                                        line,
                                        col,
                                        format!("unknown variant `{en}.{vn}`"),
                                    );
                                    SemTy::Error
                                }
                            }
                        } else {
                            self.err(line, col, "cannot call this expression".into());
                            SemTy::Error
                        }
                    } else {
                        self.err(line, col, "cannot call this expression".into());
                        SemTy::Error
                    }
                } else {
                    self.err(line, col, "cannot call this expression".into());
                    SemTy::Error
                }
            }
            Expr::Match { scrutinee, arms } => {
                let st = self.check_expr(scrutinee, None);
                let rst = self.resolve(&st);
                // `match x` は x を消費する (Copy なら Read)。Borrow は移動ではない。
                self.use_value(scrutinee, &st);
                // 参照越しは自動でたどる (`match &x`)。借用越しの束縛は move-out しない。
                let (match_ty, borrowed) = match &rst {
                    SemTy::Ref { inner, .. } => (self.resolve(inner), true),
                    other => (other.clone(), false),
                };
                // generic enum の pattern payload は具体化して使う。
                let mut pmap: Vec<(String, SemTy)> = Vec::new();
                let on: Option<MatchOn> = match &match_ty {
                    SemTy::Enum(n, args) => {
                        match self.enums.get(n).cloned() {
                            Some(def) => {
                                if args.len() != def.params.len() {
                                    self.err(
                                        line,
                                        col,
                                        format!("enum `{n}` arity mismatch (checker bug)"),
                                    );
                                    None
                                } else {
                                    match self.pin_enum_args(n, args.clone(), line, col) {
                                        Some(pinned) => {
                                            pmap = def
                                                .params
                                                .iter()
                                                .cloned()
                                                .zip(pinned.into_iter())
                                                .collect();
                                            Some(MatchOn::Enum(n.clone()))
                                        }
                                        None => None,
                                    }
                                }
                            }
                            None => {
                                self.err(line, col, format!("unknown enum `{n}`"));
                                None
                            }
                        }
                    }
                    SemTy::Bool => Some(MatchOn::Bool),
                    t if t.is_int() => Some(MatchOn::Int),
                    SemTy::Error => None,
                    _ => {
                        self.err(line, col, format!("cannot match on {rst:?}"));
                        None
                    }
                };
                let errs_before = self.errors.len();
                let mut cov = on.as_ref().map(|o| match o {
                    MatchOn::Enum(n) => Coverage::Enum {
                        seen: vec![
                            false;
                            self.enums.get(n).map_or(0, |d| d.variants.len())
                        ],
                        wild: false,
                    },
                    MatchOn::Bool => Coverage::Bool {
                        t: false,
                        f: false,
                        wild: false,
                    },
                    MatchOn::Int => Coverage::Int {
                        seen: HashSet::new(),
                        wild: false,
                    },
                });
                let mut result_ty: Option<SemTy> = None;
                for arm in arms.iter() {
                    // arm 単位スコープ (非リーク)。check_block が内側スコープを作る。
                    self.scopes.push(HashMap::new());
                    let eb = self.errors.len();
                    let key = self.check_pattern(&arm.pat, &match_ty, on.as_ref(), borrowed, &pmap);
                    if self.errors.len() == eb {
                        if let Some(c) = cov.as_mut() {
                            self.mark_cover(c, key, arm.pat.line, arm.pat.col);
                        }
                    }
                    // 到達不能 arm の本体も検査する (型エラーを見逃さない)。
                    let bt = self.check_block(&arm.body);
                    self.scopes.pop();
                    match &result_ty {
                        None => result_ty = Some(bt),
                        Some(rt) => {
                            self.unify(&bt, &rt.clone(), arm.pat.line, arm.pat.col);
                        }
                    }
                }
                // 網羅検査 (新規 error が無ければ)。
                if self.errors.len() == errs_before {
                    if let (Some(c), Some(o)) = (cov.as_ref(), on.as_ref()) {
                        match (c, o) {
                            (Coverage::Enum { seen, wild }, MatchOn::Enum(n)) => {
                                if !wild {
                                    let missing: Vec<String> = self
                                        .enums
                                        .get(n)
                                        .map_or(Vec::new(), |def| {
                                            def.variants
                                                .iter()
                                                .zip(seen.iter())
                                                .filter(|(_, s)| !**s)
                                                .map(|(v, _)| v.name.clone())
                                                .collect()
                                        });
                                    if !missing.is_empty() {
                                        self.err(
                                            line,
                                            col,
                                            format!(
                                                "non-exhaustive match, missing: {}",
                                                missing.join(", ")
                                            ),
                                        );
                                    }
                                }
                            }
                            (Coverage::Bool { t, f, wild }, _) => {
                                if !wild && (!t || !f) {
                                    self.err(line, col, "non-exhaustive match on bool".into());
                                }
                            }
                            (Coverage::Int { wild, .. }, _) => {
                                if !wild {
                                    self.err(
                                        line,
                                        col,
                                        "non-exhaustive match on integer (needs `_`)".into(),
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                }
                result_ty.unwrap_or(SemTy::Error)
            }
            Expr::EnumStruct {
                enum_name,
                variant,
                fields,
            } => {
                let en = enum_name.clone();
                let vn = variant.clone();
                // 宣言フィールド (struct payload のみ有効)。
                // expected が具体的ならそれを使い、否则 fresh 変数で推論する。
                let mut decl: Vec<(String, SemTy)> = Vec::new();
                let mut shape_ok = true;
                let mut emap: Vec<(String, SemTy)> = Vec::new();
                let mut inferred = false;
                match self.enum_variant(&en, &vn) {
                    Some((_, v)) => {
                        if v.fields.iter().all(|(n, _)| n.is_some()) && !v.fields.is_empty() {
                            let arity = self
                                .enums
                                .get(&en)
                                .map(|d| d.params.len())
                                .unwrap_or(0);
                            match expected {
                                Some(SemTy::Enum(n, eargs))
                                    if n == &en && eargs.len() == arity =>
                                {
                                    emap = self
                                        .enums
                                        .get(&en)
                                        .map(|d| {
                                            d.params
                                                .clone()
                                                .into_iter()
                                                .zip(eargs.iter().cloned())
                                                .collect()
                                        })
                                        .unwrap_or_default();
                                }
                                _ => {
                                    let eparams = self
                                        .enums
                                        .get(&en)
                                        .map(|d| d.params.clone())
                                        .unwrap_or_default();
                                    emap = eparams
                                        .into_iter()
                                        .map(|p| (p, self.fresh_gen()))
                                        .collect();
                                    inferred = true;
                                }
                            }
                            decl = v
                                .fields
                                .iter()
                                .map(|(n, t)| {
                                    (
                                        n.clone().unwrap(),
                                        Self::subst_ty_params(t, &emap),
                                    )
                                })
                                .collect();
                        } else {
                            self.err(
                                line,
                                col,
                                format!("variant `{en}.{vn}` is not a struct variant"),
                            );
                            shape_ok = false;
                        }
                    }
                    None => {
                        if self.enums.contains_key(&en) {
                            self.err(line, col, format!("unknown variant `{en}.{vn}`"));
                        } else {
                            self.err(line, col, format!("unknown enum `{en}`"));
                        }
                        shape_ok = false;
                    }
                }
                if shape_ok {
                    for (fname, fexpr) in fields {
                        match decl.iter().find(|(f, _)| f == fname) {
                            Some((_, ft)) => {
                                // Call 側と同じく payload 型→値型の順で単一化する。
                                let vt = self.check_expr(fexpr, None);
                                self.use_value(fexpr, &vt);
                                self.unify(ft, &vt, fexpr.line, fexpr.col);
                            }
                            None => {
                                self.err(line, col, format!("unknown field `{fname}`"));
                            }
                        }
                    }
                    for (fname, _) in &decl {
                        if !fields.iter().any(|(f, _)| f == fname) {
                            self.err(line, col, format!("missing field `{fname}`"));
                        }
                    }
                }
                if shape_ok {
                    // 推論した型引数を確定させる (整数既定・不明は注釈要求)。
                    let eargs = if inferred {
                        match self.pin_enum_args(
                            &en,
                            emap.into_iter().map(|(_, t)| t).collect(),
                            line,
                            col,
                        ) {
                            Some(p) => p,
                            None => return SemTy::Error,
                        }
                    } else {
                        emap.into_iter().map(|(_, t)| t).collect()
                    };
                    SemTy::Enum(en, eargs)
                } else {
                    SemTy::Error
                }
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
        // enum 名を先に集める (前方参照のため)。
        for it in items {
            if let Item::Enum(e) = it {
                if self.enums.contains_key(&e.name) || self.structs.contains_key(&e.name) {
                    self.err(e.line, e.col, format!("duplicate type name `{}`", e.name));
                } else {
                    self.enums.insert(
                        e.name.clone(),
                        EnumDefSem {
                            params: e.type_params.clone(),
                            variants: Vec::new(),
                        },
                    );
                }
            }
        }
        // enum payload を解決する (struct 解決の後なので struct 参照可)。
        // 空 variants が未処理の印 (parser が空 enum を拒否するため)。
        // 解決中は型パラメータをスコープに入れる (`T` → `Param(T)`)。
        for it in items {
            if let Item::Enum(e) = it {
                let pending = self
                    .enums
                    .get(&e.name)
                    .is_some_and(|d| d.variants.is_empty());
                if !pending {
                    continue;
                }
                let saved_scope = std::mem::take(&mut self.ty_param_scope);
                self.ty_param_scope = e.type_params.clone();
                let mut vs = Vec::new();
                for v in &e.variants {
                    let mut fs = Vec::new();
                    match &v.payload {
                        VariantPayload::Unit => {}
                        VariantPayload::Tuple(tys) => {
                            for t in tys {
                                fs.push((None, self.from_ast_ty(t)));
                            }
                        }
                        VariantPayload::Struct(flds) => {
                            for (n, t) in flds {
                                fs.push((Some(n.clone()), self.from_ast_ty(t)));
                            }
                        }
                    }
                    for (_, pt) in &fs {
                        if Self::ty_mentions_enum(pt, &e.name) {
                            self.err(
                                e.line,
                                e.col,
                                format!(
                                    "recursive enum `{}` needs indirection (`Box`, later)",
                                    e.name
                                ),
                            );
                            break;
                        }
                    }
                    vs.push(EnumVariantSem {
                        name: v.name.clone(),
                        fields: fs,
                    });
                }
                self.ty_param_scope = saved_scope;
                let params = e.type_params.clone();
                self.enums.insert(
                    e.name.clone(),
                    EnumDefSem {
                        params,
                        variants: vs,
                    },
                );
            }
        }
        // enum 依存の循環検出 (相互再帰は有限サイズにならない)。
        self.check_enum_cycles(items);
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

    const SHAPE: &str = "enum Shape\n    Point\n    Circle(f64)\n    Rect { w: f64, h: f64 }\n";

    #[test]
    fn enum_construction_ok() {
        let src = "enum Shape\n    Point\n    Circle(f64)\n    Rect { w: f64, h: f64 }\nfn area(s: Shape) -> f64\n    match s {\n        Point => 0\n        Circle(r) => r\n        Rect { w, h } => w\n    }\nfn main()\n    let c = Shape.Circle(1.0)\n    let p = Shape.Point\n    let r = Shape.Rect { w: 1.0, h: 2.0 }\n    print(area(c))\n    print(area(p))\n    print(area(r))\n";
        assert!(check_src(src).is_ok());
    }

    #[test]
    fn enum_bad_construction() {
        // arity 不一致。
        assert!(check_src("enum E\n    A(i32)\nfn main()\n    let x = E.A(1, 2)\n    print(x)\n").is_err());
        // 未知 variant。
        assert!(check_src("enum E\n    A\nfn main()\n    let x = E.Nope\n    print(x)\n").is_err());
        // tuple variant を引数なしで参照。
        assert!(check_src("enum E\n    A(i32)\nfn main()\n    let x = E.A\n    print(x)\n").is_err());
        // unit variant に引数。
        assert!(check_src("enum E\n    A\nfn main()\n    let x = E.A(1)\n    print(x)\n").is_err());
        // struct variant のフィールド不足。
        assert!(check_src("enum E\n    R { w: f64, h: f64 }\nfn main()\n    let x = E.R { w: 1.0 }\n    print(x)\n").is_err());
        // struct variant を tuple 形式で構築。
        assert!(check_src("enum E\n    R { w: f64 }\nfn main()\n    let x = E.R(1.0)\n    print(x)\n").is_err());
    }

    #[test]
    fn enum_decl_errors() {
        // 直接再帰は拒否。
        assert!(check_src("enum L\n    Nil\n    Cons(i32, L)\nfn main()\n    print(1)\n").is_err());
        // 相互再帰も拒否。
        assert!(check_src("enum A\n    X(B)\nenum B\n    Y(A)\nfn main()\n    print(1)\n").is_err());
        // struct との重複名。
        assert!(check_src("struct E\n    x: i32\nenum E\n    A\nfn main()\n    print(1)\n").is_err());
    }

    #[test]
    fn match_bool_and_int() {
        assert!(check_src("fn f(b: bool) -> i32\n    match b {\n        true => 1\n        false => 0\n    }\nfn main()\n    print(f(true))\n").is_ok());
        // bool の片方欠けは非網羅。
        assert!(check_src("fn f(b: bool) -> i32\n    match b {\n        true => 1\n    }\nfn main()\n    print(f(true))\n").is_err());
        // 整数は `_` が必須。
        assert!(check_src("fn f(x: i32) -> i32\n    match x {\n        0 => 1\n        _ => 2\n    }\nfn main()\n    print(f(0))\n").is_ok());
        assert!(check_src("fn f(x: i32) -> i32\n    match x {\n        0 => 1\n        1 => 2\n    }\nfn main()\n    print(f(0))\n").is_err());
    }

    #[test]
    fn match_exhaustiveness_and_unreachable() {
        let base = "enum E\n    A\n    B\n    C\n";
        // 未網羅。
        assert!(check_src(&format!("{base}fn f(x: E) -> i32\n    match x {{\n        A => 1\n        B => 2\n    }}\nfn main()\n    print(1)\n")).is_err());
        // 重複 variant は到達不能。
        assert!(check_src(&format!("{base}fn f(x: E) -> i32\n    match x {{\n        A => 1\n        A => 2\n        _ => 3\n    }}\nfn main()\n    print(1)\n")).is_err());
        // `_` の後ろは到達不能。
        assert!(check_src(&format!("{base}fn f(x: E) -> i32\n    match x {{\n        _ => 1\n        A => 2\n    }}\nfn main()\n    print(1)\n")).is_err());
        // 完全網羅は通る。
        assert!(check_src(&format!("{base}fn f(x: E) -> i32\n    match x {{\n        A => 1\n        B => 2\n        C => 3\n    }}\nfn main()\n    print(1)\n")).is_ok());
    }

    #[test]
    fn match_arm_types_unified() {
        assert!(check_src("fn f(x: i32) -> i32\n    match x {\n        0 => 10\n        _ => \"s\"\n    }\nfn main()\n    print(f(0))\n").is_err());
    }

    #[test]
    fn match_moves_scrutinee() {
        // `match x` は x を消費する。借用残しは error (borrow of moved)。
        let src = "enum E\n    A\n    B\nfn f(x: E) -> i32\n    let a = match x {\n        A => 1\n        B => 2\n    }\n    let r = &x\n    print(r)\n    a\nfn main()\n    print(1)\n";
        let e = check_src(src).expect_err("borrow-after-move must fail");
        assert!(e.iter().any(|x| x.msg.contains("moved")), "{e:?}");
    }

    #[test]
    fn match_borrow_keeps_usable() {
        // `match &x` は借用。x は使える。
        let src = "enum E\n    A(f64)\n    B\nfn f(x: E) -> f64\n    let a = match &x {\n        A(v) => v\n        B => 0\n    }\n    print(x)\n    a\nfn main()\n    print(1)\n";
        assert!(check_src(src).is_ok());
    }

    #[test]
    fn match_borrow_rejects_noncopy_bind() {
        // 借用越しに非Copy payload を束縛したら error。
        let src = "struct P\n    x: i32\nenum E\n    A(P)\n    B\nfn f(x: E) -> i32\n    match &x {\n        A(p) => 1\n        B => 2\n    }\nfn main()\n    print(1)\n";
        assert!(check_src(src).is_err());
    }

    #[test]
    fn generic_enum_ok() {
        // 注釈あり構築 + match。型引数は注釈から決まる。
        let src = "enum Option[T]\n    Some(T)\n    None\nfn f(x: Option[i32]) -> i32\n    match x {\n        Some(v) => v\n        None => 0\n    }\nfn main()\n    let y: Option[i32] = Option.Some(5)\n    let z: Option[i32] = Option.None\n    print(f(y))\n    print(f(z))\n";
        assert!(check_src(src).is_ok());
    }

    #[test]
    fn generic_enum_value_inference_ok() {
        // 値から定まる型引数は推論される (5 → i32)。`None` 単体は注釈が必要。
        let ok = "enum Option[T]\n    Some(T)\n    None\nfn main()\n    let y = Option.Some(5)\n    print(1)\n";
        assert!(check_src(ok).is_ok());
        let ng = "enum Option[T]\n    Some(T)\n    None\nfn main()\n    let y = Option.None\n    print(1)\n";
        assert!(check_src(ng).is_err());
    }

    #[test]
    fn generic_enum_arity_mismatch() {
        assert!(check_src("enum Option[T]\n    Some(T)\n    None\nfn f(x: Option[i32, i32])\n    print(1)\nfn main()\n    print(1)\n").is_err());
        assert!(check_src("enum Option[T]\n    Some(T)\n    None\nfn f(x: Option)\n    print(1)\nfn main()\n    print(1)\n").is_err());
    }

    #[test]
    fn generic_enum_mismatch() {
        // Option[i32] に Option[str]...ではなく型違いの値: f64 を i32 位置に。
        let src = "enum Option[T]\n    Some(T)\n    None\nfn main()\n    let y: Option[i32] = Option.Some(1.5)\n    print(1)\n";
        assert!(check_src(src).is_err());
    }

    #[test]
    fn generic_struct_variant_ok() {
        let src = "enum R[T]\n    P { v: T }\n    Q\nfn f(x: R[i32]) -> i32\n    match x {\n        P { v } => v\n        Q => 0\n    }\nfn main()\n    let r: R[i32] = R.P { v: 7 }\n    print(f(r))\n";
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
