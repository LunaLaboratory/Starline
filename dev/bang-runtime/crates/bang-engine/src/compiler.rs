//! Bang内部AST → バイトコードへのコンパイラ。

use crate::ast::{ArrayElem, AssignTarget, BinOp, Expr, LogicOp, Stmt, SwitchCase, UnaryOp};
use crate::vm::Op;

// 分割代入の `BindPattern::Assign` (メンバ代入) 用のスクラッチスロット番号。
// コンパイル順に単調増加で割り当てるため、入れ子でも衝突しない。
thread_local! {
    static SCRATCH_COUNTER: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn next_scratch() -> usize {
    SCRATCH_COUNTER.with(|c| {
        let n = c.get();
        c.set(n + 1);
        n
    })
}

/// 式だけをコンパイルする (値が1つスタックに残る)。
/// `eval("式")` で、その式の値を呼出結果にしたいとき使う。
pub fn compile_expression(e: &Expr) -> Result<Vec<Op>, String> {
    let mut ops = Vec::new();
    compile_expr(e, &mut ops, &mut LoopCtx::none())?;
    Ok(ops)
}

pub fn compile(stmts: &[Stmt]) -> Result<Vec<Op>, String> {
    let mut ops = Vec::new();
    for s in stmts {
        compile_stmt(s, &mut ops, &mut LoopCtx::none())?;
    }
    ops.push(Op::Halt);
    Ok(ops)
}

/// 未パッチのジャンプ位置。ループの入れ子ごとに持つ。
struct LoopCtx {
    breaks: Vec<usize>,
    continues: Vec<usize>,
    /// 現位置から外へ出る前に実行すべき finally 本文。
    finally_stack: Vec<Vec<Stmt>>,
    /// このループに付いたラベル (`LABEL: for (...)`)。無いループは None。
    label: Option<String>,
    /// 次のループが拾うラベル (Stmt::Labeled が設定し、直下のループが take する)。
    /// (入れ子のループが横取りしないように、使い切りにする)
    pending_label: Option<String>,
    parent: Option<Box<LoopCtx>>,
}

impl LoopCtx {
    fn none() -> Self {
        Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            pending_label: None,
            parent: None,
        }
    }

    fn nested() -> Box<Self> {
        Box::new(Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            finally_stack: Vec::new(),
            label: None,
            pending_label: None,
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
}

/// ジャンプ命令の飛跳先を設定する。ジャンプ以外の位置が渡されたら panic する。
fn patch(ops: &mut [Op], targets: &[usize], target: usize) {
    for &t in targets {
        match &mut ops[t] {
            Op::Jump(t2)
            | Op::JumpIfFalse(t2)
            | Op::JumpIfTrue(t2)
            | Op::JumpIfFalseKeep(t2)
            | Op::JumpIfTrueKeep(t2)
            | Op::JumpIfNullish(t2)
            | Op::PushHandler(t2) => *t2 = target,
            other => panic!("ジャンプ命令のみパッチ対象: {other:?}"),
        }
    }
}

/// break/continue のとき、外へ出る前に実行する finally 本文を展開する。
/// finally 本文内に break/continue があった場合、再び同じ finally を
/// 展開すると無限再転になるので、展開中は finally_stack を空にする。
/// (JS では finally 内の break は元の break を上書きするので、素直に外へ抜ける)
fn emit_finally_bodies(
    fns: &[Vec<Stmt>],
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    // 外側 → 内側の順で積まれているので、内側から実行する。
    for f in fns.iter().rev() {
        let mut sub = LoopCtx::none();
        sub.finally_stack = Vec::new();
        for s in f {
            compile_stmt(s, ops, &mut sub)?;
        }
        // finally 内で出た break/continue は同じ抜け先なので呼出元へ戻す。
        loop_ctx.breaks.append(&mut sub.breaks);
        loop_ctx.continues.append(&mut sub.continues);
    }
    Ok(())
}

fn compile_stmt(s: &Stmt, ops: &mut Vec<Op>, loop_ctx: &mut LoopCtx) -> Result<(), String> {
    match s {
        Stmt::Expression(e) => {
            compile_expr(e, ops, loop_ctx)?;
            ops.push(Op::Pop);
        }
        Stmt::VarDecl { target, init, .. } => {
            compile_pattern_binding(target, init.as_ref(), ops, loop_ctx)?;
            ops.push(Op::Pop);
        }
        Stmt::Assign { target, op, value } => {
            // 文形式の代入は値を残さない (SetProp/SetIndex/Compound の
            // 戻り値は捨てる。残すとスタックがずれ、Return 時の値を壊す)。
            compile_assign(target, value, ops, loop_ctx, op, false)?;
        }
        Stmt::Block(body) => {
            for s2 in body {
                compile_stmt(s2, ops, loop_ctx)?;
            }
        }
        Stmt::If { test, cons, alt } => {
            compile_expr(test, ops, loop_ctx)?;
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            for s2 in cons {
                compile_stmt(s2, ops, loop_ctx)?;
            }
            if alt.is_empty() {
                let end = ops.len();
                patch(ops, &[jf], end);
            } else {
                let j = ops.len();
                ops.push(Op::Jump(0));
                let end = ops.len();
                patch(ops, &[jf], end);
                for s2 in alt {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
                let end2 = ops.len();
                patch(ops, &[j], end2);
            }
        }
        Stmt::While { test, body } => {
            let top = ops.len();
            compile_expr(test, ops, loop_ctx)?;
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            patch(ops, &cont, top);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &[jf], end);
            patch(ops, &brk, end);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::DoWhile { body, test } => {
            // do body while (test) は本文を先に実行してからテストへ。
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            let top = ops.len();
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            // continue は while と同じくテストの位置へ戻る (JS の do-while)。
            let cont_at = ops.len();
            compile_expr(test, ops, loop_ctx)?;
            patch(ops, &cont, cont_at);
            ops.push(Op::JumpIfTrue(top));
            let end = ops.len();
            patch(ops, &brk, end);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::For {
            init,
            test,
            update,
            body,
        } => {
            if let Some(i) = init {
                compile_stmt(i, ops, loop_ctx)?;
            }
            let top = ops.len();
            let mut exits = Vec::new();
            if let Some(t) = test {
                compile_expr(t, ops, loop_ctx)?;
                exits.push(ops.len());
                ops.push(Op::JumpIfFalse(0));
            }
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            // continue は更新部を経由してから条件へ戻る (JS のセマンティクス)。
            let cont_target = ops.len();
            if let Some(u) = update {
                compile_expr(u, ops, loop_ctx)?;
                ops.push(Op::Pop);
            }
            patch(ops, &cont, cont_target);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &exits, end);
            patch(ops, &brk, end);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::ForIn {
            target,
            object,
            body,
            ..
        } => {
            // for-in: オブジェクトの列挙可能キーを順に walked する。
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::ForInInit);
            let top = ops.len();
            ops.push(Op::ForInNext);
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            // 分割代入 (`for (const [k,v] in o)`) にも対応。
            compile_destructure(target, ops, loop_ctx)?;
            ops.push(Op::Pop);
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            patch(ops, &cont, top);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &[jf], end);
            patch(ops, &brk, end);
            ops.push(Op::Pop); // 終端時のキー (Undefined) を捨てる
            ops.push(Op::ForInEnd);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::ForOf {
            target,
            iterable,
            body,
            ..
        } => {
            // for-of: 配列/文字列/オブジェクトの値を順に walked する。
            compile_expr(iterable, ops, loop_ctx)?;
            ops.push(Op::ForOfInit);
            let top = ops.len();
            ops.push(Op::ForOfNext);
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            // 分割代入 (`for (const [k,v] of arr)`) にも対応。
            compile_destructure(target, ops, loop_ctx)?;
            ops.push(Op::Pop);
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            patch(ops, &cont, top);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &[jf], end);
            patch(ops, &brk, end);
            ops.push(Op::Pop);
            ops.push(Op::ForOfEnd);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::Switch { discriminant, cases } => {
            // 1) 判定式をontoし、各case値と === 比較してcase本文へ飛ぶ。
            compile_expr(discriminant, ops, loop_ctx)?;
            let mut pending: Vec<usize> = Vec::new();
            for c in cases {
                if let SwitchCase::Case(test, _) = c {
                    ops.push(Op::Peek);
                    compile_expr(test, ops, loop_ctx)?;
                    ops.push(Op::StrictEq);
                    pending.push(ops.len());
                    ops.push(Op::JumpIfTrue(0));
                }
            }
            ops.push(Op::Pop);
            let no_match = ops.len();
            ops.push(Op::Jump(0));
            // 2) case本文を順に並べる。default は最後に回す (fallthrough は次のcase本文へ)。
            let mut default_at = None;
            let mut starts = vec![0usize; cases.len()];
            let mut inner = LoopCtx::nested();
            let mut outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
            // `LABEL: for (...)` のラベルは直下のこのループが拾う。
            // (入れ子のループが横取りしないよう take して使い切りにする)
            inner.label = outer.pending_label.take();
            inner.parent = Some(Box::new(outer));
            for (i, c) in cases.iter().enumerate() {
                match c {
                    SwitchCase::Default(_) => default_at = Some(i),
                    SwitchCase::Case(_, _) => {
                        starts[i] = ops.len();
                        // case本文への入口で判定式を捨てる (no_match 経路でも
                        // 同じ深さになるようにするため)。fallthrough では
                        // 既に捨てた後なので、2回目は来ない。
                        ops.push(Op::Pop);
                        compile_case_body(c, ops, &mut inner)?;
                    }
                }
            }
            if let Some(d) = default_at {
                starts[d] = ops.len();
                compile_case_body(&cases[d], ops, &mut inner)?;
            }
            let end = ops.len();
            for (i, p) in pending.iter().enumerate() {
                patch(ops, &[*p], starts[case_indices(cases, i)]);
            }
            patch(ops, &[no_match], default_at.map(|d| starts[d]).unwrap_or(end));
            patch(ops, &inner.breaks, end);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::Enum { name, props } => {
            for p in props {
                match p {
                    crate::ast::ObjectProp::KeyValue(k, v) => {
                        ops.push(Op::PushKey(k.clone()));
                        compile_expr(v, ops, loop_ctx)?;
                    }
                    crate::ast::ObjectProp::Computed(k, v) => {
                        compile_expr(k, ops, loop_ctx)?;
                        compile_expr(v, ops, loop_ctx)?;
                    }
                    crate::ast::ObjectProp::Spread(_) => {
                        return Err("enum の spread は未対応".into());
                    }
                }
            }
            ops.push(Op::NewObject(props.len()));
            ops.push(Op::StoreVar(name.clone()));
        }
        Stmt::Function {
            name,
            params,
            body,
            is_generator,
        } => {
            let code = compile_function_body(body)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: *is_generator,
            });
            ops.push(Op::StoreVar(name.clone()));
        }
        Stmt::Throw(e) => {
            compile_expr(e, ops, loop_ctx)?;
            ops.push(Op::Throw);
        }
        Stmt::Try {
            body,
            param,
            handler,
            finally,
        } => {
            let has_finally = !finally.is_empty();
            let has_handler = !handler.is_empty() || param.is_some();
            let mut catch_exits: Vec<usize> = Vec::new();

            // try-finally 内の break/continue は finally を経由させる。
            let saved_finally = std::mem::take(&mut loop_ctx.finally_stack);
            if has_finally {
                loop_ctx.finally_stack.push((*finally).clone());
            }

            if has_handler {
                // 正常系: PushHandler → body → PopHandler → Jump(end)
                // 例外系: unwind が catch 部へジャンプし、例外値を積む
                let catch_ip = ops.len();
                ops.push(Op::PushHandler(0));
                for s2 in body {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
                ops.push(Op::PopHandler);
                let j = ops.len();
                ops.push(Op::Jump(0));
                let catch_at = ops.len();
                patch(ops, &[catch_ip], catch_at);
                // --- catch 部 ---
                ops.push(Op::PopHandler);
                match param {
                    Some(name) => ops.push(Op::StoreVar(name.clone())),
                    None => ops.push(Op::Pop),
                }
                for s2 in handler {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
                if has_finally {
                    // catch 経由: finally を実行して終わる (正常系 finally へは流れ込ませない)。
                    ops.push(Op::PopCaught);
                    for s2 in finally {
                        compile_stmt(s2, ops, loop_ctx)?;
                    }
                    catch_exits.push(ops.len());
                    ops.push(Op::Jump(0));
                } else {
                    ops.push(Op::PopCaught);
                }
                // --- 正常系 finally ---
                let normal_finally_at = ops.len();
                patch(ops, &[j], normal_finally_at);
                if has_finally {
                    for s2 in finally {
                        compile_stmt(s2, ops, loop_ctx)?;
                    }
                }
            } else if has_finally {
                // catch が無い try-finally: 例外を一時捕捉して finally を実行し、
                // その後で再 throw する。これにより入れ子の外側 try へ正しく伝播する。
                let catch_ip = ops.len();
                ops.push(Op::PushHandler(0));
                for s2 in body {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
                ops.push(Op::PopHandler);
                let j = ops.len();
                ops.push(Op::Jump(0));
                let catch_at = ops.len();
                patch(ops, &[catch_ip], catch_at);
                // --- finally 部 (例外を捕捉した状態で来る) ---
                // 注意: ここでは PopHandler しない (unwind が既に pop 済み。
                // 二重 pop すると外側のハンドラまで消費してしまう)。
                for s2 in finally {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
                // 再 throw: caught_stack の末尾を投げ直す。
                ops.push(Op::RethrowCaught);
                let end = ops.len();
                patch(ops, &[j], end);
                // --- 正常系 finally ---
                for s2 in finally {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
            } else {
                // try も catch も finally も無い (実質 no-op)。
                for s2 in body {
                    compile_stmt(s2, ops, loop_ctx)?;
                }
            }

            loop_ctx.finally_stack = saved_finally;

            let real_end = ops.len();
            for k in catch_exits.drain(..) {
                patch(ops, &[k], real_end);
            }
        }
        Stmt::Return(arg) => {
            match arg {
                Some(e) => compile_expr(e, ops, loop_ctx)?,
                None => ops.push(Op::ConstUndefined),
            }
            ops.push(Op::Return(None));
        }
        Stmt::Break(Some(label)) => {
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
            // ラベルは直下のループが拾う。ループ以外の文なら中身をそのまま評価。
            let saved = loop_ctx.pending_label.replace(label.clone());
            compile_stmt(body, ops, loop_ctx)?;
            loop_ctx.pending_label = saved;
        }
    }
    Ok(())
}

/// `case`/`default` の本文を並べる。fallthrough は次の本文位置へ飛ぶ。
fn compile_case_body(
    c: &SwitchCase,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    let body = match c {
        SwitchCase::Case(_, b) | SwitchCase::Default(b) => b,
    };
    for s in body {
        compile_stmt(s, ops, loop_ctx)?;
    }
    Ok(())
}

/// i 番目の `case` (default を除く) の cases 内インデックス。
fn case_indices(cases: &[SwitchCase], i: usize) -> usize {
    cases
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c, SwitchCase::Case(_, _)))
        .nth(i)
        .map(|(idx, _)| idx)
        .unwrap_or(0)
}

/// 関数本体を独立した命令列にコンパイルする (末尾に Return を置く)。
fn compile_function_body(body: &[Stmt]) -> Result<Vec<Op>, String> {
    let mut fops = Vec::new();
    for s in body {
        compile_stmt(s, &mut fops, &mut LoopCtx::none())?;
    }
    fops.push(Op::Return(None));
    Ok(fops)
}

/// 代入をコンパイルする。`op` が Some の場合は複合代入 (`x += v` 等)。
/// 二重評価を避けるため、Var は LoadVar/StoreVar、Member/Index は
/// `Compound(op)` (obj と key を VM 側で保持して読み→書く) を使う。
/// 分割代入 (`let [a,b] = x` / `let {x} = o`) のコンパイル。
/// 分割代入の右辺を評価し、パターンへ分配する。
/// 終了時のスタック: [右辺値] (呼出側が Pop または保持する)。
/// 無名関数式に名前を推論する。
/// `var fn = function () {}` / `fn = function () {}` では
/// ES 仕様どおり `fn.name === "fn"` になる。
fn infer_function_name(value: &Expr, name: &str) -> Expr {
    match value {
        Expr::Function { name: fname, .. } if fname == "<anonymous>" => {
            let mut v = value.clone();
            if let Expr::Function { name: slot, .. } = &mut v {
                slot.clone_from(&name.to_string());
            }
            v
        }
        // アロー関数は無名だったので、Function に変換して名前を付ける。
        Expr::Arrow { params, body } => Expr::Function {
            name: name.to_string(),
            params: params.clone(),
            body: body.clone(),
            is_generator: false,
        },
        _ => value.clone(),
    }
}

fn compile_pattern_binding(
    pattern: &crate::ast::BindPattern,
    init: Option<&Expr>,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    // `[fn = function () {}]` のような識別子への無名関数は名前を推論する。
    let hinted = match (pattern, init) {
        (crate::ast::BindPattern::Ident(n), Some(e)) => Some(infer_function_name(e, n)),
        _ => None,
    };
    match hinted.as_ref().or(init) {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    compile_destructure(pattern, ops, loop_ctx)?;
    Ok(())
}

/// スタック上の値に対してパターンを分配する。
/// 前提: スタック先頭が分配対象の値。終了時も同じ値が先頭に残る。
/// (各要素の分配後に Pop するため、全体の深さは変わらない)
fn compile_destructure(
    pattern: &crate::ast::BindPattern,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    use crate::ast::BindPattern;
    match pattern {
        BindPattern::Ident(name) => {
            ops.push(Op::Peek);
            ops.push(Op::StoreVar(name.clone()));
        }
        BindPattern::Default(inner, default) => {
            // 識別子への無名関数/アローの既定値には名前を推論する
            // (`[fn = function () {}]` / `a = () => {}`)。
            let hinted = match inner.as_ref() {
                crate::ast::BindPattern::Ident(n) => infer_function_name(default, n),
                _ => (**default).clone(),
            };
            // [v] -> Peek [v, v] -> nullish なら既定値へ分岐
            ops.push(Op::Peek);
            let ldef = ops.len();
            ops.push(Op::JumpIfNullish(0));
            // 定義済み: テスト用コピーを捨てる -> [v]
            ops.push(Op::Pop);
            let lend = ops.len();
            ops.push(Op::Jump(0));
            // nullish: 元の undefined を捨てて既定値を積む -> [d]
            let at_def = ops.len();
            patch(ops, &[ldef], at_def);
            ops.push(Op::Pop);
            compile_expr(&hinted, ops, loop_ctx)?;
            let at_end = ops.len();
            patch(ops, &[lend], at_end);
            compile_destructure(inner, ops, loop_ctx)?;
        }
        BindPattern::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let Some(p) = item else { continue };
                match p {
                    // rest は残り全部を切り出して束縛する。
                    // (パターンが来る場合も SliceFrom で配列にしてから分配する)
                    BindPattern::ArrayRest(_) | BindPattern::ArrayRestPat(_) => {
                        ops.push(Op::Peek);
                        ops.push(Op::SliceFrom(i));
                        compile_destructure(p, ops, loop_ctx)?;
                        ops.push(Op::Pop);
                    }
                    _ => {
                        ops.push(Op::Peek);
                        ops.push(Op::PushKey(i.to_string()));
                        ops.push(Op::GetIndexDirect);
                        compile_destructure(p, ops, loop_ctx)?;
                        ops.push(Op::Pop);
                    }
                }
            }
        }
        BindPattern::ArrayRest(name) => {
            // 単独の rest (SliceFrom で切り出し済みの値を束縛)。
            ops.push(Op::Peek);
            ops.push(Op::StoreVar(name.clone()));
        }
        BindPattern::ArrayRestPat(inner) => {
            // rest にパターン: 先頭には SliceFrom で切った配列が来ている。
            // (識別子のときと同じく、このパターンを分配して値を残す)
            compile_destructure(inner, ops, loop_ctx)?;
        }
        BindPattern::Assign(target) => {
            // `[o.p] = v` / `{k: a[i]} = v`: 束縛ではなく代入。
            // 先頭の値をスクラッチへ退避し、代入先の式を評価してから書き戻す
            // (JS の評価順: 値 → 参照の object/index → 代入)。
            let slot = next_scratch();
            ops.push(Op::Stash(slot));
            match &**target {
                AssignTarget::Member { object, property } => {
                    compile_expr(object, ops, loop_ctx)?;
                    ops.push(Op::PushKey(property.clone()));
                }
                AssignTarget::Index { object, index } => {
                    compile_expr(object, ops, loop_ctx)?;
                    compile_expr(index, ops, loop_ctx)?;
                }
                AssignTarget::Var(name) => {
                    // `[x] = v` は Ident として来るはずだが、念のため対応する。
                    ops.push(Op::Peek);
                    ops.push(Op::StoreVar(name.clone()));
                    return Ok(());
                }
                AssignTarget::Destructure(_) => {
                    return Err("分割代入の入れ子への代入先は未対応".into());
                }
            }
            ops.push(Op::Unstash(slot));
            ops.push(Op::SetIndex);
        }
        BindPattern::Object(members) => {
            for m in members {
                if m.rest {
                    // rest: 除外キー以外を集めて束縛する。
                    ops.push(Op::Peek);
                    let exclude: Vec<String> = members
                        .iter()
                        .filter(|o| !o.rest)
                        .filter_map(|o| o.property.clone())
                        .collect();
                    ops.push(Op::ObjectRest(exclude));
                    compile_destructure(&m.target, ops, loop_ctx)?;
                    ops.push(Op::Pop);
                    continue;
                }
                // [src] -> [src, src] -> [src, src, key] -> [src, src[key]]
                ops.push(Op::Peek);
                if let Some(e) = &m.computed {
                    compile_expr(e, ops, loop_ctx)?;
                    ops.push(Op::ToStringTop);
                } else if let Some(k) = &m.property {
                    ops.push(Op::PushKey(k.clone()));
                } else {
                    return Err("オブジェクトパターンのキー不明".into());
                }
                ops.push(Op::GetIndexDirect);
                compile_destructure(&m.target, ops, loop_ctx)?;
                ops.push(Op::Pop);
            }
        }
    }
    Ok(())
}

/// `o.p++` / `a[i]--` 等のメンバ更新。Compound 命令で読み→書く。
fn compile_update_member(
    target: &AssignTarget,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    inc: bool,
) -> Result<(), String> {
    let op = if inc { BinOp::Add } else { BinOp::Sub };
    match target {
        AssignTarget::Member { object, property } => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            ops.push(Op::ConstNumber(1.0));
            ops.push(Op::Compound(op));
        }
        AssignTarget::Index { object, index } => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            ops.push(Op::ConstNumber(1.0));
            ops.push(Op::Compound(op));
        }
        AssignTarget::Var(_) | AssignTarget::Destructure(_) => {
            return Err("変数の更新は Var 系で処理".into());
        }
    }
    Ok(())
}

/// `delete o.p` / `delete a[i]` / `delete x`。
/// プロパティ削除は実際に消し、真偽値を返す (JS と同じく識別子は消せない)。
fn compile_delete(
    expr: &Expr,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    match expr {
        Expr::Member { object, property } => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            ops.push(Op::DeleteProp);
        }
        Expr::Index { object, index } => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            ops.push(Op::DeleteProp);
        }
        // それ以外は評価するだけで true (仕様どおり)。
        _ => {
            compile_expr(expr, ops, loop_ctx)?;
            ops.push(Op::Pop);
            ops.push(Op::ConstBool(true));
        }
    }
    Ok(())
}

