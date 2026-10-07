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
        // enum の LLVM 表現 (tag + inline union) は Phase A-3 で実装する。
        SemTy::Enum(_) => Err(bad("enum lowering lands in Phase A-3")),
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
            sigs,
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
            IrENode::Int(v) => Ok((format!("{v}"), t)),
            IrENode::Float(v) => Ok((format!("{v:?}"), t)),
            IrENode::Str(s) => {
                let r = self.str_value(s, ctx);
                Ok((r, t))
            }
            IrENode::Char(c) => Ok((format!("{}", *c as u32), t)),
            IrENode::Bool(b) => Ok((if *b { "true".into() } else { "false".into() }, t)),
            IrENode::EnumCons { .. } | IrENode::Match { .. } => {
                return self.err(line, col, "enum lowering lands in Phase A-3".into())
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
            SemTy::Struct(_) | SemTy::Generic(..) | SemTy::Ptr(_) | SemTy::Ref { .. } => {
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
