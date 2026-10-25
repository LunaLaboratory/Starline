import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

# 1) LoopCtx に label フィールドを追加
old = """/// 未パッチのジャンプ位置。ループの入れ子ごとに持つ。
struct LoopCtx {
    breaks: Vec<usize>,
    continues: Vec<usize>,
    /// 現位置から外へ出る前に実行すべき finally 本文。
    finally_stack: Vec<Vec<Stmt>>,
    parent: Option<Box<LoopCtx>>,
}

impl LoopCtx {
    fn none() -> Self {
        Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            parent: None,
        }
    }

    fn nested() -> Box<Self> {
        Box::new(Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            parent: Some(Box::new(Self::none())),
        })
    }
}"""
new = """/// 未パッチのジャンプ位置。ループの入れ子ごとに持つ。
struct LoopCtx {
    breaks: Vec<usize>,
    continues: Vec<usize>,
    /// 現位置から外へ出る前に実行すべき finally 本文。
    finally_stack: Vec<Vec<Stmt>>,
    /// このループに付いたラベル (`LABEL: for (...)`)。無いループは None。
    label: Option<String>,
    parent: Option<Box<LoopCtx>>,
}

impl LoopCtx {
    fn none() -> Self {
        Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            parent: None,
        }
    }

    fn nested() -> Box<Self> {
        Box::new(Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            parent: Some(Box::new(Self::none())),
        })
    }
}

/// ラベルを頼りに親方向へ探し、見つかったループの ctx を返す。
fn find_label_mut<'a>(ctx: &'a mut LoopCtx, label: &str) -> Option<&'a mut LoopCtx> {
    let mut cur: &mut LoopCtx = ctx;
    loop {
        if cur.label.as_deref() == Some(label) {
            return Some(cur);
        }
        cur = cur.parent.as_mut()?.as_mut();
    }
}

/// 現在位置から label のループまでに抜けるとき実行すべき finally 本文を集める
/// (対象ループ自身の finally は含めない。ラベルが無ければ None)。
fn collect_finally_until(ctx: &LoopCtx, label: &str) -> Option<Vec<Vec<Stmt>>> {
    let mut out: Vec<Vec<Stmt>> = Vec::new();
    let mut cur = Some(ctx);
    while let Some(c) = cur {
        if c.label.as_deref() == Some(label) {
            return Some(out);
        }
        out.extend(c.finally_stack.iter().cloned());
        cur = c.parent.as_deref();
    }
    None
}

/// ラベル付き break/continue を出す。
/// 対象ループまでに開いている finally を展開してからジャンプし、
/// ジャンプ位置は対象ループの breaks/continues に登録する。
fn compile_labeled_jump(
    label: &str,
    to_breaks: bool,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    let fns = collect_finally_until(loop_ctx, label)
        .ok_or_else(|| format!("未定義のラベル: {label}"))?;
    // finally 本文は内側から順に実行する (finally 内の break は対象へ抜ける)。
    let mut sub = LoopCtx::none();
    emit_finally_bodies(&fns, ops, &mut sub)?;
    if to_breaks {
        loop_ctx.breaks.append(&mut sub.breaks);
    } else {
        loop_ctx.continues.append(&mut sub.continues);
    }
    let target = find_label_mut(loop_ctx, label).ok_or_else(|| format!("未定義のラベル: {label}"))?;
    let idx = ops.len();
    ops.push(Op::Jump(0));
    if to_breaks {
        target.breaks.push(idx);
    } else {
        target.continues.push(idx);
    }
    Ok(())
}"""
assert s.count(old) == 1, ("loop ctx", s.count(old))
s = s.replace(old, new, 1)

# 2) Break/Continue をラベル対応に
old = """        Stmt::Break => {
            let fns = std::mem::take(&mut loop_ctx.finally_stack);
            emit_finally_bodies(&fns, ops, loop_ctx)?;
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.breaks.push(idx);
        }
        Stmt::Continue => {
            let fns = std::mem::take(&mut loop_ctx.finally_stack);
            emit_finally_bodies(&fns, ops, loop_ctx)?;
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.continues.push(idx);
        }"""
new = """        Stmt::Break(Some(label)) => {
            compile_labeled_jump(label, true, ops, loop_ctx)?;
        }
        Stmt::Continue(Some(label)) => {
            compile_labeled_jump(label, false, ops, loop_ctx)?;
        }
        Stmt::Break(None) => {
            let fns = std::mem::take(&mut loop_ctx.finally_stack);
            emit_finally_bodies(&fns, ops, loop_ctx)?;
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.breaks.push(idx);
        }
        Stmt::Continue(None) => {
            let fns = std::mem::take(&mut loop_ctx.finally_stack);
            emit_finally_bodies(&fns, ops, loop_ctx)?;
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.continues.push(idx);
        }
        Stmt::Labeled { label, body } => {
            // ラベルは次のループが拾う。ラベル無しの文なら中身をそのまま評価。
            let saved = loop_ctx.label.replace(label.clone());
            compile_stmt(body, ops, loop_ctx)?;
            loop_ctx.label = saved;
        }"""
assert s.count(old) == 1, ("break/continue", s.count(old))
s = s.replace(old, new, 1)

# 3) 各ループが自分のラベルを拾う (inner.label を設定)
for pat in (
    """            let mut inner = LoopCtx::nested();
            let outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            inner.parent = Some(Box::new(outer));""",
):
    cnt = s.count(pat)
    print("loop preamble count:", cnt)

io.open(p, "w", encoding="utf-8").write(s)
print("compiler part 1 ok")