fn compile_assign(
    target: &AssignTarget,
    value: &Expr,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    op: &Option<BinOp>,
    keep_value: bool,
) -> Result<(), String> {
    match (target, op) {
        (AssignTarget::Destructure(pat), None) => {
            compile_pattern_binding(pat, Some(value), ops, loop_ctx)?;
            // 式として使う場合は右辺値を残す (JS: 代入式は右辺に評価される)。
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
        (AssignTarget::Destructure(_), Some(_)) => {
            return Err("分割代入への複合代入は未対応".into());
        }
        (AssignTarget::Var(name), None) => {
            let hinted = infer_function_name(value, name);
            compile_expr(&hinted, ops, loop_ctx)?;
            // StoreVar はスタックの値を消費する。式として値を残す場合は
            // Peek で複製してからしまう (Member/Index と同じ規約)。
            if keep_value {
                ops.push(Op::Peek);
            }
            ops.push(Op::StoreVar(name.clone()));
        }
        (AssignTarget::Var(name), Some(bin)) => {
            ops.push(Op::LoadVar(name.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Bin(*bin));
            if keep_value {
                ops.push(Op::Peek);
            }
            ops.push(Op::StoreVar(name.clone()));
        }
        (AssignTarget::Member { object, property }, None) => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::SetProp);
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
        (AssignTarget::Member { object, property }, Some(bin)) => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Compound(*bin));
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
        (AssignTarget::Index { object, index }, None) => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::SetIndex);
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
        (AssignTarget::Index { object, index }, Some(bin)) => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Compound(*bin));
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
    }
    Ok(())
}

