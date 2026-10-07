//! Lang IR → LLVM IR (テキスト形式) の生成器。
//!
//! 方針: opaque pointer + 全ローカルalloca (mem2regはLLVM側)。
//! 借用 `&x` はallocaへのポインタそのもの。`p^` はload。
//! v0.1範囲: 整数・浮動・bool・char・str・構造体・参照・Result・制御流・law(trap)。
//! 対象外: Array/Map/Option、値化されたRange。

use crate::ast::{BinOp, UnOp};
use crate::checker::SemTy;
use crate::effect::Effect;
use crate::ir::*;
use std::collections::HashMap;
use std::fmt;

/// codegenエラー。
#[derive(Debug, Clone, PartialEq)]
pub struct CodegenError {
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl fmt::Display for CodegenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "codegen error at {}:{}: {}", self.line, self.col, self.msg)
    }
}

impl std::error::Error for CodegenError {}

fn struct_tag(name: &str) -> String {
    format!("%S.{name}")
}

/// SemTy の名前断片 (enum 単相化の型名用)。`[]` を使わない。
fn mangle_ty(t: &SemTy) -> String {
    match t {
        SemTy::I32 => "i32".into(),
        SemTy::U32 => "u32".into(),
        SemTy::I64 => "i64".into(),
        SemTy::U64 => "u64".into(),
        SemTy::F32 => "f32".into(),
        SemTy::F64 => "f64".into(),
        SemTy::Bool => "bool".into(),
        SemTy::Char => "char".into(),
        SemTy::Str => "str".into(),
        SemTy::Unit => "unit".into(),
        SemTy::Struct(n) | SemTy::Param(n) => n.clone(),
        SemTy::Ref { exclusive, inner } => format!(
            "{}ref{}",
            if *exclusive { "mut" } else { "" },
            mangle_ty(inner)
        ),
        SemTy::Ptr(inner) => format!("ptr{}", mangle_ty(inner)),
        SemTy::Generic(n, args) => format!(
            "{n}_{}_",
            args.iter().map(mangle_ty).collect::<Vec<_>>().join(".")
        ),
        SemTy::Enum(n, args) => {
            if args.is_empty() {
                n.clone()
            } else {
                format!(
                    "{n}.{}",
                    args.iter().map(mangle_ty).collect::<Vec<_>>().join(".")
                )
            }
        }
        SemTy::Range(..) => "range".into(),
        SemTy::InferInt(id) => format!("inferi{id}"),
        SemTy::InferGen(id) => format!("infer{id}"),
        SemTy::Never => "never".into(),
        SemTy::Error => "err".into(),
    }
}

/// enum の LLVM 名前付き型。SPEC §6.1: tag + inline union。
/// ジェネリックは型引数で単相化 (`%E.Option.i32`)。引数なしは `%E.Name`。
fn enum_tag(name: &str) -> String {
    format!("%E.{name}")
}

/// 型引数つき enum の LLVM 型名。
fn enum_ty_name(name: &str, args: &[SemTy]) -> String {
    if args.is_empty() {
        enum_tag(name)
    } else {
        format!(
            "%E.{name}.{}",
            args.iter().map(mangle_ty).collect::<Vec<_>>().join(".")
        )
    }
}

/// 値位置の型 (Unitはi8に写す)。
fn val_ty(t: &SemTy) -> Result<String, CodegenError> {
    let bad = |m: &str| CodegenError {
        line: 0,
        col: 0,
        msg: m.into(),
    };
    match t {
        SemTy::I32 | SemTy::U32 => Ok("i32".into()),
        SemTy::I64 | SemTy::U64 => Ok("i64".into()),
        SemTy::F32 => Ok("float".into()),
        SemTy::F64 => Ok("double".into()),
        SemTy::Bool => Ok("i1".into()),
        SemTy::Char => Ok("i32".into()),
        SemTy::Str => Ok("{ ptr, i64 }".into()),
        SemTy::Unit => Ok("i8".into()),
        SemTy::Struct(n) => Ok(struct_tag(n)),
        // enum は単相化した名前付き型で参照する (定義は head に出す)。
        SemTy::Enum(n, args) => Ok(enum_ty_name(n, args)),
        SemTy::Ref { .. } | SemTy::Ptr(_) => Ok("ptr".into()),
        SemTy::Generic(n, args) if n == "Result" && args.len() == 2 => Ok(format!(
            "{{ i1, {}, {} }}",
            val_ty(&args[0])?,
            val_ty(&args[1])?
        )),
        SemTy::Range(..) => Err(bad("range value unsupported")),
        SemTy::Generic(..) => Err(bad("generic unsupported in v0.1")),
        SemTy::Never => Ok("void".into()),
        SemTy::InferInt(_) | SemTy::InferGen(_) => Err(bad("unresolved type")),
        SemTy::Param(_) => Err(bad("unresolved type parameter")),
        SemTy::Error => Err(bad("error type")),
    }
}

fn is_unsigned(t: &SemTy) -> bool {
    matches!(t, SemTy::U32 | SemTy::U64)
}

fn is_float(t: &SemTy) -> bool {
    matches!(t, SemTy::F32 | SemTy::F64)
}

fn llvm_escape(bytes: &[u8]) -> String {
    let mut s = String::new();
    for &b in bytes {
        match b {
            0x20..=0x21 | 0x23..=0x5B | 0x5D..=0x7E => s.push(b as char),
            _ => s.push_str(&format!("\\{b:02X}")),
        }
    }
    s
}

struct FnCtx {
    vars: HashMap<String, (SemTy, String)>,
    terminated: bool,
    ret: SemTy,
    is_main: bool,
}

pub struct Codegen {
    out: String,
    globals: Vec<String>,
    pending: String,
    reg: u32,
    label: u32,
    str_n: u32,
    par_n: u32,
    extra_types: Vec<String>,
    /// 関数名 -> 副作用分類 (Phase 3)。par の並列安全性判定に使う。
    fn_effects: HashMap<String, Effect>,
    structs: HashMap<String, Vec<(String, SemTy)>>,
    /// enum 名 → 定義 (IrProgram.enums と同じ形)。
    enums: HashMap<String, IrEnumDef>,
    sigs: HashMap<String, (Vec<SemTy>, SemTy)>,
}

impl Codegen {
    fn new(prog: &IrProgram) -> Self {
        let mut sigs = HashMap::new();
        for f in &prog.fns {
            sigs.insert(
                f.name.clone(),
                (
                    f.params.iter().map(|(_, t)| t.clone()).collect(),
                    f.ret.clone(),
                ),
            );
        }
        Self {
            out: String::new(),
            globals: Vec::new(),
            pending: String::new(),
            reg: 0,
            label: 0,
            str_n: 0,
            par_n: 0,
            extra_types: Vec::new(),
            fn_effects: prog
                .fns
                .iter()
                .map(|f| (f.name.clone(), f.effect))
                .collect(),
            structs: prog.structs.clone(),
            enums: prog.enums.clone(),
            sigs,
        }
    }

    /// SemTy のバイトサイズ (enum payload 配置用)。循環・不明は None。
    /// struct↔enum の真の相互循環はここで None になり clean error になる。
    fn sem_size(&self, t: &SemTy, seen: &mut Vec<String>) -> Option<usize> {
        match t {
            SemTy::I32 | SemTy::U32 | SemTy::F32 | SemTy::Char => Some(4),
            SemTy::I64 | SemTy::U64 | SemTy::F64 => Some(8),
            SemTy::Bool | SemTy::Unit => Some(1),
            SemTy::Str => Some(16),
            SemTy::Ref { .. } | SemTy::Ptr(_) => Some(8),
            SemTy::Struct(n) => {
                if seen.contains(n) {
                    return None;
                }
                seen.push(n.clone());
                let fs = self.structs.get(n)?.clone();
                let mut s = 0;
                for (_, ft) in &fs {
                    s += self.sem_size(ft, seen)?;
                }
                seen.pop();
                Some(s)
            }
            SemTy::Enum(n, args) => {
                if seen.contains(n) {
                    return None;
                }
                seen.push(n.clone());
                let def = self.enums.get(n)?.clone();
                if def.params.len() != args.len() {
                    return None;
                }
                let map: Vec<(String, SemTy)> = def
                    .params
                    .iter()
                    .cloned()
                    .zip(args.iter().cloned())
                    .collect();
                let sub = |t: &SemTy| crate::checker::Checker::subst_ty_params(t, &map);
                let npos = def
                    .variants
                    .iter()
                    .map(|(_, fs)| fs.len())
                    .max()
                    .unwrap_or(0);
                let mut s = 4; // tag
                for k in 0..npos {
                    let mut m = 0;
                    for (_, fs) in &def.variants {
                        if let Some((_, pt)) = fs.get(k) {
                            m = m.max(self.sem_size(&sub(pt), seen)?);
                        }
                    }
                    s += m;
                }
                seen.pop();
                Some(s)
            }
            _ => None,
        }
    }

    /// enum の payload スロット型 (位置ごとに最大バイトの payload 型)。
    /// 型引数で定義 payload を具体化してから配置する (単相化)。
    /// 戻り値: (LLVM型文字列, 元SemTy) の位置順。読書は bitcast + align 1 で行う。
    fn enum_layout(
        &self,
        name: &str,
        args: &[SemTy],
    ) -> Result<Vec<(String, SemTy)>, String> {
        let def = self
            .enums
            .get(name)
            .ok_or_else(|| format!("unknown enum `{name}`"))?
            .clone();
        if def.params.len() != args.len() {
            return Err(format!("enum `{name}` arity mismatch"));
        }
        let map: Vec<(String, SemTy)> = def
            .params
            .iter()
            .cloned()
            .zip(args.iter().cloned())
            .collect();
        let sub = |t: &SemTy| crate::checker::Checker::subst_ty_params(t, &map);
        let npos = def
            .variants
            .iter()
            .map(|(_, fs)| fs.len())
            .max()
            .unwrap_or(0);
        let mut slots = Vec::new();
        for k in 0..npos {
            let mut best: Option<(usize, String, SemTy)> = None;
            for (_, fs) in &def.variants {
                if let Some((_, pt)) = fs.get(k) {
                    let st = sub(pt);
                    let sz = self
                        .sem_size(&st, &mut Vec::new())
                        .ok_or_else(|| format!("unsupported payload layout in `{name}`"))?;
                    let lt = val_ty(&st).map_err(|e| e.msg)?;
                    if best.as_ref().is_none_or(|(bs, _, _)| sz > *bs) {
                        best = Some((sz, lt, st));
                    }
                }
            }
            if let Some((_, lt, pt)) = best {
                slots.push((lt, pt));
            }
        }
        Ok(slots)
    }

    /// (enum, variant idx) の payload 型列 (型引数で具体化済み)。
    fn enum_payload_tys(
        &self,
        ename: &str,
        args: &[SemTy],
        idx: usize,
    ) -> Option<Vec<SemTy>> {
        let def = self.enums.get(ename)?;
        if def.params.len() != args.len() {
            return None;
        }
        let map: Vec<(String, SemTy)> = def
            .params
            .iter()
            .cloned()
            .zip(args.iter().cloned())
            .collect();
        def.variants.get(idx).map(|(_, fs)| {
            fs.iter()
                .map(|(_, t)| crate::checker::Checker::subst_ty_params(t, &map))
                .collect()
        })
    }

    /// 未解決の型変数を含むか (単相化不可)。
    fn has_open_ty(t: &SemTy) -> bool {
        match t {
            SemTy::InferInt(_) | SemTy::InferGen(_) | SemTy::Param(_) => true,
            SemTy::Ref { inner, .. } | SemTy::Ptr(inner) => Self::has_open_ty(inner),
            SemTy::Generic(_, args) | SemTy::Enum(_, args) => {
                args.iter().any(Self::has_open_ty)
            }
            SemTy::Range(a, b) => Self::has_open_ty(a) || Self::has_open_ty(b),
            _ => false,
        }
    }

    fn err<T>(&self, line: usize, col: usize, msg: String) -> Result<T, CodegenError> {
        Err(CodegenError { line, col, msg })
    }

    fn tmp(&mut self) -> String {
        let r = format!("%t{}", self.reg);
        self.reg += 1;
        r
    }

    fn lbl(&mut self) -> String {
        let r = format!("%L{}", self.label);
        self.label += 1;
        r
    }

