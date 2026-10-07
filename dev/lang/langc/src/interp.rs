//! Lang IRのツリーウォーク実行器 (v0.1検証用)。
//!
//! 用途: 意味論の検証。`law` は実行時検査、`par` は順次実行。
//! 可変性・借用はcheckerが保証済みのため、実行器は再検査しない。
//! 制限: 生ポインタの実行は未対応 (LLVM backendまでの暫定)。

use crate::ast::{BinOp, UnOp};
use crate::checker::SemTy;
use crate::ir::*;
use std::collections::HashMap;
use std::fmt;

/// 実行時エラー。
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeError {
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "runtime error at {}:{}: {}", self.line, self.col, self.msg)
    }
}

impl std::error::Error for RuntimeError {}

/// 実行時値。
#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Int(i64),
    Float(f64),
    Str(String),
    Char(char),
    Bool(bool),
    Unit,
    StructVal(String, Vec<(String, Val)>),
    /// enum 値 (variant 名、payload [(field名?, 値)] 宣言順)。
    EnumVal {
        enum_name: String,
        variant_idx: usize,
        variant: String,
        fields: Vec<(Option<String>, Val)>,
    },
    /// frame内slotへの参照 (field経路つき)。checkerが安全性を保証する。
    Ref {
        frame: usize,
        slot: usize,
        path: Vec<String>,
    },
    RangeVal(i64, i64),
    ResultVal { ok: bool, val: Box<Val> },
}