/// `yield*` の委譲で使う一時変数名の連番。
/// (単調増加させるので eval の再入でも衝突しない)
static YIELD_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// `yield* it` を while ループに展開する。
/// ```text
/// %it = it;
/// while (true) {
///   %res = %it.next();
///   if (%res.done) break;
///   yield %res.value;      // 渡された値は捨てる (一方向委譲)
/// }
/// -> %res.value            // yield* 式の値は反復子の戻り値
/// ```
/// `%` で始まる名前は利用者が書けないため衝突しない。
fn compile_yield_star(
    iter: Option<&Expr>,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    let seq = YIELD_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let it = format!("%yd{seq}$it");
    let res = format!("%yd{seq}$res");
    match iter {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    // 配列・文字列は内部反復子に包む (generator はそのまま通す)。
    ops.push(Op::MakeIter);
    ops.push(Op::StoreVar(it.clone()));
    let top = ops.len();
    // %res = %it.next();
    ops.push(Op::LoadVar(it.clone()));
    ops.push(Op::GetProp("next".to_string()));
    ops.push(Op::Call(0));
    ops.push(Op::StoreVar(res.clone()));
    // if (%res.done) break;
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::GetProp("done".to_string()));
    let jf = ops.len();
    ops.push(Op::JumpIfTrue(0));
    // yield %res.value;
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::GetProp("value".to_string()));
    ops.push(Op::Yield);
    ops.push(Op::LoadSent);
    ops.push(Op::Pop);
    ops.push(Op::Jump(top));
    let end = ops.len();
    patch(ops, &[jf], end);
    // yield* 式の値は %res.value。
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::GetProp("value".to_string()));
    Ok(())
}