    fn emit(&mut self, s: &str, _ctx: &mut FnCtx) {
        self.out.push_str("    ");
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn emit_label(&mut self, l: &str) {
        self.out.push_str(&l[1..]);
        self.out.push_str(":\n");
    }

    fn ensure_live(&mut self, ctx: &mut FnCtx) {
        if ctx.terminated {
            let l = self.lbl();
            self.emit_label(&l);
            ctx.terminated = false;
        }
    }

    fn field_index(
        &self,
        sname: &str,
        field: &str,
        line: usize,
        col: usize,
    ) -> Result<usize, CodegenError> {
        match self.structs.get(sname) {
            Some(fs) => match fs.iter().position(|(f, _)| f == field) {
                Some(i) => Ok(i),
                None => Err(CodegenError {
                    line,
                    col,
                    msg: format!("unknown field `{field}`"),
                }),
            },
            None => Err(CodegenError {
                line,
                col,
                msg: format!("unknown struct `{sname}`"),
            }),
        }
    }

    /// place式のアドレス。
    fn addr_of(&mut self, e: &IrE, ctx: &mut FnCtx) -> Result<String, CodegenError> {
        match &e.node {
            IrENode::Var(n) => match ctx.vars.get(n).cloned() {
                Some((ty, slot)) => match ty {
                    SemTy::Ref { .. } => {
                        let r = self.tmp();
                        self.emit(&format!("{r} = load ptr, ptr {slot}"), ctx);
                        Ok(r)
                    }
                    _ => Ok(slot),
                },
                None => self.err(e.line, e.col, format!("unknown variable `{n}`")),
            },
            IrENode::Field { base, field } => {
                let b = self.addr_of(base, ctx)?;
                let bt = self.place_struct(base)?;
                let idx = self.field_index(&bt, field, e.line, e.col)?;
                let r = self.tmp();
                self.emit(
                    &format!(
                        "{r} = getelementptr inbounds {}, ptr {b}, i32 0, i32 {idx}",
                        struct_tag(&bt)
                    ),
                    ctx,
                );
                Ok(r)
            }
            IrENode::Deref(inner) => {
                let (v, _) = self.eval(inner, ctx)?;
                Ok(v)
            }
            _ => self.err(e.line, e.col, "bad place".into()),
        }
    }

    /// place式の指す構造体名 (参照越しはたどる)。
    fn place_struct(&mut self, e: &IrE) -> Result<String, CodegenError> {
        match &e.ty {
            SemTy::Ref { inner, .. } => match inner.as_ref() {
                SemTy::Struct(n) => Ok(n.clone()),
                _ => self.err(e.line, e.col, "field access on non-struct".into()),
            },
            SemTy::Struct(n) => Ok(n.clone()),
            _ => self.err(e.line, e.col, "field access on non-struct".into()),
        }
    }

    fn str_value(&mut self, s: &str, ctx: &mut FnCtx) -> String {
        let bytes = s.as_bytes();
        let n = self.str_n;
        self.str_n += 1;
        let name = format!("@.str.{n}");
        let len = bytes.len() + 1;
        let mut with_nul = bytes.to_vec();
        with_nul.push(0);
        // globalは関数外に出す (トップレベル順序不問のため別蓄積)。
        self.globals.push(format!(
            "{name} = private unnamed_addr constant [{len} x i8] c\"{}\"\n",
            llvm_escape(&with_nul)
        ));
        let p = self.tmp();
        self.emit(
            &format!("{p} = getelementptr inbounds [{l} x i8], ptr {name}, i32 0, i32 0", l = len),
            ctx,
        );
        let s0 = self.tmp();
        self.emit(&format!("{s0} = insertvalue {{ ptr, i64 }} undef, ptr {p}, 0"), ctx);
        let s1 = self.tmp();
        self.emit(
            &format!("{s1} = insertvalue {{ ptr, i64 }} {s0}, i64 {}, 1", bytes.len()),
            ctx,
        );
        s1
    }

    /// 式の評価。戻り値は型接頭辞なしオペランド。
    fn eval(&mut self, e: &IrE, ctx: &mut FnCtx) -> Result<(String, SemTy), CodegenError> {
        let line = e.line;
        let col = e.col;
        let t = e.ty.clone();
        match &e.node {
            IrENode::Int(v) => {
                // 整数リテラルに Float 型が付く場合 (match arm の `0` 等)。
                // LLVM の double/float リテラルにする (`0` は integer 型専用)。
                let s = match &t {
                    SemTy::F32 | SemTy::F64 => format!("{v}.0"),
                    _ => format!("{v}"),
                };
                Ok((s, t))
            }
            IrENode::Float(v) => Ok((format!("{v:?}"), t)),
            IrENode::Str(s) => {
                let r = self.str_value(s, ctx);
                Ok((r, t))
            }
            IrENode::Char(c) => Ok((format!("{}", *c as u32), t)),
            IrENode::Bool(b) => Ok((if *b { "true".into() } else { "false".into() }, t)),
            IrENode::Match { scrutinee, arms } => {
                if arms.is_empty() {
                    return self.err(line, col, "match needs at least one arm".into());
                }
                let (sv, st) = self.eval(scrutinee, ctx)?;
                // 判別子と payload 基準ポインタ。
                // Ref越し (`match &x`) は sv が記憶域への ptr。値は spill して使う。
                let (disc_ty, disc, base, einfo) = match &st {
                    SemTy::Ref { inner, .. } => match inner.as_ref() {
                        SemTy::Enum(n, eargs) => {
                            let lt = enum_ty_name(n, eargs);
                            let tp = self.tmp();
                            self.emit(
                                &format!(
                                    "{tp} = getelementptr inbounds {lt}, ptr {sv}, i32 0, i32 0"
                                ),
                                ctx,
                            );
                            let tag = self.tmp();
                            self.emit(&format!("{tag} = load i32, ptr {tp}"), ctx);
                            (
                                "i32".to_string(),
                                tag,
                                Some(sv.clone()),
                                Some((n.clone(), eargs.clone())),
                            )
                        }
                        _ => {
                            return self.err(line, col, "match on non-enum reference".into());
                        }
                    },
                    SemTy::Enum(n, eargs) => {
                        let lt = enum_ty_name(n, eargs);
                        let slot = self.tmp();
                        self.emit(&format!("{slot} = alloca {lt}"), ctx);
                        self.emit(&format!("store {lt} {sv}, ptr {slot}"), ctx);
                        let tp = self.tmp();
                        self.emit(
                            &format!(
                                "{tp} = getelementptr inbounds {lt}, ptr {slot}, i32 0, i32 0"
                            ),
                            ctx,
                        );
                        let tag = self.tmp();
                        self.emit(&format!("{tag} = load i32, ptr {tp}"), ctx);
                        ("i32".to_string(), tag, Some(slot), Some((n.clone(), eargs.clone())))
                    }
                    SemTy::Bool => ("i1".to_string(), sv.clone(), None, None),
                    t if matches!(
                        t,
                        SemTy::I32 | SemTy::U32 | SemTy::I64 | SemTy::U64
                    ) =>
                    {
                        let lt =
                            val_ty(t).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                        (lt, sv.clone(), None, None)
                    }
                    _ => {
                        return self.err(line, col, "cannot codegen match on this type".into());
                    }
                };
                // match-as-expression 用の結果スロット (Unit でも確保する)。
                let rt =
                    val_ty(&t).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                let res = self.tmp();
                self.emit(&format!("{res} = alloca {rt}"), ctx);
                let ret_llvm = if ctx.is_main {
                    "i32".to_string()
                } else {
                    match &ctx.ret {
                        SemTy::Unit => "void".to_string(),
                        _ => val_ty(&ctx.ret).map_err(|e| CodegenError {
                            line,
                            col,
                            msg: e.msg,
                        })?,
                    }
                };
                let merge_l = self.lbl();
                let mut arm_ls = Vec::new();
                for _ in arms {
                    arm_ls.push(self.lbl());
                }
                let mut cases = Vec::new();
                let mut default_arm: Option<usize> = None;
                for (k, (pat, _)) in arms.iter().enumerate() {
                    match pat {
                        IrPattern::Variant { idx, .. } => {
                            cases.push(format!("i32 {idx}, label %{}", &arm_ls[k][1..]));
                        }
                        IrPattern::Bool(b) => {
                            cases.push(format!("i1 {b}, label %{}", &arm_ls[k][1..]));
                        }
                        IrPattern::Int(v) => {
                            cases.push(format!("{disc_ty} {v}, label %{}", &arm_ls[k][1..]));
                        }
                        IrPattern::Wild | IrPattern::Bind(_, _) => {
                            if default_arm.is_none() {
                                default_arm = Some(k);
                            }
                        }
                    }
                }
                match default_arm {
                    Some(k) => {
                        self.emit(
                            &format!(
                                "switch {disc_ty} {disc}, label %{} [{}]",
                                &arm_ls[k][1..],
                                cases.join(" ")
                            ),
                            ctx,
                        );
                    }
                    None => {
                        // 到達不能 (checker が網羅保証)。defensive trap。
                        let trap_l = self.lbl();
                        self.emit(
                            &format!(
                                "switch {disc_ty} {disc}, label %{} [{}]",
                                &trap_l[1..],
                                cases.join(" ")
                            ),
                            ctx,
                        );
                        self.emit_label(&trap_l);
                        self.emit("call void @llvm.trap()", ctx);
                        self.emit("unreachable", ctx);
                    }
                }
                ctx.terminated = true;
                for (k, (pat, body)) in arms.iter().enumerate() {
                    self.emit_label(&arm_ls[k]);
                    ctx.terminated = false;
                    // arm 単位スコープ (非リーク)。emit_block が内側を復元する。
                    let saved = ctx.vars.clone();
                    match pat {
                        IrPattern::Variant { idx, sub } => {
                            match (&einfo, &base) {
                                (Some((en, eargs)), Some(bp)) => {
                                    self.bind_variant_sub(
                                        sub, en, eargs, *idx, bp, line, col, ctx,
                                    )?;
                                }
                                _ => {
                                    return self.err(
                                        line,
                                        col,
                                        "variant pattern on non-enum (checker bug)".into(),
                                    );
                                }
                            }
                        }
                        IrPattern::Bind(n, ty) => {
                            // 全体値の束縛。値を spill して bind_one。
                            let vt = val_ty(ty).map_err(|e| CodegenError {
                                line,
                                col,
                                msg: e.msg,
                            })?;
                            let sp = self.tmp();
                            self.emit(&format!("{sp} = alloca {vt}"), ctx);
                            match &base {
                                Some(bp) => {
                                    let (en, eargs) = einfo.clone().ok_or(CodegenError {
                                        line,
                                        col,
                                        msg: "enum context missing (checker bug)".into(),
                                    })?;
                                    let et = enum_ty_name(&en, &eargs);
                                    let lv = self.tmp();
                                    self.emit(
                                        &format!(
                                            "{lv} = load {et}, ptr {bp}"
                                        ),
                                        ctx,
                                    );
                                    self.emit(
                                        &format!("store {et} {lv}, ptr {sp}"),
                                        ctx,
                                    );
                                }
                                None => {
                                    self.emit(&format!("store {vt} {sv}, ptr {sp}"), ctx);
                                }
                            }
                            ctx.vars.insert(n.clone(), (ty.clone(), sp));
                        }
                        _ => {}
                    }
                    self.emit_block(body, Some(&res), &ret_llvm, ctx)?;
                    if !ctx.terminated {
                        self.emit(&format!("br label %{}", &merge_l[1..]), ctx);
                        ctx.terminated = true;
                    }
                    ctx.vars = saved;
                }
                self.emit_label(&merge_l);
                ctx.terminated = false;
                let r = self.tmp();
                self.emit(&format!("{r} = load {rt}, ptr {res}"), ctx);
                Ok((r, t))
            }
            IrENode::Var(_) | IrENode::Field { .. } => {
                let a = self.addr_of(e, ctx)?;
                // `Var` の参照型は addr_of が既に間接参照を解いてポインタを返す。
                // ここで再度 load すると多重 deref になり、構造体の先頭を
                // 「ポインタへのポインタ」として読んでしまう (4バイト構造体なら
                // 領域外読みで segfault する)。したがって load しない。
                // `Field` は素のフィールド値なのでこの除外に該当しない。
                if matches!(e.node, IrENode::Var(_)) && matches!(t, SemTy::Ref { .. }) {
                    return Ok((a, t));
                }
                let lt = val_ty(&t).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                let r = self.tmp();
                self.emit(&format!("{r} = load {lt}, ptr {a}"), ctx);
                Ok((r, t))
            }
            IrENode::Deref(inner) => {
                let (v, _) = self.eval(inner, ctx)?;
                let lt = val_ty(&t).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                let r = self.tmp();
                self.emit(&format!("{r} = load {lt}, ptr {v}"), ctx);
                Ok((r, t))
            }
            IrENode::Borrow { exclusive: _, expr } => {
                let a = self.addr_of(expr, ctx)?;
                Ok((a, t))
            }
            IrENode::Propagate(inner) => {
                let (v, _) = self.eval(inner, ctx)?;
                let (tt, et) = match &inner.ty {
                    SemTy::Generic(n, gs) if n == "Result" && gs.len() == 2 => {
                        (val_ty(&gs[0]), val_ty(&gs[1]))
                    }
                    _ => return self.err(line, col, "`?` needs `Result[T, E]`".into()),
                };
                let (tt, et) = (
                    tt.map_err(|e| CodegenError { line, col, msg: e.msg })?,
                    et.map_err(|e| CodegenError { line, col, msg: e.msg })?,
                );
                let tag = self.tmp();
                self.emit(&format!("{tag} = extractvalue {{ i1, {tt}, {et} }} {v}, 0"), ctx);
                let ok_l = self.lbl();
                let err_l = self.lbl();
                self.emit(
                    &format!("br i1 {tag}, label %{}, label %{}", &ok_l[1..], &err_l[1..]),
                    ctx,
                );
                self.emit_label(&err_l);
                // Err側: 現在の関数戻り値 (Result) を構築して返す。
                let (rt_t, rt_e) = match &ctx.ret {
                    SemTy::Generic(n, gs) if n == "Result" && gs.len() == 2 => {
                        (val_ty(&gs[0]), val_ty(&gs[1]))
                    }
                    _ => return self.err(line, col, "`?` outside Result function".into()),
                };
                let (rt_t, rt_e) = (
                    rt_t.map_err(|e| CodegenError { line, col, msg: e.msg })?,
                    rt_e.map_err(|e| CodegenError { line, col, msg: e.msg })?,
                );
                let ev = self.tmp();
                self.emit(&format!("{ev} = extractvalue {{ i1, {tt}, {et} }} {v}, 2"), ctx);
                let rsty = format!("{{ i1, {rt_t}, {rt_e} }}");
                let s0 = self.tmp();
                self.emit(&format!("{s0} = insertvalue {rsty} undef, i1 false, 0"), ctx);
                let s1 = self.tmp();
                self.emit(&format!("{s1} = insertvalue {rsty} {s0}, {rt_t} undef, 1"), ctx);
                let s2 = self.tmp();
                self.emit(&format!("{s2} = insertvalue {rsty} {s1}, {rt_e} {ev}, 2"), ctx);
                self.emit(&format!("ret {rsty} {s2}"), ctx);
                ctx.terminated = true;
                self.emit_label(&ok_l);
                ctx.terminated = false;
                let okv = self.tmp();
                self.emit(&format!("{okv} = extractvalue {{ i1, {tt}, {et} }} {v}, 1"), ctx);
                Ok((okv, t))
            }
            IrENode::Unary { op, expr } => {
                let (v, it) = self.eval(expr, ctx)?;
                let lt = val_ty(&it).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                let r = self.tmp();
                match op {
                    UnOp::Neg => {
                        if is_float(&it) {
                            self.emit(&format!("{r} = fneg {lt} {v}"), ctx);
                        } else {
                            self.emit(&format!("{r} = sub {lt} 0, {v}"), ctx);
                        }
                    }
                    UnOp::Not => {
                        self.emit(&format!("{r} = xor i1 {v}, true"), ctx);
                    }
                }
                Ok((r, t))
            }
            IrENode::Binary { op, lhs, rhs } => self.binop(op, lhs, rhs, &t, line, col, ctx),
            IrENode::Range { .. } => self.err(line, col, "range value unsupported".into()),
            IrENode::Call { func, args } => {
                let (ps, ret) = self
                    .sigs
                    .get(func)
                    .cloned()
                    .ok_or_else(|| CodegenError {
                        line,
                        col,
                        msg: format!("unknown function `{func}`"),
                    })?;
                let mut parts = Vec::new();
                for (a, pt) in args.iter().zip(ps.iter()) {
                    let (v, _) = self.eval(a, ctx)?;
                    let lt = val_ty(pt).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                    parts.push(format!("{lt} {v}"));
                }
                let rl = match &ret {
                    SemTy::Unit => "void".to_string(),
                    _ => val_ty(&ret).map_err(|e| CodegenError { line, col, msg: e.msg })?,
                };
                if rl == "void" {
                    self.emit(&format!("call void @{func}({})", parts.join(", ")), ctx);
                    Ok(("%void".into(), t))
                } else {
                    let r = self.tmp();
                    self.emit(&format!("{r} = call {rl} @{func}({})", parts.join(", ")), ctx);
                    Ok((r, t))
                }
            }
            IrENode::Print(args) => {
                for a in args {
                    self.emit_print(a, ctx)?;
                }
                Ok(("%void".into(), t))
            }
            IrENode::Ok(inner) => {
                let (v, it) = self.eval(inner, ctx)?;
                let (tt, et) = match &t {
                    SemTy::Generic(n, gs) if n == "Result" => (
                        val_ty(&gs[0]).map_err(|e| CodegenError { line, col, msg: e.msg })?,
                        val_ty(&gs[1]).map_err(|e| CodegenError { line, col, msg: e.msg })?,
                    ),
                    _ => return self.err(line, col, "bad Result type".into()),
                };
                let _ = it;
                let sty = format!("{{ i1, {tt}, {et} }}");
                let s0 = self.tmp();
                self.emit(&format!("{s0} = insertvalue {sty} undef, i1 true, 0"), ctx);
                let s1 = self.tmp();
                self.emit(&format!("{s1} = insertvalue {sty} {s0}, {tt} {v}, 1"), ctx);
                let s2 = self.tmp();
                self.emit(&format!("{s2} = insertvalue {sty} {s1}, {et} undef, 2"), ctx);
                Ok((s2, t))
            }
            IrENode::Err(inner) => {
                let (v, it) = self.eval(inner, ctx)?;
                let _ = it;
                let (tt, et) = match &t {
                    SemTy::Generic(n, gs) if n == "Result" => (
                        val_ty(&gs[0]).map_err(|e| CodegenError { line, col, msg: e.msg })?,
                        val_ty(&gs[1]).map_err(|e| CodegenError { line, col, msg: e.msg })?,
                    ),
                    _ => return self.err(line, col, "bad Result type".into()),
                };
                let sty = format!("{{ i1, {tt}, {et} }}");
                let s0 = self.tmp();
                self.emit(&format!("{s0} = insertvalue {sty} undef, i1 false, 0"), ctx);
                let s1 = self.tmp();
                self.emit(&format!("{s1} = insertvalue {sty} {s0}, {tt} undef, 1"), ctx);
                let s2 = self.tmp();
                self.emit(&format!("{s2} = insertvalue {sty} {s1}, {et} {v}, 2"), ctx);
                Ok((s2, t))
            }
            IrENode::EnumCons {
                enum_name: _,
                variant_idx,
                args,
            } => {
                // alloca + tag/payload store + load の first-class 値。
                // payload は bitcast + align 1 (スロット型と実型が違っても sound)。
                // 全体値の型は名前付きタグに統一する (匿名リテラル型との混在は不可)。
                let lt = match &t {
                    SemTy::Enum(n, eargs) => enum_ty_name(n, eargs),
                    _ => {
                        return self.err(line, col, "enum cons type mismatch (checker bug)".into());
                    }
                };
                let slot = self.tmp();
                self.emit(&format!("{slot} = alloca {lt}"), ctx);
                let tp = self.tmp();
                self.emit(
                    &format!("{tp} = getelementptr inbounds {lt}, ptr {slot}, i32 0, i32 0"),
                    ctx,
                );
                self.emit(&format!("store i32 {variant_idx}, ptr {tp}"), ctx);
                for (k, a) in args.iter().enumerate() {
                    let (v, at) = self.eval(a, ctx)?;
                    let aty =
                        val_ty(&at).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                    let p = self.tmp();
                    self.emit(
                        &format!(
                            "{p} = getelementptr inbounds {lt}, ptr {slot}, i32 0, i32 {}",
                            k + 1
                        ),
                        ctx,
                    );
                    let q = self.tmp();
                    self.emit(&format!("{q} = bitcast ptr {p} to {aty}*"), ctx);
                    self.emit(&format!("store {aty} {v}, ptr {q}, align 1"), ctx);
                }
                let r = self.tmp();
                self.emit(&format!("{r} = load {lt}, ptr {slot}"), ctx);
                Ok((r, t))
            }
            IrENode::StructLit { name, fields } => {
                let sty = struct_tag(name);
                let mut cur = "undef".to_string();
                for (fname, fexpr) in fields {
                    let (v, ft) = self.eval(fexpr, ctx)?;
                    let lt = val_ty(&ft).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                    let idx = self.field_index(name, fname, line, col)?;
                    let r = self.tmp();
                    self.emit(&format!("{r} = insertvalue {sty} {cur}, {lt} {v}, {idx}"), ctx);
                    cur = r;
                }
                Ok((cur, t))
            }
        }
    }

    /// 単一束縛: payload ptr から ty で load (align 1) して alloca に束縛。
    /// スロット型と実型が違っても bitcast のため sound (SPEC §6.1 表現)。
    fn bind_one(
        &mut self,
        name: &str,
        ty: &SemTy,
        payload_ptr: &str,
        line: usize,
        col: usize,
        ctx: &mut FnCtx,
    ) -> Result<(), CodegenError> {
        let lt = val_ty(ty).map_err(|e| CodegenError { line, col, msg: e.msg })?;
        let q = self.tmp();
        self.emit(&format!("{q} = bitcast ptr {payload_ptr} to {lt}*"), ctx);
        let v = self.tmp();
        self.emit(&format!("{v} = load {lt}, ptr {q}, align 1"), ctx);
        let slot = self.tmp();
        self.emit(&format!("{slot} = alloca {lt}"), ctx);
        self.emit(&format!("store {lt} {v}, ptr {slot}"), ctx);
        ctx.vars.insert(name.to_string(), (ty.clone(), slot));
        Ok(())
    }

    /// Variant 中身の束縛。base_ptr はその階層の enum 値への ptr。
    /// ネストした enum payload は再帰する。
    #[allow(clippy::too_many_arguments)]
    fn bind_variant_sub(
        &mut self,
        sub: &[IrPattern],
        outer_enum: &str,
        outer_args: &[SemTy],
        outer_idx: usize,
        base_ptr: &str,
        line: usize,
        col: usize,
        ctx: &mut FnCtx,
    ) -> Result<(), CodegenError> {
        let pts = self
            .enum_payload_tys(outer_enum, outer_args, outer_idx)
            .ok_or(CodegenError {
                line,
                col,
                msg: format!("unknown enum `{outer_enum}`"),
            })?;
        let lt = enum_ty_name(outer_enum, outer_args);
        for (k, s) in sub.iter().enumerate() {
            match s {
                IrPattern::Bind(n, ty) => {
                    let p = self.tmp();
                    self.emit(
                        &format!(
                            "{p} = getelementptr inbounds {lt}, ptr {base_ptr}, i32 0, i32 {}",
                            k + 1
                        ),
                        ctx,
                    );
                    self.bind_one(n, ty, &p, line, col, ctx)?;
                }
                IrPattern::Variant { idx: ni, sub: nsub } => {
                    let pt = pts.get(k).ok_or(CodegenError {
                        line,
                        col,
                        msg: "pattern arity mismatch (checker bug)".into(),
                    })?;
                    let (f, fargs) = match pt {
                        SemTy::Enum(f, fargs) => (f.clone(), fargs.clone()),
                        _ => {
                            return self.err(
                                line,
                                col,
                                "nested enum pattern on non-enum payload (checker bug)".into(),
                            )
                        }
                    };
                    let p = self.tmp();
                    self.emit(
                        &format!(
                            "{p} = getelementptr inbounds {lt}, ptr {base_ptr}, i32 0, i32 {}",
                            k + 1
                        ),
                        ctx,
                    );
                    let q = self.tmp();
                    self.emit(
                        &format!("{q} = bitcast ptr {p} to {}*", enum_ty_name(&f, &fargs)),
                        ctx,
                    );
                    self.bind_variant_sub(nsub, &f, &fargs, *ni, &q, line, col, ctx)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn emit_raw_literal(&mut self, s: &str, ctx: &mut FnCtx) {
        let (g, len) = self.str_global_bytes(s);
        let p = self.tmp();
        self.emit(
            &format!("{p} = getelementptr inbounds [{l} x i8], ptr {g}, i32 0, i32 0", l = len + 1),
            ctx,
        );
        self.emit(
            &format!("call void @lang_print_raw(ptr {p}, i64 {len})"),
            ctx,
        );
    }

    /// 改行なし文字列用のglobalを積む。
    fn str_global_bytes(&mut self, s: &str) -> (String, usize) {
        let bytes = s.as_bytes().to_vec();
        let n = self.str_n;
        self.str_n += 1;
        let name = format!("@.str.{n}");
        let len = bytes.len() + 1;
        let mut with_nul = bytes.clone();
        with_nul.push(0);
        self.globals.push(format!(
            "{name} = private unnamed_addr constant [{len} x i8] c\"{}\"\n",
            llvm_escape(&with_nul)
        ));
        (name, bytes.len())
    }

    /// payload スロット k の値を実型で load する (bitcast + align 1)。
    fn load_payload(
        &mut self,
        layout: &str,
        base_ptr: &str,
        k: usize,
        ty: &SemTy,
        line: usize,
        col: usize,
        ctx: &mut FnCtx,
    ) -> Result<String, CodegenError> {
        let lt = val_ty(ty).map_err(|e| CodegenError { line, col, msg: e.msg })?;
        let p = self.tmp();
        self.emit(
            &format!(
                "{p} = getelementptr inbounds {layout}, ptr {base_ptr}, i32 0, i32 {}",
                k + 1
            ),
            ctx,
        );
        let q = self.tmp();
        self.emit(&format!("{q} = bitcast ptr {p} to {lt}*"), ctx);
        let v = self.tmp();
        self.emit(&format!("{v} = load {lt}, ptr {q}, align 1"), ctx);
        Ok(v)
    }

    /// 改行なしで値を表示する (構造体表示の内側用)。
    fn print_value(&mut self, v: &str, ty: &SemTy, ctx: &mut FnCtx) -> Result<(), CodegenError> {
        let line = 0;
        let col = 0;
        match ty {
            SemTy::I32 => {
                let r = self.tmp();
                self.emit(&format!("{r} = sext i32 {v} to i64"), ctx);
                self.emit(&format!("call void @lang_print_i64_raw(i64 {r})"), ctx);
            }
            SemTy::U32 => {
                let r = self.tmp();
                self.emit(&format!("{r} = zext i32 {v} to i64"), ctx);
                self.emit(&format!("call void @lang_print_i64_raw(i64 {r})"), ctx);
            }
            SemTy::I64 | SemTy::U64 => {
                self.emit(&format!("call void @lang_print_i64_raw(i64 {v})"), ctx);
            }
            SemTy::F64 => {
                self.emit(&format!("call void @lang_print_f64_raw(double {v})"), ctx);
            }
            SemTy::Bool => {
                self.emit(&format!("call void @lang_print_bool_raw(i1 {v})"), ctx);
            }
            SemTy::Char => {
                self.emit(&format!("call void @lang_print_char_raw(i32 {v})"), ctx);
            }
            SemTy::Str => {
                let p = self.tmp();
                self.emit(&format!("{p} = extractvalue {{ ptr, i64 }} {v}, 0"), ctx);
                let l = self.tmp();
                self.emit(&format!("{l} = extractvalue {{ ptr, i64 }} {v}, 1"), ctx);
                self.emit(&format!("call void @lang_print_raw(ptr {p}, i64 {l})"), ctx);
            }
            SemTy::Ptr(_) | SemTy::Ref { .. } => {
                self.emit_raw_literal("<ref>", ctx);
            }
            SemTy::Struct(n) => {
                let fields = self.structs.get(n).cloned().unwrap_or_default();
                self.emit_raw_literal(&format!("{n} {{ "), ctx);
                for (i, (fname, fty)) in fields.iter().enumerate() {
                    if i > 0 {
                        self.emit_raw_literal(", ", ctx);
                    }
                    self.emit_raw_literal(&format!("{fname}: "), ctx);
                    let fv = self.tmp();
                    self.emit(
                        &format!("{fv} = extractvalue {} {v}, {i}", struct_tag(n)),
                        ctx,
                    );
                    self.print_value(&fv, fty, ctx)?;
                }
                self.emit_raw_literal(" }", ctx);
            }
            SemTy::Enum(n, eargs) => {
                // v は first-class enum 値。temp に置いて tag で分岐表示する。
                // interp Display と同一形式 (unit: `Point` / tuple: `Circle(1)` /
                // struct: `Rect { w: 1, h: 2 }`)。payload 型は具体化する。
                let lt = enum_ty_name(n, eargs);
                let slot = self.tmp();
                self.emit(&format!("{slot} = alloca {lt}"), ctx);
                self.emit(&format!("store {lt} {v}, ptr {slot}"), ctx);
                let tp = self.tmp();
                self.emit(
                    &format!("{tp} = getelementptr inbounds {lt}, ptr {slot}, i32 0, i32 0"),
                    ctx,
                );
                let tag = self.tmp();
                self.emit(&format!("{tag} = load i32, ptr {tp}"), ctx);
                let def = self.enums.get(n).cloned().unwrap_or(IrEnumDef {
                    params: Vec::new(),
                    variants: Vec::new(),
                });
                let map: Vec<(String, SemTy)> = def
                    .params
                    .iter()
                    .cloned()
                    .zip(eargs.iter().cloned())
                    .collect();
                let sub = |t: &SemTy| crate::checker::Checker::subst_ty_params(t, &map);
                let variants = def.variants;
                let end_l = self.lbl();
                let trap_l = self.lbl();
                let mut arm_ls = Vec::new();
                for _ in &variants {
                    arm_ls.push(self.lbl());
                }
                let cases = variants
                    .iter()
                    .enumerate()
                    .map(|(i, _)| format!("i32 {i}, label %{}", &arm_ls[i][1..]))
                    .collect::<Vec<_>>()
                    .join(" ");
                self.emit(
                    &format!("switch i32 {tag}, label %{} [{cases}]", &trap_l[1..]),
                    ctx,
                );
                ctx.terminated = true;
                for (i, (vname, fs)) in variants.iter().enumerate() {
                    self.emit_label(&arm_ls[i]);
                    ctx.terminated = false;
                    let has_names = fs.iter().any(|(fname, _)| fname.is_some());
                    if fs.is_empty() {
                        self.emit_raw_literal(vname, ctx);
                    } else if !has_names {
                        self.emit_raw_literal(&format!("{vname}("), ctx);
                        for (k, (_, pt)) in fs.iter().enumerate() {
                            if k > 0 {
                                self.emit_raw_literal(", ", ctx);
                            }
                            let st = sub(pt);
                            let pv = self.load_payload(&lt, &slot, k, &st, line, col, ctx)?;
                            self.print_value(&pv, &st, ctx)?;
                        }
                        self.emit_raw_literal(")", ctx);
                    } else {
                        self.emit_raw_literal(&format!("{vname} {{ "), ctx);
                        for (k, (fname, pt)) in fs.iter().enumerate() {
                            if k > 0 {
                                self.emit_raw_literal(", ", ctx);
                            }
                            self.emit_raw_literal(
                                &format!("{}: ", fname.as_deref().unwrap_or("?")),
                                ctx,
                            );
                            let st = sub(pt);
                            let pv = self.load_payload(&lt, &slot, k, &st, line, col, ctx)?;
                            self.print_value(&pv, &st, ctx)?;
                        }
                        self.emit_raw_literal(" }", ctx);
                    }
                    self.emit(&format!("br label %{}", &end_l[1..]), ctx);
                    ctx.terminated = true;
                }
                self.emit_label(&trap_l);
                self.emit("call void @llvm.trap()", ctx);
                self.emit("unreachable", ctx);
                ctx.terminated = true;
                self.emit_label(&end_l);
                ctx.terminated = false;
            }
            SemTy::Generic(n, gs) if n == "Result" && gs.len() == 2 => {
                let (tt, et) = (
                    val_ty(&gs[0]).map_err(|e| CodegenError { line, col, msg: e.msg })?,
                    val_ty(&gs[1]).map_err(|e| CodegenError { line, col, msg: e.msg })?,
                );
                let sty = format!("{{ i1, {tt}, {et} }}");
                let tag = self.tmp();
                self.emit(&format!("{tag} = extractvalue {sty} {v}, 0"), ctx);                let ok_l = self.lbl();
                let err_l = self.lbl();
                let end_l = self.lbl();
                self.emit(
                    &format!("br i1 {tag}, label %{}, label %{}", &ok_l[1..], &err_l[1..]),
                    ctx,
                );
                ctx.terminated = true;
                self.emit_label(&ok_l);
                ctx.terminated = false;
                self.emit_raw_literal("Ok(", ctx);
                let ov = self.tmp();
                self.emit(&format!("{ov} = extractvalue {sty} {v}, 1"), ctx);
                self.print_value(&ov, &gs[0], ctx)?;
                self.emit_raw_literal(")", ctx);
                self.emit(&format!("br label %{}", &end_l[1..]), ctx);
                ctx.terminated = true;
                self.emit_label(&err_l);
                ctx.terminated = false;
                self.emit_raw_literal("Err(", ctx);
                let ev = self.tmp();
                self.emit(&format!("{ev} = extractvalue {sty} {v}, 2"), ctx);
                self.print_value(&ev, &gs[1], ctx)?;
                self.emit_raw_literal(")", ctx);
                self.emit(&format!("br label %{}", &end_l[1..]), ctx);
                ctx.terminated = true;
                self.emit_label(&end_l);
                ctx.terminated = false;
            }
            _ => {
                return self.err(line, col, "print of this type unsupported in v0.1".into());
            }
        }
        Ok(())
    }

    fn emit_print(&mut self, a: &IrE, ctx: &mut FnCtx) -> Result<(), CodegenError> {
        let line = a.line;
        let col = a.col;
        let (v, _) = self.eval(a, ctx)?;
        match &a.ty {
            SemTy::I32 => {
                let r = self.tmp();
                self.emit(&format!("{r} = sext i32 {v} to i64"), ctx);
                self.emit(&format!("call void @lang_print_i64(i64 {r})"), ctx);
            }
            SemTy::U32 => {
                let r = self.tmp();
                self.emit(&format!("{r} = zext i32 {v} to i64"), ctx);
                self.emit(&format!("call void @lang_print_i64(i64 {r})"), ctx);
            }
            SemTy::I64 | SemTy::U64 => {
                self.emit(&format!("call void @lang_print_i64(i64 {v})"), ctx);
            }
            SemTy::F32 => {
                let r = self.tmp();
                self.emit(&format!("{r} = fpext float {v} to double"), ctx);
                self.emit(&format!("call void @lang_print_f64(double {r})"), ctx);
            }
            SemTy::F64 => {
                self.emit(&format!("call void @lang_print_f64(double {v})"), ctx);
            }
            SemTy::Bool => {
                self.emit(&format!("call void @lang_print_bool(i1 {v})"), ctx);
            }
            SemTy::Char => {
                self.emit(&format!("call void @lang_print_char(i32 {v})"), ctx);
            }
            SemTy::Str => {
                let p = self.tmp();
                self.emit(&format!("{p} = extractvalue {{ ptr, i64 }} {v}, 0"), ctx);
                let l = self.tmp();
                self.emit(&format!("{l} = extractvalue {{ ptr, i64 }} {v}, 1"), ctx);
                self.emit(&format!("call void @lang_print_str(ptr {p}, i64 {l})"), ctx);
            }
            SemTy::Struct(_)
            | SemTy::Enum(_, _)
            | SemTy::Generic(..)
            | SemTy::Ptr(_)
            | SemTy::Ref { .. } => {
                self.print_value(&v, &a.ty, ctx)?;
                self.emit(&format!("call void @lang_print_nl()"), ctx);
            }
            _ => return self.err(line, col, "print of this type unsupported in v0.1".into()),
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn binop(
        &mut self,
        op: &BinOp,
        lhs: &IrE,
        rhs: &IrE,
        t: &SemTy,
        line: usize,
        col: usize,
        ctx: &mut FnCtx,
    ) -> Result<(String, SemTy), CodegenError> {
        // 論理演算は短絡評価で出す。
        if matches!(op, BinOp::Or | BinOp::And) {
            let (lv, _) = self.eval(lhs, ctx)?;
            let tmp = self.tmp();
            self.emit(&format!("{tmp} = alloca i1"), ctx);
            let rhs_l = self.lbl();
            let merge_l = self.lbl();
            if matches!(op, BinOp::Or) {
                self.emit(&format!("store i1 true, ptr {tmp}"), ctx);
                self.emit(
                    &format!("br i1 {lv}, label %{}, label %{}", &merge_l[1..], &rhs_l[1..]),
                    ctx,
                );
            } else {
                self.emit(&format!("store i1 false, ptr {tmp}"), ctx);
                self.emit(
                    &format!("br i1 {lv}, label %{}, label %{}", &rhs_l[1..], &merge_l[1..]),
                    ctx,
                );
            }
            ctx.terminated = true;
            self.emit_label(&rhs_l);
            ctx.terminated = false;
            let (rv, _) = self.eval(rhs, ctx)?;
            self.emit(&format!("store i1 {rv}, ptr {tmp}"), ctx);
            self.emit(&format!("br label %{}", &merge_l[1..]), ctx);
            ctx.terminated = true;
            self.emit_label(&merge_l);
            ctx.terminated = false;
            let r = self.tmp();
            self.emit(&format!("{r} = load i1, ptr {tmp}"), ctx);
            return Ok((r, t.clone()));
        }
        let (lv, lt) = self.eval(lhs, ctx)?;
        let (rv, _) = self.eval(rhs, ctx)?;
        let llt = val_ty(&lt).map_err(|e| CodegenError { line, col, msg: e.msg })?;
        let r = self.tmp();
        let ins: String = match op {
            BinOp::Add => {
                if is_float(&lt) {
                    format!("fadd {llt} {lv}, {rv}")
                } else {
                    format!("add {llt} {lv}, {rv}")
                }
            }
            BinOp::Sub => {
                if is_float(&lt) {
                    format!("fsub {llt} {lv}, {rv}")
                } else {
                    format!("sub {llt} {lv}, {rv}")
                }
            }
            BinOp::Mul => {
                if is_float(&lt) {
                    format!("fmul {llt} {lv}, {rv}")
                } else {
                    format!("mul {llt} {lv}, {rv}")
                }
            }
            BinOp::Div => {
                if is_float(&lt) {
                    format!("fdiv {llt} {lv}, {rv}")
                } else if is_unsigned(&lt) {
                    format!("udiv {llt} {lv}, {rv}")
                } else {
                    format!("sdiv {llt} {lv}, {rv}")
                }
            }
            BinOp::Mod => {
                if is_float(&lt) {
                    format!("frem {llt} {lv}, {rv}")
                } else if is_unsigned(&lt) {
                    format!("urem {llt} {lv}, {rv}")
                } else {
                    format!("srem {llt} {lv}, {rv}")
                }
            }
            BinOp::Eq => {
                if is_float(&lt) {
                    format!("fcmp oeq {llt} {lv}, {rv}")
                } else {
                    format!("icmp eq {llt} {lv}, {rv}")
                }
            }
            BinOp::Ne => {
                if is_float(&lt) {
                    format!("fcmp one {llt} {lv}, {rv}")
                } else {
                    format!("icmp ne {llt} {lv}, {rv}")
                }
            }
            BinOp::Lt => {
                if is_float(&lt) {
                    format!("fcmp olt {llt} {lv}, {rv}")
                } else if is_unsigned(&lt) {
                    format!("icmp ult {llt} {lv}, {rv}")
                } else {
                    format!("icmp slt {llt} {lv}, {rv}")
                }
            }
            BinOp::Gt => {
                if is_float(&lt) {
                    format!("fcmp ogt {llt} {lv}, {rv}")
                } else if is_unsigned(&lt) {
                    format!("icmp ugt {llt} {lv}, {rv}")
                } else {
                    format!("icmp sgt {llt} {lv}, {rv}")
                }
            }
            BinOp::Le => {
                if is_float(&lt) {
                    format!("fcmp ole {llt} {lv}, {rv}")
                } else if is_unsigned(&lt) {
                    format!("icmp ule {llt} {lv}, {rv}")
                } else {
                    format!("icmp sle {llt} {lv}, {rv}")
                }
            }
            BinOp::Ge => {
                if is_float(&lt) {
                    format!("fcmp oge {llt} {lv}, {rv}")
                } else if is_unsigned(&lt) {
                    format!("icmp uge {llt} {lv}, {rv}")
                } else {
                    format!("icmp sge {llt} {lv}, {rv}")
                }
            }
            BinOp::Or | BinOp::And => unreachable!(),
        };
        self.emit(&format!("{r} = {ins}"), ctx);
        Ok((r, t.clone()))
    }

    fn emit_stmt(
        &mut self,
        s: &IrS,
        dest: Option<&String>,
        ret_llvm: &str,
        ctx: &mut FnCtx,
    ) -> Result<(), CodegenError> {
        let line = s.line;
        let col = s.col;
        match &s.node {
            IrSNode::Let {
                mutable: _,
                name,
                ty,
                init,
            } => {
                let (v, _) = self.eval(init, ctx)?;
                let lt = val_ty(ty).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                let slot = self.tmp();
                self.emit(&format!("{slot} = alloca {lt}"), ctx);
                self.emit(&format!("store {lt} {v}, ptr {slot}"), ctx);
                ctx.vars.insert(name.clone(), (ty.clone(), slot));
                Ok(())
            }
            IrSNode::Assign { target, value } => {
                let (v, vt) = self.eval(value, ctx)?;
                let a = self.addr_of(target, ctx)?;
                let lt = val_ty(&vt).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                self.emit(&format!("store {lt} {v}, ptr {a}"), ctx);
                Ok(())
            }
            IrSNode::Law { cond, src } => {
                let (v, _) = self.eval(cond, ctx)?;
                let ok_l = self.lbl();
                let trap_l = self.lbl();
                self.emit(&format!("; law: {src}"), ctx);
                self.emit(&format!("br i1 {v}, label %{}, label %{}", &ok_l[1..], &trap_l[1..]), ctx);
                self.emit_label(&trap_l);
                self.emit("call void @llvm.trap()", ctx);
                self.emit("unreachable", ctx);
                ctx.terminated = true;
                self.emit_label(&ok_l);
                ctx.terminated = false;
                Ok(())
            }
            IrSNode::Unsafe(b) | IrSNode::ParBlock(b) | IrSNode::Block(b) => {
                self.emit_block(b, dest, ret_llvm, ctx)
            }
            IrSNode::ParFor { var, range, body } => self.emit_par_for(var, range, body, ctx),
            IrSNode::For { var, range, body } => self.emit_for(var, range, body, ctx),
            IrSNode::While { cond, body } => {
                let cond_l = self.lbl();
                let body_l = self.lbl();
                let end_l = self.lbl();
                self.emit(&format!("br label %{}", &cond_l[1..]), ctx);
                self.emit_label(&cond_l);
                let (c, _) = self.eval(cond, ctx)?;
                self.emit(
                    &format!("br i1 {c}, label %{}, label %{}", &body_l[1..], &end_l[1..]),
                    ctx,
                );
                ctx.terminated = true;
                self.emit_label(&body_l);
                ctx.terminated = false;
                self.emit_block(body, None, ret_llvm, ctx)?;
                self.ensure_live(ctx);
                self.emit(&format!("br label %{}", &cond_l[1..]), ctx);
                ctx.terminated = true;
                self.emit_label(&end_l);
                ctx.terminated = false;
                Ok(())
            }
            IrSNode::If { cond, then, els } => {
                let (c, _) = self.eval(cond, ctx)?;
                let then_l = self.lbl();
                let els_l = self.lbl();
                let merge_l = self.lbl();
                match els {
                    Some(_) => self.emit(
                        &format!("br i1 {c}, label %{}, label %{}", &then_l[1..], &els_l[1..]),
                        ctx,
                    ),
                    None => self.emit(
                        &format!("br i1 {c}, label %{}, label %{}", &then_l[1..], &merge_l[1..]),
                        ctx,
                    ),
                }
                ctx.terminated = true;
                self.emit_label(&then_l);
                ctx.terminated = false;
                let saved = ctx.vars.clone();
                self.emit_block(then, dest, ret_llvm, ctx)?;
                let then_term = ctx.terminated;
                if !then_term {
                    self.emit(&format!("br label %{}", &merge_l[1..]), ctx);
                    ctx.terminated = true;
                }
                ctx.vars = saved.clone();
                let els_term = match els {
                    Some(b) => {
                        self.emit_label(&els_l);
                        ctx.terminated = false;
                        self.emit_block(b, dest, ret_llvm, ctx)?;
                        let t = ctx.terminated;
                        if !t {
                            self.emit(&format!("br label %{}", &merge_l[1..]), ctx);
                            ctx.terminated = true;
                        }
                        t
                    }
                    None => false,
                };
                ctx.vars = saved;
                if then_term && els_term {
                    ctx.terminated = true;
                } else {
                    self.emit_label(&merge_l);
                    ctx.terminated = false;
                }
                Ok(())
            }
            IrSNode::Return(v) => {
                if ctx.is_main {
                    if let Some(e) = v {
                        let _ = self.eval(e, ctx)?;
                    }
                    self.emit("ret i32 0", ctx);
                } else if let Some(e) = v {
                    let (ov, _) = self.eval(e, ctx)?;
                    self.emit(&format!("ret {ret_llvm} {ov}"), ctx);
                } else {
                    self.emit(&format!("ret {ret_llvm}"), ctx);
                }
                ctx.terminated = true;
                Ok(())
            }
            IrSNode::Expr(e) => {
                let (v, vt) = self.eval(e, ctx)?;
                if let Some(d) = dest {
                    let lt = val_ty(&vt).map_err(|e| CodegenError { line, col, msg: e.msg })?;
                    self.emit(&format!("store {lt} {v}, ptr {d}"), ctx);
                }
                Ok(())
            }
        }
    }

    /// par for を実装する。
    ///
    /// 方針 (SPEC 6節 / PLAN 10節): 本体は別関数 `void @par_body_N(i32, ptr)` に
    /// 引き上げ、`lang_par_for(lo, hi, @par_body_N, ctx)` に渡す。安全性は通常の
    /// borrow checker が担保し、runtime は実行のみ擔う。
    ///
    /// v0.2 Phase 2: キャプチャは ctx 構造体で渡す。共有参照 `&T` と Copy型の読み取りは
    /// 並列化を許可する。排他参照 `&mut T` のキャプチャはPLAN 10.1に従い安全側で
    /// 逐次フォールバックする。
    fn emit_par_for(
        &mut self,
        var: &str,
        range: &IrE,
        body: &IrBlock,
        ctx: &mut FnCtx,
    ) -> Result<(), CodegenError> {
        let line = range.line;
        let col = range.col;
        let (lv, lt, hv) = match &range.node {
            IrENode::Range { lo, hi } => {
                let (lv, lt) = self.eval(lo, ctx)?;
                let (hv, _) = self.eval(hi, ctx)?;
                (lv, lt, hv)
            }
            _ => return self.err(line, col, "par for needs range".into()),
        };
        let llt = val_ty(&lt).map_err(|e| CodegenError { line, col, msg: e.msg })?;

        // キャプチャされた外側変数を (名前, 型) で列挙する。
        let names = self.collect_free_vars(body, var, ctx);
        let mut caps: Vec<(String, SemTy)> = Vec::new();
        let mut has_excl = false;
        for n in &names {
            if let Some((ty, _)) = ctx.vars.get(n).cloned() {
                if matches!(ty, SemTy::Ref { exclusive: true, .. }) {
                    has_excl = true;
                }
                caps.push((n.clone(), ty));
            }
        }
        // 排他参照のキャプチャは安全側として逐次フォールバック (PLAN 10.1)。
        if has_excl {
            self.par_trace(&format!(
                "par for {}: sequential (排他参照 &mut をキャプチャ)",
                var
            ));
            return self.emit_for(var, range, body, ctx);
        }

        // Phase 3: 副作用解析 (PLAN 10.2)。並列安全と証明できなければ逐次に落とす。
        // 「並列化できる」と「実際に並列化する」は別 (PLAN 10.3)。ここが安全性側の関門。
        let eff = self.body_effect(body);
        if !eff.parallel_safe() {
            self.par_trace(&format!(
                "par for {}: sequential (効果 {} は並列安全でない)",
                var,
                eff.label()
            ));
            return self.emit_for(var, range, body, ctx);
        }
        self.par_trace(&format!(
            "par for {}: parallel (効果 {} は並列安全)",
            var,
            eff.label()
        ));

        let n = self.par_n;
        self.par_n += 1;
        let fname = format!("@par_body_{n}");

        // ctx 構造体の型定義 (キャプチャ個の ptr)。
        let ctx_ty = if caps.is_empty() {
            String::new()
        } else {
            let tag = format!("%S.par_ctx_{n}");
            let fields = vec!["ptr"; caps.len()].join(", ");
            self.extra_types
                .push(format!("{tag} = type {{ {fields} }}\n"));
            tag
        };

        // 本体を別のバッファで組み立てる。
        let saved_out = std::mem::take(&mut self.out);
        let mut inner = FnCtx {
            vars: HashMap::new(),
            terminated: false,
            ret: SemTy::Unit,
            is_main: false,
        };
        self.out
            .push_str(&format!("define void {fname}(i32 %par_i, ptr %par_ctx) {{\n"));
        self.emit_label("%par_entry");

        let r = (|| -> Result<(), CodegenError> {
            // 反復変数を引数に束縛する。
            let islot = self.tmp();
            self.emit(&format!("{islot} = alloca {llt}"), &mut inner);
            self.emit(&format!("store {llt} %par_i, ptr {islot}"), &mut inner);
            inner.vars.insert(var.to_string(), (lt.clone(), islot));

            // キャプチャ変数を ctx から復元する。ctx の各要素は元のallocaのアドレス。
            for (i, (cname, cty)) in caps.iter().enumerate() {
                let p = self.tmp();
                self.emit(
                    &format!(
                        "{p} = getelementptr inbounds {ctx_ty}, ptr %par_ctx, i32 0, i32 {i}"
                    ),
                    &mut inner,
                );
                let addr = self.tmp();
                self.emit(&format!("{addr} = load ptr, ptr {p}"), &mut inner);
                // addr をそのまま変数のスロットとして使う (型は元のもの)。
                inner
                    .vars
                    .insert(cname.clone(), (cty.clone(), addr));
            }
            self.emit_block(body, None, "", &mut inner)
        })();

        if !inner.terminated {
            self.emit("ret void", &mut inner);
        }
        self.out.push_str("}\n\n");
        let body_txt = std::mem::replace(&mut self.out, saved_out);
        if let Err(e) = r {
            self.out = body_txt;
            return Err(e);
        }
        self.pending.push_str(&body_txt);

        // 呼び出し側で ctx を構築する。
        let ctx_val = if caps.is_empty() {
            "null".to_string()
        } else {
            let slot = self.tmp();
            self.emit(&format!("{slot} = alloca {ctx_ty}"), ctx);
            for (i, (cname, _)) in caps.iter().enumerate() {
                let addr = ctx.vars.get(cname).cloned().map(|(_, a)| a);
                if let Some(addr) = addr {
                    let p = self.tmp();
                    self.emit(
                        &format!(
                            "{p} = getelementptr inbounds {ctx_ty}, ptr {slot}, i32 0, i32 {i}"
                        ),
                        ctx,
                    );
                    self.emit(&format!("store ptr {addr}, ptr {p}"), ctx);
                }
            }
            slot
        };
        self.emit(
            &format!(
                "call void @lang_par_for({llt} {lv}, {llt} {hv}, ptr {fname}, ptr {ctx_val})"
            ),
            ctx,
        );
        Ok(())
    }

    /// 並列化判断の診断を stderr に出す (LANG_PAR_TRACE=1 で有効)。
    ///
    /// PLAN 10.3「並列化できる」=「実際に並列化する」にあたらず、4段階判定の
    /// うち安全性段階がどの判定だったか可視化できるようにする。
    fn par_trace(&self, msg: &str) {
        if std::env::var("LANG_PAR_TRACE").as_deref() == Ok("1") {
            eprintln!("[par] {msg}");
        }
    }

    /// par 本体全体の副作用を合成する (Phase 3)。
    ///
    /// 直接の式だけでなく、本体が呼ぶ関数すべての効果を推移的に合算する。
    /// 判定は安全側: 合算結果が並列安全でなければ逐次フォールバックする。
    fn body_effect(&self, b: &IrBlock) -> Effect {
        fn scan_e(e: &IrE, effs: &HashMap<String, Effect>, acc: &mut Effect) {
            match &e.node {
                IrENode::Call { func, args } => {
                    for a in args {
                        scan_e(a, effs, acc);
                    }
                    // 未知の関数は並列安全とみなさない (安全側)。
                    let e = if func == "print" {
                        Effect::Io
                    } else {
                        effs.get(func).copied().unwrap_or(Effect::Unknown)
                    };
                    *acc = acc.merge(e);
                }
                IrENode::Print(_) => *acc = acc.merge(Effect::Io),
                IrENode::Field { base, .. } => scan_e(base, effs, acc),
                IrENode::Deref(_) | IrENode::Propagate(_) => {
                    *acc = acc.merge(Effect::ReadOnly)
                }
                IrENode::Unary { expr, .. } => scan_e(expr, effs, acc),
                IrENode::Binary { lhs, rhs, .. } => {
                    scan_e(lhs, effs, acc);
                    scan_e(rhs, effs, acc);
                }
                IrENode::StructLit { fields, .. } => {
                    for (_, v) in fields {
                        scan_e(v, effs, acc);
                    }
                }
                IrENode::Range { lo, hi } => {
                    scan_e(lo, effs, acc);
                    scan_e(hi, effs, acc);
                }
                IrENode::Borrow { expr, .. } => scan_e(expr, effs, acc),
                IrENode::Ok(x) | IrENode::Err(x) => scan_e(x, effs, acc),
                IrENode::EnumCons { args, .. } => {
                    for a in args {
                        scan_e(a, effs, acc);
                    }
                }
                IrENode::Match { scrutinee, arms } => {
                    scan_e(scrutinee, effs, acc);
                    for (_, body) in arms {
                        scan_b(body, effs, acc);
                    }
                }
                _ => {}
            }
        }
        fn scan_s(s: &IrS, effs: &HashMap<String, Effect>, acc: &mut Effect) {
            match &s.node {
                IrSNode::Let { init, .. } => scan_e(init, effs, acc),
                IrSNode::Assign { target, value } => {
                    // 生ポインタ/参照外しへの書き込みは GlobalMutation。
                    if target_root_is_deref(target) {
                        *acc = acc.merge(Effect::GlobalMutation);
                    }
                    scan_e(target, effs, acc);
                    scan_e(value, effs, acc);
                }
                IrSNode::Law { cond, .. } => scan_e(cond, effs, acc),
                IrSNode::Unsafe(_) => *acc = acc.merge(Effect::GlobalMutation),
                IrSNode::Block(b) | IrSNode::ParBlock(b) => scan_b(b, effs, acc),
                IrSNode::For { body, .. } | IrSNode::ParFor { body, .. } => {
                    scan_b(body, effs, acc)
                }
                IrSNode::While { cond, body } => {
                    scan_e(cond, effs, acc);
                    scan_b(body, effs, acc);
                }
                IrSNode::If { cond, then, els } => {
                    scan_e(cond, effs, acc);
                    scan_b(then, effs, acc);
                    if let Some(b) = els {
                        scan_b(b, effs, acc);
                    }
                }
                IrSNode::Return(v) => {
                    if let Some(e) = v {
                        scan_e(e, effs, acc);
                    }
                }
                IrSNode::Expr(e) => scan_e(e, effs, acc),
            }
        }
        fn scan_b(b: &IrBlock, effs: &HashMap<String, Effect>, acc: &mut Effect) {
            for s in &b.stmts {
                scan_s(s, effs, acc);
            }
        }
        fn target_root_is_deref(e: &IrE) -> bool {
            match &e.node {
                IrENode::Deref(_) => true,
                IrENode::Field { base, .. } => target_root_is_deref(base),
                _ => false,
            }
        }
        let mut acc = Effect::Pure;
        scan_b(b, &self.fn_effects, &mut acc);
        acc
    }

    /// ブロックが束縛変数以外で外側スコープの変数を参照する場合、その名前一覧を返す。
    fn collect_free_vars(&self, b: &IrBlock, bound: &str, ctx: &FnCtx) -> Vec<String> {
        fn scan_e(
            e: &IrE,
            bound: &str,
            outer: &HashMap<String, (SemTy, String)>,
            out: &mut Vec<String>,
        ) {
            match &e.node {
                IrENode::Var(n) => {
                    if n != bound && outer.contains_key(n) && !out.contains(n) {
                        out.push(n.clone());
                    }
                }
                IrENode::Field { base, .. } => scan_e(base, bound, outer, out),
                IrENode::Deref(x) | IrENode::Propagate(x) => scan_e(x, bound, outer, out),
                IrENode::Unary { expr, .. } => scan_e(expr, bound, outer, out),
                IrENode::Binary { lhs, rhs, .. } => {
                    scan_e(lhs, bound, outer, out);
                    scan_e(rhs, bound, outer, out);
                }
                IrENode::Call { args, .. } | IrENode::Print(args) => {
                    for a in args {
                        scan_e(a, bound, outer, out);
                    }
                }
                IrENode::StructLit { fields, .. } => {
                    for (_, v) in fields {
                        scan_e(v, bound, outer, out);
                    }
                }
                IrENode::Range { lo, hi } => {
                    scan_e(lo, bound, outer, out);
                    scan_e(hi, bound, outer, out);
                }
                IrENode::Borrow { expr, .. } => scan_e(expr, bound, outer, out),
                IrENode::Ok(x) | IrENode::Err(x) => scan_e(x, bound, outer, out),
                IrENode::EnumCons { args, .. } => {
                    for a in args {
                        scan_e(a, bound, outer, out);
                    }
                }
                // match arm の束縛は追跡しない。外側変数と同名なら ctx に余分に
                // 入るだけ (hoisted fn 側で arm 束縛が shadow するため無害)。
                IrENode::Match { scrutinee, arms } => {
                    scan_e(scrutinee, bound, outer, out);
                    for (_, body) in arms {
                        // arm 内の束縛は専用 shadow に捨てる (外側 capture 判定に混ぜない)。
                        // 余分な capture が残っても hoisted 先で shadow されるため無害。
                        let mut dummy = Vec::new();
                        scan_b(body, bound, outer, &mut dummy, out);
                    }
                }
                _ => {}
            }
        }
        fn scan_s(
            s: &IrS,
            bound: &str,
            outer: &HashMap<String, (SemTy, String)>,
            shadow: &mut Vec<String>,
            out: &mut Vec<String>,
        ) {
            match &s.node {
                IrSNode::Let { name, init, .. } => {
                    scan_e(init, bound, outer, out);
                    shadow.push(name.clone());
                }
                IrSNode::Assign { target, value } => {
                    scan_e(target, bound, outer, out);
                    scan_e(value, bound, outer, out);
                }
                IrSNode::Law { cond, .. } => scan_e(cond, bound, outer, out),
                IrSNode::Unsafe(b) | IrSNode::ParBlock(b) | IrSNode::Block(b) => {
                    scan_b(b, bound, outer, shadow, out)
                }
                IrSNode::While { cond, body } => {
                    scan_e(cond, bound, outer, out);
                    scan_b(body, bound, outer, shadow, out);
                }
                IrSNode::If { cond, then, els } => {
                    scan_e(cond, bound, outer, out);
                    scan_b(then, bound, outer, shadow, out);
                    if let Some(b) = els {
                        scan_b(b, bound, outer, shadow, out);
                    }
                }
                IrSNode::For { body, .. } | IrSNode::ParFor { body, .. } => {
                    scan_b(body, bound, outer, shadow, out)
                }
                IrSNode::Return(v) => {
                    if let Some(e) = v {
                        scan_e(e, bound, outer, out);
                    }
                }
                IrSNode::Expr(e) => scan_e(e, bound, outer, out),
            }
        }
        fn scan_b(
            b: &IrBlock,
            bound: &str,
            outer: &HashMap<String, (SemTy, String)>,
            shadow: &mut Vec<String>,
            out: &mut Vec<String>,
        ) {
            let mut local = shadow.clone();
            for s in &b.stmts {
                scan_s(s, bound, outer, &mut local, out);
            }
        }
        let outer = ctx.vars.clone();
        let mut out = Vec::new();
        let mut shadow = Vec::new();
        scan_b(b, bound, &outer, &mut shadow, &mut out);
        // ブロック内で束縛された名前を外側候補から除く (シャドーイング)。
        out.retain(|n| !shadow.contains(n));
        out
    }

    fn emit_for(
        &mut self,
        var: &str,
        range: &IrE,
        body: &IrBlock,
        ctx: &mut FnCtx,
    ) -> Result<(), CodegenError> {
        let line = range.line;
        let col = range.col;
        let (lv, lt, hv) = match &range.node {
            IrENode::Range { lo, hi } => {
                let (lv, lt) = self.eval(lo, ctx)?;
                let (hv, _) = self.eval(hi, ctx)?;
                (lv, lt, hv)
            }
            _ => return self.err(line, col, "for needs range".into()),
        };
        let llt = val_ty(&lt).map_err(|e| CodegenError { line, col, msg: e.msg })?;
        let slot = self.tmp();
        self.emit(&format!("{slot} = alloca {llt}"), ctx);
        self.emit(&format!("store {llt} {lv}, ptr {slot}"), ctx);
        let saved = ctx.vars.clone();
        ctx.vars.insert(var.to_string(), (lt.clone(), slot.clone()));
        let cond_l = self.lbl();
        let body_l = self.lbl();
        let end_l = self.lbl();
        self.emit(&format!("br label %{}", &cond_l[1..]), ctx);
        self.emit_label(&cond_l);
        let cur = self.tmp();
        self.emit(&format!("{cur} = load {llt}, ptr {slot}"), ctx);
        let cc = self.tmp();
        let cmp = if is_unsigned(&lt) { "ult" } else { "slt" };
        self.emit(&format!("{cc} = icmp {cmp} {llt} {cur}, {hv}"), ctx);
        self.emit(
            &format!("br i1 {cc}, label %{}, label %{}", &body_l[1..], &end_l[1..]),
            ctx,
        );
        ctx.terminated = true;
        self.emit_label(&body_l);
        ctx.terminated = false;
        self.emit_block(body, None, "", ctx)?;
        self.ensure_live(ctx);
        let cur2 = self.tmp();
        self.emit(&format!("{cur2} = load {llt}, ptr {slot}"), ctx);
        let nxt = self.tmp();
        self.emit(&format!("{nxt} = add {llt} {cur2}, 1"), ctx);
        self.emit(&format!("store {llt} {nxt}, ptr {slot}"), ctx);
        self.emit(&format!("br label %{}", &cond_l[1..]), ctx);
        ctx.terminated = true;
        self.emit_label(&end_l);
        ctx.terminated = false;
        ctx.vars = saved;
        Ok(())
    }

    fn emit_block(
        &mut self,
        b: &IrBlock,
        dest: Option<&String>,
        ret_llvm: &str,
        ctx: &mut FnCtx,
    ) -> Result<(), CodegenError> {
        let saved = ctx.vars.clone();
        let n = b.stmts.len();
        for (i, s) in b.stmts.iter().enumerate() {
            self.ensure_live(ctx);
            let d = if i + 1 == n { dest } else { None };
            self.emit_stmt(s, d, ret_llvm, ctx)?;
        }
        ctx.vars = saved;
        Ok(())
    }

    fn emit_fn(&mut self, f: &IrFn) -> Result<(), CodegenError> {
        let is_main = f.name == "main" && f.params.is_empty();
        let ret_llvm = if is_main {
            "i32".to_string()
        } else {
            match &f.ret {
                SemTy::Unit => "void".to_string(),
                _ => val_ty(&f.ret).map_err(|e| CodegenError {
                    line: 0,
                    col: 0,
                    msg: e.msg,
                })?,
            }
        };
        let mut ps = Vec::new();
        for (i, (_, pt)) in f.params.iter().enumerate() {
            let lt = val_ty(pt).map_err(|e| CodegenError {
                line: 0,
                col: 0,
                msg: e.msg,
            })?;
            ps.push(format!("{lt} %a{i}"));
        }
        self.out
            .push_str(&format!("define {ret_llvm} @{}({}) {{\n", f.name, ps.join(", ")));
        self.emit_label("%entry");
        let mut ctx = FnCtx {
            vars: HashMap::new(),
            terminated: false,
            ret: f.ret.clone(),
            is_main,
        };
        for (i, (pname, pt)) in f.params.iter().enumerate() {
            let lt = val_ty(pt).map_err(|e| CodegenError {
                line: 0,
                col: 0,
                msg: e.msg,
            })?;
            let slot = self.tmp();
            self.emit(&format!("{slot} = alloca {lt}"), &mut ctx);
            self.emit(&format!("store {lt} %a{i}, ptr {slot}"), &mut ctx);
            ctx.vars.insert(pname.clone(), (pt.clone(), slot));
        }
        if ret_llvm != "void" && !(is_main) {
            let tmp = self.tmp();
            self.emit(&format!("{tmp} = alloca {ret_llvm}"), &mut ctx);
            let rl = ret_llvm.clone();
            self.emit_block(&f.body, Some(&tmp), &rl, &mut ctx)?;
            if !ctx.terminated {
                let r = self.tmp();
                self.emit(&format!("{r} = load {rl} , ptr {tmp}").replace(" ,", ","), &mut ctx);
                self.emit(&format!("ret {rl} {r}"), &mut ctx);
            }
        } else {
            let rl = ret_llvm.clone();
            self.emit_block(&f.body, None, &rl, &mut ctx)?;
            if !ctx.terminated {
                if is_main {
                    self.emit("ret i32 0", &mut ctx);
                } else {
                    self.emit("ret void", &mut ctx);
                }
            }
        }
        self.out.push_str("}\n\n");
        Ok(())
    }
}

/// Lang IRからLLVM IRテキストを生成する。
pub fn emit_llvm(prog: &IrProgram) -> Result<String, CodegenError> {
    let mut g = Codegen::new(prog);
    let mut head = String::new();
    head.push_str("declare void @lang_print_i64(i64)\n");
    head.push_str("declare void @lang_print_f64(double)\n");
    head.push_str("declare void @lang_print_bool(i1)\n");
    head.push_str("declare void @lang_print_char(i32)\n");
    head.push_str("declare void @lang_print_str(ptr, i64)\n");
    head.push_str("declare void @lang_print_raw(ptr, i64)\n");
    head.push_str("declare void @lang_print_nl()\n");
    head.push_str("declare void @lang_print_i64_raw(i64)\n");
    head.push_str("declare void @lang_print_f64_raw(double)\n");
    head.push_str("declare void @lang_print_bool_raw(i1)\n");
    head.push_str("declare void @lang_print_char_raw(i32)\n");
    head.push_str("declare void @lang_par_for(i32, i32, ptr, ptr)\n");
    head.push_str("declare void @llvm.trap()\n\n");
    let mut names: Vec<&String> = prog.structs.keys().collect();
    names.sort();
    for n in names {
        let fs = &prog.structs[n];
        let mut ts = Vec::new();
        for (_, t) in fs {
            ts.push(val_ty(t).map_err(|e| CodegenError {
                line: 0,
                col: 0,
                msg: e.msg,
            })?);
        }
        head.push_str(&format!("{} = type {{ {} }}\n", struct_tag(n), ts.join(", ")));
    }
    // enum 単相化: プログラム中の全 Enum 使用を集め、具象ごとに定義を出す。
    // 非ジェネリック (引数なし) も同一経路。
    fn collect_enum_uses(prog: &IrProgram) -> Vec<(String, Vec<SemTy>)> {
        fn collect_ty(t: &SemTy, out: &mut Vec<(String, Vec<SemTy>)>) {
            match t {
                SemTy::Enum(n, args) => {
                    if !out.iter().any(|(m, a)| m == n && a == args) {
                        out.push((n.clone(), args.clone()));
                    }
                    for a in args {
                        collect_ty(a, out);
                    }
                }
                SemTy::Ref { inner, .. } | SemTy::Ptr(inner) => collect_ty(inner, out),
                SemTy::Generic(_, args) => {
                    for a in args {
                        collect_ty(a, out);
                    }
                }
                SemTy::Range(a, b) => {
                    collect_ty(a, out);
                    collect_ty(b, out);
                }
                _ => {}
            }
        }
        fn walk_pat(p: &IrPattern, out: &mut Vec<(String, Vec<SemTy>)>) {
            match p {
                IrPattern::Bind(_, t) => collect_ty(t, out),
                IrPattern::Variant { sub, .. } => {
                    for s in sub {
                        walk_pat(s, out);
                    }
                }
                _ => {}
            }
        }
        fn walk_e(e: &IrE, out: &mut Vec<(String, Vec<SemTy>)>) {
            collect_ty(&e.ty, out);
            match &e.node {
                IrENode::Call { args, .. } | IrENode::Print(args) => {
                    for a in args {
                        walk_e(a, out);
                    }
                }
                IrENode::Field { base, .. }
                | IrENode::Deref(base)
                | IrENode::Propagate(base)
                | IrENode::Unary { expr: base, .. } => walk_e(base, out),
                IrENode::Binary { lhs, rhs, .. } | IrENode::Range { lo: lhs, hi: rhs } => {
                    walk_e(lhs, out);
                    walk_e(rhs, out);
                }
                IrENode::StructLit { fields, .. } => {
                    for (_, v) in fields {
                        walk_e(v, out);
                    }
                }
                IrENode::EnumCons { args, .. } => {
                    for a in args {
                        walk_e(a, out);
                    }
                }
                IrENode::Match { scrutinee, arms } => {
                    walk_e(scrutinee, out);
                    for (pat, body) in arms {
                        walk_pat(pat, out);
                        walk_b(body, out);
                    }
                }
                IrENode::Borrow { expr, .. } | IrENode::Ok(expr) | IrENode::Err(expr) => {
                    walk_e(expr, out);
                }
                _ => {}
            }
        }
        fn walk_b(b: &IrBlock, out: &mut Vec<(String, Vec<SemTy>)>) {
            for s in &b.stmts {
                match &s.node {
                    IrSNode::Let { ty, init, .. } => {
                        collect_ty(ty, out);
                        walk_e(init, out);
                    }
                    IrSNode::Assign { target, value } => {
                        walk_e(target, out);
                        walk_e(value, out);
                    }
                    IrSNode::Law { cond, .. } => walk_e(cond, out),
                    IrSNode::Unsafe(b) | IrSNode::ParBlock(b) | IrSNode::Block(b) => {
                        walk_b(b, out)
                    }
                    IrSNode::ParFor { range, body, .. } | IrSNode::For { range, body, .. } => {
                        walk_e(range, out);
                        walk_b(body, out);
                    }
                    IrSNode::While { cond, body } => {
                        walk_e(cond, out);
                        walk_b(body, out);
                    }
                    IrSNode::If { cond, then, els } => {
                        walk_e(cond, out);
                        walk_b(then, out);
                        if let Some(b) = els {
                            walk_b(b, out);
                        }
                    }
                    IrSNode::Return(v) => {
                        if let Some(e) = v {
                            walk_e(e, out);
                        }
                    }
                    IrSNode::Expr(e) => walk_e(e, out),
                }
            }
        }
        let mut out = Vec::new();
        for (_, fs) in &prog.structs {
            for (_, t) in fs {
                collect_ty(t, &mut out);
            }
        }
        for def in prog.enums.values() {
            for (_, fs) in &def.variants {
                for (_, t) in fs {
                    collect_ty(t, &mut out);
                }
            }
        }
        for f in &prog.fns {
            for (_, t) in &f.params {
                collect_ty(t, &mut out);
            }
            collect_ty(&f.ret, &mut out);
            walk_b(&f.body, &mut out);
        }
        out
    }

    /// enum 定義 (`%E.Name... = type { i32 tag, payload... }`)。
    /// 型引数で具体化した単相化定義。前方参照可のため順序不問。
    fn emit_enum_def(
        head: &mut String,
        g: &Codegen,
        n: &str,
        args: &[SemTy],
    ) -> Result<(), CodegenError> {
        for a in args {
            if Codegen::has_open_ty(a) {
                return Err(CodegenError {
                    line: 0,
                    col: 0,
                    msg: format!("cannot codegen enum `{n}` with unresolved type arguments"),
                });
            }
        }
        let slots = g.enum_layout(n, args).map_err(|msg| CodegenError {
            line: 0,
            col: 0,
            msg,
        })?;
        let mut ts = vec!["i32".to_string()];
        ts.extend(slots.iter().map(|(lt, _)| lt.clone()));
        head.push_str(&format!("{} = type {{ {} }}\n", enum_ty_name(n, args), ts.join(", ")));
        Ok(())
    }

    // enum 単相化定義を使用分だけ出す (決定的順序)。
    let mut euses = collect_enum_uses(prog);
    euses.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| format!("{:?}", a.1).cmp(&format!("{:?}", b.1)))
    });
    for (n, args) in &euses {
        emit_enum_def(&mut head, &g, n, args)?;
    }
    head.push('\n');
    for f in &prog.fns {
        g.emit_fn(f)?;
    }
    // par の ctx 構造体定義は関数生成時に作られるため、型定義の直後・関数の前に置く。
    head.push('\n');
    for t in &g.extra_types {
        head.push_str(t);
    }
    let mut full = head;
    for glob in &g.globals {
        full.push_str(glob);
    }
    full.push('\n');
    full.push_str(&g.out);
    // par で引き上げた本体関数を最後に置く (LLVM は前方参照可)。
    full.push_str(&g.pending);
    Ok(full)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checker::check;
    use crate::ir::lower;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn ll(src: &str) -> String {
        let items = parse(lex(src).unwrap()).unwrap();
        check(&items).unwrap();
        emit_llvm(&lower(&items).unwrap()).unwrap()
    }

    #[test]
    fn hello_ll() {
        let s = ll("fn main()\n    print(\"hi\")\n");
        assert!(s.contains("define i32 @main()"));
        assert!(s.contains("@lang_print_str"));
        assert!(s.contains("ret i32 0"));
    }

    #[test]
    fn arith_if_ll() {
        let s = ll("fn abs(x: i32) -> i32\n    if x >= 0\n        x\n    else\n        0 - x\nfn main()\n    print(abs(5))\n");
        assert!(s.contains("icmp sge i32"));
        assert!(s.contains("br i1"));
        assert!(s.contains("call i32 @abs(i32 5)"));
    }

    #[test]
    fn borrow_gep_ll() {
        let s = ll("struct P\n    x: i32\nfn g(p: &mut P)\n    print(p.x)\nfn main()\n    let mut pt = P { x: 1 }\n    g(&mut pt)\n    print(pt.x)\n");
        assert!(s.contains("getelementptr"));
        assert!(s.contains("alloca"));
    }

    #[test]
    fn result_ll() {
        let s = ll("struct E\n    c: i32\nfn f(x: i32) -> Result[i32, E]\n    if x == 0\n        return Err(E { c: 1 })\n    Ok(x)\nfn g(x: i32) -> Result[i32, E]\n    let y = f(x)?\n    Ok(y)\nfn main()\n    print(1)\n");
        assert!(s.contains("insertvalue"));
        assert!(s.contains("extractvalue"));
    }

    #[test]
    fn law_trap_ll() {
        let s = ll("fn div(a: i32, b: i32) -> i32\n    law b != 0\n    a / b\nfn main()\n    print(div(10, 2))\n");
        assert!(s.contains("@llvm.trap()"));
        assert!(s.contains("unreachable"));
    }

    #[test]
    fn print_int_sext_ll() {
        let s = ll("fn main()\n    print(42)\n");
        assert!(s.contains("@lang_print_i64"));
        assert!(s.contains("sext"));
    }

    #[test]
    fn par_no_capture_parallel_ll() {
        // キャプチャなし -> 本体を引き上げて lang_par_for に渡す (並列化)。
        let s = ll("fn work(i: i32) -> i32\n    i * 3\nfn main()\n    par for i in 0..1000\n        print(work(i))\n");
        assert!(
            s.contains("call void @lang_par_for"),
            "no lang_par_for call"
        );
        assert!(s.contains("define void @par_body_0(i32 %par_i, ptr %par_ctx)"));
    }

    #[test]
    fn par_shared_ref_capture_parallel_ll() {
        // 共有参照 &T と Copy型の読み取りキャプチャは ctx で渡し並列化できる。
        let s = ll("struct P\n    x: i32\nfn readp(p: &P) -> i32\n    p.x\nfn work(i: i32) -> i32\n    i * 3\nfn main()\n    let k = 7\n    let pt = P { x: 5 }\n    par for i in 0..1000\n        print(k + work(i) + readp(&pt))\n");
        assert!(
            s.contains("call void @lang_par_for"),
            "shared-ref capture should stay parallel"
        );
        // ctx 構造体が定義され、渡されていること。
        assert!(s.contains("%S.par_ctx_0 = type { ptr, ptr }"), "ctx type missing");
        assert!(s.contains("i32 0, i32 0"), "ctx field 0 missing");
        assert!(s.contains("i32 0, i32 1"), "ctx field 1 missing");
    }

    #[test]
    fn ref_param_forwarded_no_double_deref_ll() {
        // 参照パラメータをそのまま別の関数へ渡す場合、eval が load を重ねてはいけない。
        // (addr_of が既に load 済み。重ねると P* を ptr-to-ptr と誤読し segfault する)
        let s = ll("struct P\n    x: i32\nfn writep(p: &mut P)\n    p.x = p.x + 1\nfn bumpwrap(p: &mut P)\n    writep(p)\nfn main()\n    let mut loc = P { x: 1 }\n    bumpwrap(&mut loc)\n    print(loc.x)\n");
        // bumpwrap の中で writep へ渡す値は、alloca からの load 一回だけ。
        let body = s
            .split("define void @bumpwrap")
            .nth(1)
            .and_then(|r| r.split("define").next())
            .expect("bumpwrap body");
        let loads = body.matches("load ptr").count();
        assert_eq!(
            loads, 1,
            "bumpwrap should load the ref exactly once, got:\n{body}"
        );
        assert!(
            !body.contains("load ptr, ptr %t8"),
            "no chained load expected"
        );
    }

    #[test]
    fn ref_field_read_still_loads_ll() {
        // 参照フィールドの値は依然 load される (Var と Field を区別すること)。
        let s = ll("struct P\n    x: i32\nfn readp(p: &P) -> i32\n    p.x\nfn main()\n    let q = P { x: 1 }\n    print(readp(&q))\n");
        assert!(s.contains("getelementptr inbounds %S.P"), "gep expected");
        assert!(s.contains("load i32"), "field value must be loaded");
    }

    #[test]
    fn par_global_mutation_body_falls_back_ll() {
        // Phase 3: &mut に書き込む関数 (GlobalMutation) を呼ぶ本体は並列化しない。
        let s = ll("struct P\n    x: i32\nfn bump(p: &mut P)\n    p.x = 1\nfn main()\n    par for i in 0..1000\n        let mut loc = P { x: i }\n        bump(&mut loc)\n        print(loc.x)\n");
        assert!(
            !s.contains("call void @lang_par_for"),
            "GlobalMutation body must fall back to sequential"
        );
        assert!(!s.contains("define void @par_body_"), "should not hoist body");
    }

    #[test]
    fn par_transitive_global_mutation_falls_back_ll() {
        // Phase 3: 推移的效应。g が GlobalMutation、f が g を呼ぶので f も不可並列。
        let s = ll("struct P\n    x: i32\nfn g(p: &mut P)\n    p.x = 1\nfn f(p: &mut P)\n    g(p)\nfn main()\n    par for i in 0..1000\n        let mut loc = P { x: i }\n        f(&mut loc)\n        print(loc.x)\n");
        assert!(
            !s.contains("call void @lang_par_for"),
            "transitive GlobalMutation must fall back"
        );
    }

    #[test]
    fn par_pure_body_still_parallel_ll() {
        // Phase 3: 純粋関数のみ呼ぶ本体は引き続き並列化される。
        let s = ll("fn work(i: i32) -> i32\n    i * 3\nfn main()\n    par for i in 0..1000\n        print(work(i))\n");
        assert!(
            s.contains("call void @lang_par_for"),
            "pure body must stay parallel"
        );
    }

    #[test]
    fn par_exclusive_ref_capture_falls_back_sequential_ll() {
        // 排他参照 &mut のキャプチャはPLAN 10.1に従い逐次フォールバックする。
        let s = ll("struct P\n    x: i32\nfn main()\n    let mut pt = P { x: 9 }\n    let r = &mut pt\n    par for i in 0..1000\n        r.x = i\n");
        assert!(
            !s.contains("call void @lang_par_for"),
            "exclusive-ref capture must fall back to sequential"
        );
    }

    #[test]
    fn generic_enum_monomorphized_ll() {
        // 型引数ごとに単相化した定義が出る。
        let s = ll("enum Option[T]\n    Some(T)\n    None\nfn f(x: Option[i32]) -> i32\n    match x {\n        Some(v) => v\n        None => 0\n    }\nfn g(x: Option[f64]) -> f64\n    match x {\n        Some(v) => v\n        None => 0\n    }\nfn main()\n    let a: Option[i32] = Option.Some(1)\n    print(f(a))\n");
        assert!(
            s.contains("%E.Option.i32 = type { i32, i32 }"),
            "i32 monomorph missing"
        );
        assert!(
            s.contains("%E.Option.f64 = type { i32, double }"),
            "f64 monomorph missing"
        );
    }

    #[test]
    fn enum_cons_match_ll() {
        // tag + inline union のレイアウト、switch dispatch。
        let s = ll("enum Shape\n    Point\n    Circle(f64)\n    Rect { w: f64, h: f64 }\nfn area(s: Shape) -> f64\n    match s {\n        Point => 0\n        Circle(r) => r\n        Rect { w, h } => w\n    }\nfn main()\n    print(area(Shape.Circle(2.0)))\n");
        assert!(
            s.contains("%E.Shape = type { i32, double, double }"),
            "enum layout missing"
        );
        assert!(s.contains("switch i32"), "tag switch missing");
        assert!(s.contains("store i32 1"), "tag store missing");
    }

    #[test]
    fn match_bool_switch_ll() {
        let s = ll("fn f(b: bool) -> i32\n    match b {\n        true => 1\n        false => 0\n    }\nfn main()\n    print(f(true))\n");
        assert!(s.contains("switch i1"), "bool switch missing");
    }

    #[test]
    fn match_int_wild_default_ll() {
        // `_` は switch の default になる。
        let s = ll("fn f(x: i32) -> i32\n    match x {\n        0 => 1\n        _ => 2\n    }\nfn main()\n    print(f(0))\n");
        assert!(s.contains("switch i32"), "int switch missing");
    }

    #[test]
    fn par_copy_capture_still_parallel_ll() {
        // Phase 2: Copy型 (i32) の読み取りキャプチャは ctx で渡し並列化できる。
        // (Phase 1 の「キャプチャがあれば逐次」から仕様を改めた)
        let s = ll("fn work(i: i32) -> i32\n    i * 3\nfn main()\n    let k = 7\n    par for i in 0..1000\n        print(k + work(i))\n");
        assert!(
            s.contains("call void @lang_par_for"),
            "Copy capture should stay parallel"
        );
        assert!(s.contains("%S.par_ctx_0 = type { ptr }"), "ctx type missing");
    }

    #[test]
    fn if_else_merge_ll() {
        // else側にもmerge分岐が必要 (fib.llの不具合の回帰)。
        let s = ll("fn f(x: i32) -> i32\n    if x > 0\n        1\n    else\n        2\nfn main()\n    print(f(1))\n");
        assert!(s.matches("br label").count() >= 2);
    }
}