impl fmt::Display for Val {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Val::Int(v) => write!(f, "{v}"),
            Val::Float(v) => write!(f, "{v}"),
            Val::Str(s) => write!(f, "{s}"),
            Val::Char(c) => write!(f, "{c}"),
            Val::Bool(b) => write!(f, "{b}"),
            Val::Unit => write!(f, "()"),
            Val::StructVal(n, fs) => {
                let inner = fs
                    .iter()
                    .map(|(k, v)| format!("{k}: {v}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{n} {{ {inner} }}")
            }
            Val::EnumVal { variant, fields, .. } => {
                // ネイティブ表示と同一形式 (unit: `Point` / tuple: `Circle(1)` /
                // struct: `Rect { w: 1, h: 2 }`)。
                if fields.is_empty() {
                    write!(f, "{variant}")
                } else if fields.iter().all(|(n, _)| n.is_none()) {
                    let inner = fields
                        .iter()
                        .map(|(_, v)| format!("{v}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    write!(f, "{variant}({inner})")
                } else {
                    let inner = fields
                        .iter()
                        .map(|(k, v)| {
                            format!("{}: {v}", k.as_deref().unwrap_or("?"))
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    write!(f, "{variant} {{ {inner} }}")
                }
            }
            Val::Ref { .. } => write!(f, "<ref>"),
            Val::RangeVal(a, b) => write!(f, "{a}..{b}"),
            Val::ResultVal { ok, val } => {
                if *ok {
                    write!(f, "Ok({val})")
                } else {
                    write!(f, "Err({val})")
                }
            }
        }
    }
}

struct SlotVal {
    val: Val,
}

struct Frame {
    slots: Vec<SlotVal>,
    names: HashMap<String, usize>,
}

#[derive(Debug)]
pub struct ExecOutcome {
    pub printed: Vec<String>,
    /// mainの戻り値 (テスト・将来のexit code用に保持)。
    #[allow(dead_code)]
    pub ret: Val,
}

enum Flow {
    Return(Val),
    Error(RuntimeError),
}

type EvalResult = Result<Val, Flow>;

struct Interp<'a> {
    prog: &'a IrProgram,
    frames: Vec<Frame>,
    printed: Vec<String>,
}

impl<'a> Interp<'a> {
    fn new(prog: &'a IrProgram) -> Self {
        Self {
            prog,
            frames: Vec::new(),
            printed: Vec::new(),
        }
    }

    fn rerr<T>(&self, line: usize, col: usize, msg: String) -> Result<T, Flow> {
        Err(Flow::Error(RuntimeError { line, col, msg }))
    }

    fn frame(&self) -> &Frame {
        self.frames.last().unwrap()
    }

    fn frame_mut(&mut self) -> &mut Frame {
        self.frames.last_mut().unwrap()
    }

    /// 左辺値を (frame, slot, field経路) に分解する。
    fn lvalue(&mut self, e: &IrE) -> Result<(usize, usize, Vec<String>), Flow> {
        match &e.node {
            IrENode::Var(n) => match self.frame().names.get(n) {
                Some(&i) => Ok((self.frames.len() - 1, i, Vec::new())),
                None => self.rerr(e.line, e.col, format!("unknown variable `{n}`")),
            },
            IrENode::Field { base, field } => {
                let (fr, sl, mut path) = self.lvalue(base)?;
                // 参照越しはたどる。
                let target = match &self.frames[fr].slots[sl].val {
                    Val::Ref {
                        frame,
                        slot,
                        path: p2,
                    } => {
                        let mut np = p2.clone();
                        np.extend(path);
                        np.push(field.clone());
                        (*frame, *slot, np)
                    }
                    _ => {
                        path.push(field.clone());
                        (fr, sl, path)
                    }
                };
                Ok(target)
            }
            _ => self.rerr(e.line, e.col, "bad place".into()),
        }
    }

    /// slot値からfield経路をたどる (途中の参照もたどる)。
    fn fetch_path(&mut self, mut val: Val, path: &[String], e: &IrE) -> Result<Val, Flow> {
        let mut path: Vec<String> = path.to_vec();
        loop {
            while let Val::Ref { frame, slot, path: p2 } = val {
                let mut np = p2.clone();
                np.extend(path.drain(..));
                val = self.frames[frame].slots[slot].val.clone();
                path = np;
            }
            match val {
                Val::StructVal(_, ref fs) => match path.first().cloned() {
                    Some(f) => match fs.iter().find(|(k, _)| k == &f) {
                        Some((_, v)) => {
                            val = v.clone();
                            path.remove(0);
                        }
                        None => {
                            return self.rerr(e.line, e.col, format!("unknown field `{f}`"));
                        }
                    },
                    None => return Ok(val),
                },
                _ => {
                    if path.is_empty() {
                        return Ok(val);
                    }
                    return self.rerr(e.line, e.col, "field access on non-struct".into());
                }
            }
        }
    }

    fn read_place(&mut self, e: &IrE) -> Result<Val, Flow> {
        match &e.node {
            IrENode::Var(_) | IrENode::Field { .. } => {
                let (fr, sl, path) = self.lvalue(e)?;
                let v = self.frames[fr].slots[sl].val.clone();
                self.fetch_path(v, &path, e)
            }
            IrENode::Deref(inner) => {
                let v = self.eval(inner)?;
                match v {
                    Val::Ref { .. } => {
                        self.rerr(e.line, e.col, "ptr deref unsupported in interp".into())
                    }
                    _ => self.rerr(e.line, e.col, "can only deref `ptr T`".into()),
                }
            }
            _ => self.rerr(e.line, e.col, "bad place".into()),
        }
    }

    fn write_place(&mut self, e: &IrE, val: Val) -> Result<(), Flow> {
        match &e.node {
            IrENode::Var(_) | IrENode::Field { .. } => {
                let (fr, sl, path) = self.lvalue(e)?;
                if path.is_empty() {
                    self.frames[fr].slots[sl].val = val;
                    return Ok(());
                }
                // field経路の書込。途中の参照をたどる。
                let (cur_fr, cur_sl) = (fr, sl);
                let rest = path.as_slice();
                loop {
                    let slot_val = self.frames[cur_fr].slots[cur_sl].val.clone();
                    match slot_val {
                        Val::Ref { frame, slot, path: p2 } => {
                            let mut np = p2.clone();
                            np.extend(rest.iter().cloned());
                            return self.write_ref_path(frame, slot, &np, e, val);
                        }
                        Val::StructVal(n, mut fs) => match rest.first() {
                            Some(f) => {
                                if rest.len() == 1 {
                                    match fs.iter_mut().find(|(k, _)| k == f) {
                                        Some((_, v)) => {
                                            *v = val;
                                            self.frames[cur_fr].slots[cur_sl].val =
                                                Val::StructVal(n, fs);
                                            return Ok(());
                                        }
                                        None => {
                                            return self.rerr(
                                                e.line,
                                                e.col,
                                                format!("unknown field `{f}`"),
                                            );
                                        }
                                    }
                                }
                                return self.rerr(
                                    e.line,
                                    e.col,
                                    "nested field write unsupported".into(),
                                );
                            }
                            None => {
                                self.frames[cur_fr].slots[cur_sl].val =
                                    Val::StructVal(n, fs);
                                return Ok(());
                            }
                        },
                        _ => {
                            return self.rerr(e.line, e.col, "field write on non-struct".into());
                        }
                    }
                }
            }
            IrENode::Deref(_) => {
                self.rerr(e.line, e.col, "ptr write unsupported in interp".into())
            }
            _ => self.rerr(e.line, e.col, "bad assignment target".into()),
        }
    }

    fn write_ref_path(
        &mut self,
        frame: usize,
        slot: usize,
        path: &[String],
        e: &IrE,
        val: Val,
    ) -> Result<(), Flow> {
        let slot_val = self.frames[frame].slots[slot].val.clone();
        match slot_val {
            Val::Ref {
                frame: f2,
                slot: s2,
                path: p2,
            } => {
                let mut np = p2.clone();
                np.extend(path.iter().cloned());
                self.write_ref_path(f2, s2, &np, e, val)
            }
            Val::StructVal(n, mut fs) => match path.first() {
                Some(f) => {
                    if path.len() == 1 {
                        match fs.iter_mut().find(|(k, _)| k == f) {
                            Some((_, v)) => {
                                *v = val;
                                self.frames[frame].slots[slot].val = Val::StructVal(n, fs);
                                Ok(())
                            }
                            None => self.rerr(e.line, e.col, format!("unknown field `{f}`")),
                        }
                    } else {
                        self.rerr(e.line, e.col, "nested field write unsupported".into())
                    }
                }
                None => {
                    self.frames[frame].slots[slot].val = val;
                    Ok(())
                }
            },
            _ => self.rerr(e.line, e.col, "field write on non-struct".into()),
        }
    }

    /// pattern 照合。成功時は束縛 [(名前, 値)] を返す。
    fn pat_match(pat: &IrPattern, val: &Val) -> Option<Vec<(String, Val)>> {
        match (pat, val) {
            (IrPattern::Wild, _) => Some(Vec::new()),
            (IrPattern::Bind(n, _), v) => Some(vec![(n.clone(), v.clone())]),
            (IrPattern::Bool(b), Val::Bool(v)) => {
                if b == v {
                    Some(Vec::new())
                } else {
                    None
                }
            }
            (IrPattern::Int(i), Val::Int(v)) => {
                if *i == *v {
                    Some(Vec::new())
                } else {
                    None
                }
            }
            (
                IrPattern::Variant { idx, sub },
                Val::EnumVal {
                    variant_idx,
                    fields,
                    ..
                },
            ) => {
                if idx != variant_idx || sub.len() != fields.len() {
                    return None;
                }
                let mut binds = Vec::new();
                for (s, (_, fv)) in sub.iter().zip(fields.iter()) {
                    binds.extend(Self::pat_match(s, fv)?);
                }
                Some(binds)
            }
            _ => None,
        }
    }

    fn eval(&mut self, e: &IrE) -> EvalResult {
        let line = e.line;
        let col = e.col;
        match &e.node {
            IrENode::Int(v) => Ok(Val::Int(*v)),
            IrENode::Float(v) => Ok(Val::Float(*v)),
            IrENode::Str(s) => Ok(Val::Str(s.clone())),
            IrENode::Char(c) => Ok(Val::Char(*c)),
            IrENode::Bool(b) => Ok(Val::Bool(*b)),
            IrENode::Var(n) if matches!(e.ty, SemTy::Ref { .. }) => {
                // 参照型変数の読み取りは「参照そのの」を返す (Rust と同じ)。
                // ここで不透明に deref すると `fn g(p: &mut T) { h(p) }` のような
                // 参照の転送が暗黙のコピーになり、`h` 内の変更が呼び出し元に
                // 伝わらない。codegen も同じ (多重 deref しない) 方針。
                match self.frame().names.get(n) {
                    Some(&i) => {
                        let fr = self.frames.len() - 1;
                        match self.frames[fr].slots[i].val.clone() {
                            Val::Ref { .. } => Ok(self.frames[fr].slots[i].val.clone()),
                            _ => self.rerr(line, col, format!("`{n}` is not a reference")),
                        }
                    }
                    None => self.rerr(line, col, format!("unknown variable `{n}`")),
                }
            }
            IrENode::EnumCons {
                enum_name,
                variant_idx,
                args,
            } => {
                let (vname, decl) = match self
                    .prog
                    .enums
                    .get(enum_name)
                    .and_then(|def| def.variants.get(*variant_idx))
                {
                    Some((n, fs)) => (n.clone(), fs.clone()),
                    None => {
                        return self.rerr(line, col, "unknown enum variant (checker bug)".into())
                    }
                };
                let mut fields = Vec::new();
                for ((fname, _), a) in decl.iter().zip(args.iter()) {
                    fields.push((fname.clone(), self.eval(a)?));
                }
                Ok(Val::EnumVal {
                    enum_name: enum_name.clone(),
                    variant_idx: *variant_idx,
                    variant: vname,
                    fields,
                })
            }
            IrENode::Match { scrutinee, arms } => {
                let sv = self.eval(scrutinee)?;
                // Borrow 越しはたどる (match &x)。
                let ev = match sv {
                    Val::Ref { frame, slot, path } => {
                        let v = self.frames[frame].slots[slot].val.clone();
                        self.fetch_path(v, &path, e)?
                    }
                    other => other,
                };
                for (pat, body) in arms {
                    if let Some(binds) = Self::pat_match(pat, &ev) {
                        // arm 束縛は match を抜けたら消す (非リーク)。
                        let (saved_names, saved_len) = {
                            let f = self.frame();
                            (f.names.clone(), f.slots.len())
                        };
                        for (name, val) in binds {
                            let f = self.frame_mut();
                            let i = f.slots.len();
                            f.slots.push(SlotVal { val });
                            f.names.insert(name, i);
                        }
                        let res = self.exec_block(body);
                        {
                            let f = self.frame_mut();
                            f.names = saved_names;
                            f.slots.truncate(saved_len);
                        }
                        return match res? {
                            Some(v) => Ok(v),
                            None => Ok(Val::Unit),
                        };
                    }
                }
                self.rerr(line, col, "non-exhaustive match (checker bug)".into())
            }
            IrENode::Var(_) | IrENode::Field { .. } => self.read_place(e),
            IrENode::Deref(inner) => {
                let v = self.eval(inner)?;
                match v {
                    Val::Ref { .. } => {
                        self.rerr(line, col, "ptr deref unsupported in interp".into())
                    }
                    _ => self.rerr(line, col, "can only deref `ptr T`".into()),
                }
            }
            IrENode::Borrow { exclusive: _, expr } => match expr.node {
                IrENode::Var(_) | IrENode::Field { .. } => {
                    let (fr, sl, path) = self.lvalue(expr)?;
                    Ok(Val::Ref {
                        frame: fr,
                        slot: sl,
                        path,
                    })
                }
                _ => self.rerr(line, col, "cannot borrow this expression".into()),
            },
            IrENode::Propagate(inner) => {
                let v = self.eval(inner)?;
                match v {
                    Val::ResultVal { ok: true, val } => Ok(*val),
                    Val::ResultVal { ok: false, val } => Err(Flow::Return(*val)),
                    _ => self.rerr(line, col, "`?` on non-Result".into()),
                }
            }
            IrENode::Unary { op, expr } => {
                let v = self.eval(expr)?;
                match (op, v) {
                    (UnOp::Neg, Val::Int(i)) => Ok(Val::Int(-i)),
                    (UnOp::Neg, Val::Float(f)) => Ok(Val::Float(-f)),
                    (UnOp::Not, Val::Bool(b)) => Ok(Val::Bool(!b)),
                    (_, v) => self.rerr(line, col, format!("bad unary on {v}")),
                }
            }
            IrENode::Binary { op, lhs, rhs } => {
                let l = self.eval(lhs)?;
                let r = self.eval(rhs)?;
                self.binop(op, l, r, line, col)
            }
            IrENode::Range { lo, hi } => {
                let l = self.eval(lo)?;
                let h = self.eval(hi)?;
                match (l, h) {
                    (Val::Int(a), Val::Int(b)) => Ok(Val::RangeVal(a, b)),
                    _ => self.rerr(line, col, "range must be integer".into()),
                }
            }
            IrENode::Call { func, args } => {
                let mut vs = Vec::new();
                for a in args {
                    vs.push(self.eval(a)?);
                }
                self.call(func, vs, line, col)
            }
            IrENode::Print(args) => {
                let mut vs = Vec::new();
                for a in args {
                    vs.push(self.eval(a)?);
                }
                let s = vs
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                self.printed.push(s);
                Ok(Val::Unit)
            }
            IrENode::Ok(inner) => Ok(Val::ResultVal {
                ok: true,
                val: Box::new(self.eval(inner)?),
            }),
            IrENode::Err(inner) => Ok(Val::ResultVal {
                ok: false,
                val: Box::new(self.eval(inner)?),
            }),
            IrENode::StructLit { name, fields } => {
                let mut fs = Vec::new();
                for (fname, fexpr) in fields {
                    fs.push((fname.clone(), self.eval(fexpr)?));
                }
                Ok(Val::StructVal(name.clone(), fs))
            }
        }
    }

    fn binop(&self, op: &BinOp, l: Val, r: Val, line: usize, col: usize) -> EvalResult {
        let err = |msg: String| Flow::Error(RuntimeError { line, col, msg });
        match op {
            BinOp::Add => match (l, r) {
                (Val::Int(a), Val::Int(b)) => Ok(Val::Int(a + b)),
                (Val::Int(a), Val::Float(b)) => Ok(Val::Float(a as f64 + b)),
                (Val::Float(a), Val::Int(b)) => Ok(Val::Float(a + b as f64)),
                (Val::Float(a), Val::Float(b)) => Ok(Val::Float(a + b)),
                _ => Err(err("bad add".into())),
            },
            BinOp::Sub => match (l, r) {
                (Val::Int(a), Val::Int(b)) => Ok(Val::Int(a - b)),
                (Val::Int(a), Val::Float(b)) => Ok(Val::Float(a as f64 - b)),
                (Val::Float(a), Val::Int(b)) => Ok(Val::Float(a - b as f64)),
                (Val::Float(a), Val::Float(b)) => Ok(Val::Float(a - b)),
                _ => Err(err("bad sub".into())),
            },
            BinOp::Mul => match (l, r) {
                (Val::Int(a), Val::Int(b)) => Ok(Val::Int(a * b)),
                (Val::Int(a), Val::Float(b)) => Ok(Val::Float(a as f64 * b)),
                (Val::Float(a), Val::Int(b)) => Ok(Val::Float(a * b as f64)),
                (Val::Float(a), Val::Float(b)) => Ok(Val::Float(a * b)),
                _ => Err(err("bad mul".into())),
            },
            BinOp::Div => match (l, r) {
                (Val::Int(a), Val::Int(b)) => {
                    if b == 0 {
                        Err(err("division by zero".into()))
                    } else {
                        Ok(Val::Int(a / b))
                    }
                }
                (Val::Float(a), Val::Float(b)) => Ok(Val::Float(a / b)),
                _ => Err(err("bad div".into())),
            },
            BinOp::Mod => match (l, r) {
                (Val::Int(a), Val::Int(b)) => {
                    if b == 0 {
                        Err(err("division by zero".into()))
                    } else {
                        Ok(Val::Int(a % b))
                    }
                }
                _ => Err(err("bad mod".into())),
            },
            BinOp::Eq => Ok(Val::Bool(l == r)),
            BinOp::Ne => Ok(Val::Bool(l != r)),
            BinOp::Lt => match (l, r) {
                (Val::Int(a), Val::Int(b)) => Ok(Val::Bool(a < b)),
                _ => Err(err("bad compare".into())),
            },
            BinOp::Gt => match (l, r) {
                (Val::Int(a), Val::Int(b)) => Ok(Val::Bool(a > b)),
                _ => Err(err("bad compare".into())),
            },
            BinOp::Le => match (l, r) {
                (Val::Int(a), Val::Int(b)) => Ok(Val::Bool(a <= b)),
                _ => Err(err("bad compare".into())),
            },
            BinOp::Ge => match (l, r) {
                (Val::Int(a), Val::Int(b)) => Ok(Val::Bool(a >= b)),
                _ => Err(err("bad compare".into())),
            },
            BinOp::Or => match (l, r) {
                (Val::Bool(a), Val::Bool(b)) => Ok(Val::Bool(a || b)),
                _ => Err(err("bad logic".into())),
            },
            BinOp::And => match (l, r) {
                (Val::Bool(a), Val::Bool(b)) => Ok(Val::Bool(a && b)),
                _ => Err(err("bad logic".into())),
            },
        }
    }

    fn exec_block(&mut self, b: &IrBlock) -> Result<Option<Val>, Flow> {
        let (saved_names, saved_len) = {
            let f = self.frame();
            (f.names.clone(), f.slots.len())
        };
        let mut tail: Option<Val> = None;
        let mut res: Result<Option<Val>, Flow> = Ok(None);
        for s in &b.stmts {
            match self.exec_stmt(s) {
                Ok(v) => tail = v,
                Err(e) => {
                    res = Err(e);
                    break;
                }
            }
        }
        {
            let f = self.frame_mut();
            f.names = saved_names;
            f.slots.truncate(saved_len);
        }
        res.map(|_| tail)
    }

    fn exec_stmt(&mut self, s: &IrS) -> Result<Option<Val>, Flow> {
        let line = s.line;
        let col = s.col;
        let rt = |msg: String| Flow::Error(RuntimeError { line, col, msg });
        match &s.node {
            IrSNode::Let {
                mutable: _,
                name,
                ty: _,
                init,
            } => {
                let v = self.eval(init)?;
                let f = self.frame_mut();
                let i = f.slots.len();
                f.slots.push(SlotVal { val: v });
                f.names.insert(name.clone(), i);
                Ok(None)
            }
            IrSNode::Assign { target, value } => {
                let v = self.eval(value)?;
                self.write_place(target, v)?;
                Ok(None)
            }
            IrSNode::Law { cond, src } => {
                let v = self.eval(cond)?;
                match v {
                    Val::Bool(true) => Ok(None),
                    Val::Bool(false) => Err(rt(format!("law violated: {src}"))),
                    _ => Err(rt("law must be bool".into())),
                }
            }
            IrSNode::Unsafe(b) => self.exec_block(b),
            IrSNode::ParBlock(b) => self.exec_block(b),
            IrSNode::ParFor { var, range, body } => self.exec_for(var, range, body),
            IrSNode::If { cond, then, els } => {
                let c = self.eval(cond)?;
                match c {
                    Val::Bool(true) => self.exec_block(then),
                    Val::Bool(false) => match els {
                        Some(b) => self.exec_block(b),
                        None => Ok(None),
                    },
                    _ => Err(rt("if needs bool".into())),
                }
            }
            IrSNode::While { cond, body } => {
                loop {
                    let c = self.eval(cond)?;
                    match c {
                        Val::Bool(true) => {
                            self.exec_block(body)?;
                        }
                        Val::Bool(false) => break,
                        _ => return Err(rt("while needs bool".into())),
                    }
                }
                Ok(None)
            }
            IrSNode::For { var, range, body } => self.exec_for(var, range, body),
            IrSNode::Return(v) => {
                let val = match v {
                    Some(e) => self.eval(e)?,
                    None => Val::Unit,
                };
                Err(Flow::Return(val))
            }
            IrSNode::Block(b) => self.exec_block(b),
            IrSNode::Expr(e) => {
                let v = self.eval(e)?;
                Ok(Some(v))
            }
        }
    }

    fn exec_for(
        &mut self,
        var: &str,
        range: &IrE,
        body: &IrBlock,
    ) -> Result<Option<Val>, Flow> {
        let (lo, hi) = match self.eval(range)? {
            Val::RangeVal(a, b) => (a, b),
            _ => {
                return Err(Flow::Error(RuntimeError {
                    line: range.line,
                    col: range.col,
                    msg: "for needs range".into(),
                }));
            }
        };
        for i in lo..hi {
            // ループ変数は同frame内のスコープで束縛する (外側変数が見える必要があるため)。
            let (saved_names, saved_len) = {
                let f = self.frame();
                (f.names.clone(), f.slots.len())
            };
            {
                let f = self.frame_mut();
                let idx = f.slots.len();
                f.slots.push(SlotVal {
                    val: Val::Int(i),
                });
                f.names.insert(var.to_string(), idx);
            }
            let r = self.exec_block(body);
            {
                let f = self.frame_mut();
                f.names = saved_names;
                f.slots.truncate(saved_len);
            }
            r?;
        }
        Ok(None)
    }

    fn call(
        &mut self,
        name: &str,
        args: Vec<Val>,
        line: usize,
        col: usize,
    ) -> Result<Val, Flow> {
        let f = match self.prog.fns.iter().find(|f| f.name == name) {
            Some(f) => f,
            None => {
                return Err(Flow::Error(RuntimeError {
                    line,
                    col,
                    msg: format!("unknown function `{name}`"),
                }));
            }
        };
        if args.len() != f.params.len() {
            return Err(Flow::Error(RuntimeError {
                line,
                col,
                msg: "arity mismatch".into(),
            }));
        }
        let mut frame = Frame {
            slots: Vec::new(),
            names: HashMap::new(),
        };
        for ((pname, _), v) in f.params.iter().zip(args.into_iter()) {
            let i = frame.slots.len();
            frame.slots.push(SlotVal { val: v });
            frame.names.insert(pname.clone(), i);
        }
        self.frames.push(frame);
        let body = &self.prog.fns.iter().find(|f| f.name == name).unwrap().body;
        let mut tail: Option<Val> = None;
        for s in &body.stmts {
            match self.exec_stmt(s) {
                Ok(v) => tail = v,
                Err(Flow::Return(v)) => {
                    self.frames.pop();
                    return Ok(v);
                }
                Err(e) => {
                    self.frames.pop();
                    return Err(e);
                }
            }
        }
        self.frames.pop();
        Ok(tail.unwrap_or(Val::Unit))
    }
}

/// `main()` を実行する。
pub fn run(prog: &IrProgram) -> Result<ExecOutcome, RuntimeError> {
    let has_main = prog
        .fns
        .iter()
        .any(|f| f.name == "main" && f.params.is_empty());
    if !has_main {
        return Err(RuntimeError {
            line: 0,
            col: 0,
            msg: "no `main()` found".into(),
        });
    }
    let mut ip = Interp::new(prog);
    match ip.call("main", Vec::new(), 0, 0) {
        Ok(ret) => Ok(ExecOutcome {
            printed: ip.printed,
            ret,
        }),
        Err(Flow::Return(ret)) => Ok(ExecOutcome {
            printed: ip.printed,
            ret,
        }),
        Err(Flow::Error(e)) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checker::check;
    use crate::ir::lower;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn run_src(src: &str) -> Result<ExecOutcome, String> {
        let items = parse(lex(src).unwrap()).unwrap();
        check(&items).map_err(|es| {
            es.iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        })?;
        let prog = lower(&items).unwrap();
        run(&prog).map_err(|e| e.to_string())
    }

    #[test]
    fn enum_match_runs() {
        let src = "enum Shape\n    Point\n    Circle(f64)\n    Rect { w: f64, h: f64 }\nfn area(s: Shape) -> f64\n    match s {\n        Point => 0\n        Circle(r) => r\n        Rect { w, h } => w\n    }\nfn main()\n    print(area(Shape.Point))\n    print(area(Shape.Circle(2.0)))\n    print(area(Shape.Rect { w: 3.0, h: 4.0 }))\n    print(Shape.Circle(2.0))\n    print(Shape.Rect { w: 3.0, h: 4.0 })\n";
        let o = run_src(src).expect("run");
        // float 表示は既存 print と同じ (`{v}` 形式)。
        assert_eq!(o.printed[0], "0");
        assert_eq!(o.printed[1], "2");
        assert_eq!(o.printed[2], "3");
        assert_eq!(o.printed[3], "Circle(2)");
        assert_eq!(o.printed[4], "Rect { w: 3, h: 4 }");
    }

    #[test]
    fn match_borrow_runs() {
        let src = "enum E\n    A(f64)\n    B\nfn f(x: E) -> f64\n    match &x {\n        A(v) => v\n        B => 0\n    }\nfn main()\n    print(f(E.A(5.0)))\n    print(f(E.B))\n";
        let o = run_src(src).expect("run");
        assert_eq!(o.printed, vec!["5".to_string(), "0".to_string()]);
    }

    #[test]
    fn match_bind_does_not_leak() {
        // arm 束縛が外側の同名変数を汚さないこと。
        let src = "enum E\n    A(i32)\n    B\nfn f(e: E) -> i32\n    let r = 10\n    let a = match e {\n        A(r) => r\n        B => 0\n    }\n    r + a\nfn main()\n    print(f(E.A(3)))\n    print(f(E.B))\n";
        let o = run_src(src).expect("run");
        assert_eq!(o.printed, vec!["13".to_string(), "10".to_string()]);
    }

    #[test]
    fn ref_param_forward_propagates_mutation() {
        // 参照パラメータをそのまま渡しても変更が呼び出し元に伝播すること。
        // (参照型変数の読み取りが不透明に deref すると暗黙コピーになり、
        //  転送先関数内の更新が失われる)
        let o = run_src("struct P\n    x: i32\nfn writep(p: &mut P)\n    p.x = p.x + 1\nfn bumpwrap(p: &mut P)\n    writep(p)\nfn main()\n    let mut loc = P { x: 1 }\n    bumpwrap(&mut loc)\n    print(loc.x)\n").expect("run");
        assert_eq!(
            o.printed,
            vec!["2".to_string()],
            "mutation must reach the caller"
        );
    }

    #[test]
    fn shared_ref_param_forward_reads_through() {
        // 共有参照を転送してフィールドを読めること。
        let o = run_src("struct P\n    x: i32\nfn readp(p: &P) -> i32\n    p.x\nfn readwrap(p: &P) -> i32\n    readp(p)\nfn main()\n    let q = P { x: 42 }\n    print(readwrap(&q))\n").expect("run");
        assert_eq!(o.printed, vec!["42".to_string()]);
    }

    #[test]
    fn hello_runs() {
        let o = run_src("fn main()\n    print(\"hi\")\n").unwrap();
        assert_eq!(o.printed, vec!["hi"]);
    }

    #[test]
    fn arith_and_if() {
        let o = run_src("fn abs(x: i32) -> i32\n    if x >= 0\n        x\n    else\n        0 - x\nfn main()\n    print(abs(5))\n    print(abs(0 - 3))\n").unwrap();
        assert_eq!(o.printed, vec!["5", "3"]);
    }

    #[test]
    fn for_loop_sum() {
        let o = run_src("fn total(n: i32) -> i32\n    let mut s = 0\n    for i in 0..n\n        s = s + i\n    s\nfn main()\n    print(total(10))\n").unwrap();
        assert_eq!(o.printed, vec!["45"]);
    }

    #[test]
    fn struct_and_borrow() {
        let o = run_src("struct P\n    x: i32\nfn inc(p: &mut P)\n    p.x = p.x + 1\nfn main()\n    let mut pt = P { x: 1 }\n    inc(&mut pt)\n    print(pt.x)\n").unwrap();
        assert_eq!(o.printed, vec!["2"]);
    }

    #[test]
    fn result_propagate() {
        let o = run_src("struct E\n    c: i32\nfn f(x: i32) -> Result[i32, E]\n    if x == 0\n        return Err(E { c: 7 })\n    Ok(x * 2)\nfn show(r: Result[i32, E])\n    print(r)\nfn main()\n    show(f(21))\n    show(f(0))\n").unwrap();
        assert_eq!(o.printed, vec!["Ok(42)", "Err(E { c: 7 })"]);
    }

    #[test]
    fn law_violation() {
        let r = run_src("fn div(a: i32, b: i32) -> i32\n    law b != 0\n    a / b\nfn main()\n    print(div(10, 0))\n");
        assert!(r.is_err());
        let msg = r.unwrap_err();
        assert!(msg.contains("law violated"), "{msg}");
        assert!(msg.contains("b != 0"), "{msg}");
    }

    #[test]
    fn while_loop() {
        let o = run_src("fn main()\n    let mut i = 0\n    while i < 3\n        print(i)\n        i = i + 1\n").unwrap();
        assert_eq!(o.printed, vec!["0", "1", "2"]);
    }
}