fn compile_expr(e: &Expr, ops: &mut Vec<Op>, loop_ctx: &mut LoopCtx) -> Result<(), String> {
    match e {
        Expr::Number(n) => ops.push(Op::ConstNumber(*n)),
        Expr::String(s) => ops.push(Op::ConstString(s.clone())),
        Expr::Bool(b) => ops.push(Op::ConstBool(*b)),
        Expr::Null => ops.push(Op::ConstNull),
        Expr::Identifier(name) => ops.push(Op::LoadVar(name.clone())),
        Expr::Binary { op, left, right } => {
            compile_expr(left, ops, loop_ctx)?;
            compile_expr(right, ops, loop_ctx)?;
            ops.push(match op {
                BinOp::Add => Op::Add,
                BinOp::Sub => Op::Sub,
                BinOp::Mul => Op::Mul,
                BinOp::Div => Op::Div,
                BinOp::Eq => Op::Eq,
                BinOp::Ne => Op::Ne,
                BinOp::Lt => Op::Lt,
                BinOp::Gt => Op::Gt,
                BinOp::Le => Op::Le,
                BinOp::Ge => Op::Ge,
                BinOp::StrictEq => Op::StrictEq,
                BinOp::StrictNe => Op::StrictNe,
                BinOp::Remainder => Op::Rem,
                BinOp::BitAnd => Op::BitAnd,
                BinOp::BitOr => Op::BitOr,
                BinOp::BitXor => Op::BitXor,
                BinOp::Shl => Op::Shl,
                BinOp::Shr => Op::Shr,
                BinOp::UShr => Op::UShr,
                BinOp::Instanceof => Op::Instanceof,
                BinOp::In => Op::In,
            });
        }
        Expr::Logical { op, left, right } => {
            compile_expr(left, ops, loop_ctx)?;
            match op {
                LogicOp::And => {
                    let jf = ops.len();
                    ops.push(Op::JumpIfFalseKeep(0));
                    compile_expr(right, ops, loop_ctx)?;
                    let end = ops.len();
                    patch(ops, &[jf], end);
                }
                LogicOp::Or => {
                    let jt = ops.len();
                    ops.push(Op::JumpIfTrueKeep(0));
                    compile_expr(right, ops, loop_ctx)?;
                    let end = ops.len();
                    patch(ops, &[jt], end);
                }
                LogicOp::Nullish => {
                    // null/undefined のときだけ右辺へ (falsy をMiss扱いしない)。
                    let jnull = ops.len();
                    ops.push(Op::JumpIfNullish(0));
                    let jend = ops.len();
                    ops.push(Op::Jump(0));
                    let right_at = ops.len();
                    patch(ops, &[jnull], right_at);
                    compile_expr(right, ops, loop_ctx)?;
                    let end = ops.len();
                    patch(ops, &[jend], end);
                }
            }
        }
        Expr::Unary { op, expr } => {
            if matches!(op, UnaryOp::Delete) {
                return compile_delete(expr, ops, loop_ctx);
            }
            compile_expr(expr, ops, loop_ctx)?;
            ops.push(match op {
                UnaryOp::Not => Op::Not,
                UnaryOp::Neg => Op::Neg,
                UnaryOp::Typeof => Op::Typeof,
                UnaryOp::Void => Op::Void,
                UnaryOp::Plus => Op::UnaryPlus,
                UnaryOp::BitNot => Op::BitNot,
                UnaryOp::Delete => unreachable!("delete は上で分岐済み"),
            });
        }
        Expr::Member { object, property } => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::GetProp(property.clone()));
        }
        Expr::Index { object, index } => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            ops.push(Op::GetIndex);
        }
        Expr::Call { callee, args } => {
            // メソッド呼出 (`o.m(...)` / `o[k](...)`) は receiver を this に束縛する。
            match callee.as_ref() {
                Expr::Member { object, property } => {
                    compile_expr(object, ops, loop_ctx)?;
                    ops.push(Op::GetMethod(property.clone()));
                    for a in args {
                        compile_expr(a, ops, loop_ctx)?;
                    }
                    ops.push(Op::CallMethod(args.len()));
                }
                Expr::Index { object, index } => {
                    compile_expr(object, ops, loop_ctx)?;
                    compile_expr(index, ops, loop_ctx)?;
                    ops.push(Op::GetMethodIndex);
                    for a in args {
                        compile_expr(a, ops, loop_ctx)?;
                    }
                    ops.push(Op::CallMethod(args.len()));
                }
                other => {
                    compile_expr(other, ops, loop_ctx)?;
                    for a in args {
                        compile_expr(a, ops, loop_ctx)?;
                    }
                    ops.push(Op::Call(args.len()));
                }
            }
        }
        Expr::New { callee, args } => {
            compile_expr(callee, ops, loop_ctx)?;
            for a in args {
                compile_expr(a, ops, loop_ctx)?;
            }
            ops.push(Op::New(args.len()));
        }
        Expr::Array(items) => {
            // 要素ごとに組立てることで spread / elision を同じ経路で扱う。
            // スタック上に配列を置いたまま要素式を評価する (配列は GC の根)。
            ops.push(Op::NewArray(0));
            for it in items {
                match it {
                    ArrayElem::Elem(e) => {
                        compile_expr(e, ops, loop_ctx)?;
                        ops.push(Op::ArrayAppend);
                    }
                    ArrayElem::Hole => {
                        ops.push(Op::ConstUndefined);
                        ops.push(Op::ArrayAppend);
                    }
                    ArrayElem::Spread(e) => {
                        compile_expr(e, ops, loop_ctx)?;
                        ops.push(Op::ArraySpread);
                    }
                }
            }
        }
        Expr::Object(props) => {
            let has_spread = props
                .iter()
                .any(|p| matches!(p, crate::ast::ObjectProp::Spread(_)));
            if !has_spread {
                for p in props {
                    match p {
                        crate::ast::ObjectProp::KeyValue(k, v) => {
                            ops.push(Op::PushKey(k.clone()));
                            compile_expr(v, ops, loop_ctx)?;
                        }
                        crate::ast::ObjectProp::Computed(k, v) => {
                            compile_expr(k, ops, loop_ctx)?;
                            compile_expr(v, ops, loop_ctx)?;
                        }
                        crate::ast::ObjectProp::Spread(_) => unreachable!("spread 無しの分岐"),
                    }
                }
                ops.push(Op::NewObject(props.len()));
            } else {
                // `{...a, b: 1}` は空オブジェクトへ順に足し込む。
                ops.push(Op::NewObject(0));
                for p in props {
                    match p {
                        crate::ast::ObjectProp::KeyValue(k, v) => {
                            ops.push(Op::PushKey(k.clone()));
                            compile_expr(v, ops, loop_ctx)?;
                            ops.push(Op::ObjSet);
                        }
                        crate::ast::ObjectProp::Computed(k, v) => {
                            compile_expr(k, ops, loop_ctx)?;
                            compile_expr(v, ops, loop_ctx)?;
                            ops.push(Op::ObjSet);
                        }
                        crate::ast::ObjectProp::Spread(e) => {
                            compile_expr(e, ops, loop_ctx)?;
                            ops.push(Op::ObjSpread);
                        }
                    }
                }
            }
        }
        Expr::OptionalMember { object, property } => {
            // `obj?.p`: obj が null/undefined なら undefined を返す。
            // JumpIfNullish は「nullishなら捨てて飛ぶ、非nullishなら戻す」ので Peek は不要。
            compile_expr(object, ops, loop_ctx)?;
            let jnull = ops.len();
            ops.push(Op::JumpIfNullish(0));
            ops.push(Op::GetProp(property.clone()));
            let jend = ops.len();
            ops.push(Op::Jump(0));
            let null_at = ops.len();
            patch(ops, &[jnull], null_at);
            ops.push(Op::ConstUndefined);
            let end = ops.len();
            patch(ops, &[jend], end);
        }
        Expr::OptionalCall { callee, args } => {
            compile_expr(callee, ops, loop_ctx)?;
            let jnull = ops.len();
            ops.push(Op::JumpIfNullish(0));
            for a in args {
                compile_expr(a, ops, loop_ctx)?;
            }
            ops.push(Op::Call(args.len()));
            let jend = ops.len();
            ops.push(Op::Jump(0));
            let null_at = ops.len();
            patch(ops, &[jnull], null_at);
            ops.push(Op::ConstUndefined);
            let end = ops.len();
            patch(ops, &[jend], end);
        }
        Expr::Conditional { test, cons, alt } => {
            compile_expr(test, ops, loop_ctx)?;
            let jf = ops.len();
            ops.push(Op::JumpIfFalse(0));
            compile_expr(cons, ops, loop_ctx)?;
            let j = ops.len();
            ops.push(Op::Jump(0));
            let else_at = ops.len();
            patch(ops, &[jf], else_at);
            compile_expr(alt, ops, loop_ctx)?;
            let end = ops.len();
            patch(ops, &[j], end);
        }
        Expr::Yield { value, delegate } => {
            if *delegate {
                return compile_yield_star(value.as_deref(), ops, loop_ctx);
            }
            // yield 式は値をスタックに積んで中断する。再開時は LoadSent で
            // `.next(v)` の引数が yield 式の評価値になる。
            match value {
                Some(e) => compile_expr(e, ops, loop_ctx)?,
                None => ops.push(Op::ConstUndefined),
            }
            ops.push(Op::Yield);
            ops.push(Op::LoadSent);
        }
        Expr::Function {
            name,
            params,
            body,
            is_generator,
        } => {
            let code = compile_function_body(body)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: *is_generator,
            });
        }
        Expr::Arrow { params, body } => {
            let code = compile_function_body(body)?;
            ops.push(Op::MakeFunction {
                name: "<arrow>".to_string(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
                is_generator: false,
            });
        }
        Expr::Assign { target, op, value } => {
            compile_assign(target, value, ops, loop_ctx, op, true)?;
        }
        Expr::Update {
            target,
            inc,
            prefix,
        } => {
            let op = if *inc { BinOp::Add } else { BinOp::Sub };
            match target {
                AssignTarget::Var(name) => {
                    if *prefix {
                        // prefix: 新しい値を返す。
                        // [old] -> 加算して [new] -> Peek で [new, new] ->
                        // StoreVar が new を消費 -> new が残る。
                        ops.push(Op::LoadVar(name.clone()));
                        ops.push(Op::ConstNumber(1.0));
                        ops.push(Op::Bin(op));
                        ops.push(Op::Peek);
                        ops.push(Op::StoreVar(name.clone()));
                    } else {
                        // postfix: 加算前の値を返す。
                        // [old] -> Peek で [old, old] -> 加算して [old, new] ->
                        // StoreVar が new を消費 -> old が残る。
                        ops.push(Op::LoadVar(name.clone()));
                        ops.push(Op::Peek);
                        ops.push(Op::ConstNumber(1.0));
                        ops.push(Op::Bin(op));
                        ops.push(Op::StoreVar(name.clone()));
                    }
                }
                _ => {
                    compile_update_member(target, ops, loop_ctx, *inc)?;
                }
            }
        }
        // `this` はレキシカルenvの束縛を見る (無ければ globalThis)。
        // コンストラクタ呼出では do_new が env に束縛する。
        Expr::This => ops.push(Op::LoadThis),
        // カンマ演算子: 最後以外は値を捨てて、最後の値を残す。
        Expr::Sequence(items) => {
            for e in &items[..items.len().saturating_sub(1)] {
                compile_expr(e, ops, loop_ctx)?;
                ops.push(Op::Pop);
            }
            if let Some(last) = items.last() {
                compile_expr(last, ops, loop_ctx)?;
            } else {
                ops.push(Op::ConstUndefined);
            }
        }
        Expr::Template(parts) => {
            for p in parts {
                match p {
                    crate::ast::TemplatePart::Str(s) => ops.push(Op::ConstString(s.clone())),
                    crate::ast::TemplatePart::Expr(e) => compile_expr(e, ops, loop_ctx)?,
                }
            }
            ops.push(Op::Concat(parts.len()));
        }
    }
    Ok(())
}
