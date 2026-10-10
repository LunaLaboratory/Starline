//! Bang内部AST → バイトコードへのコンパイラ。

use crate::ast::{AssignTarget, BinOp, Expr, LogicOp, Stmt, SwitchCase, UnaryOp};
use crate::vm::Op;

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
    parent: Option<Box<LoopCtx>>,
}

impl LoopCtx {
    fn none() -> Self {
        Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            parent: None,
        }
    }

    fn nested() -> Box<Self> {
        Box::new(Self {
            breaks: Vec::new(),
            continues: Vec::new(),
            parent: Some(Box::new(Self::none())),
        })
    }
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

fn compile_stmt(s: &Stmt, ops: &mut Vec<Op>, loop_ctx: &mut LoopCtx) -> Result<(), String> {
    match s {
        Stmt::Expression(e) => {
            compile_expr(e, ops, loop_ctx)?;
            ops.push(Op::Pop);
        }
        Stmt::VarDecl { name, init, .. } => {
            match init {
                Some(e) => compile_expr(e, ops, loop_ctx)?,
                None => ops.push(Op::ConstUndefined),
            }
            ops.push(Op::StoreVar(name.clone()));
        }
        Stmt::Assign { target, op, value } => {
            compile_assign(target, value, ops, loop_ctx, op)?;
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
            inner.parent = Some(Box::new(std::mem::replace(loop_ctx, LoopCtx::none())));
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
            inner.parent = Some(Box::new(std::mem::replace(loop_ctx, LoopCtx::none())));
            for s2 in body {
                compile_stmt(s2, ops, &mut inner)?;
            }
            let (cont, brk) = (inner.continues.clone(), inner.breaks.clone());
            patch(ops, &cont, top);
            if let Some(u) = update {
                compile_expr(u, ops, loop_ctx)?;
                ops.push(Op::Pop);
            }
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &exits, end);
            patch(ops, &brk, end);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::ForIn {
            name,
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
            ops.push(Op::StoreVar(name.clone()));
            let mut inner = LoopCtx::nested();
            inner.parent = Some(Box::new(std::mem::replace(loop_ctx, LoopCtx::none())));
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
            name,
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
            ops.push(Op::StoreVar(name.clone()));
            let mut inner = LoopCtx::nested();
            inner.parent = Some(Box::new(std::mem::replace(loop_ctx, LoopCtx::none())));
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
            inner.parent = Some(Box::new(std::mem::replace(loop_ctx, LoopCtx::none())));
            for (i, c) in cases.iter().enumerate() {
                match c {
                    SwitchCase::Default(_) => default_at = Some(i),
                    SwitchCase::Case(_, _) => {
                        starts[i] = ops.len();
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
                }
            }
            ops.push(Op::NewObject(props.len()));
            ops.push(Op::StoreVar(name.clone()));
        }
        Stmt::Function { name, params, body } => {
            let code = compile_function_body(body)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
            });
            ops.push(Op::StoreVar(name.clone()));
        }
        Stmt::Throw(e) => {
            compile_expr(e, ops, loop_ctx)?;
            ops.push(Op::Throw);
        }
        Stmt::Try { body, param, handler } => {
            // 正常系: PushHandler → body → PopHandler。例外系: ハンドラが捕获してcatch本文へ。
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
            ops.push(Op::PopHandler);
            match param {
                Some(name) => ops.push(Op::StoreVar(name.clone())),
                None => ops.push(Op::Pop),
            }
            for s2 in handler {
                compile_stmt(s2, ops, loop_ctx)?;
            }
            let end = ops.len();
            patch(ops, &[j], end);
        }
        Stmt::Return(arg) => {
            match arg {
                Some(e) => compile_expr(e, ops, loop_ctx)?,
                None => ops.push(Op::ConstUndefined),
            }
            ops.push(Op::Return(None));
        }
        Stmt::Break => {
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.breaks.push(idx);
        }
        Stmt::Continue => {
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.continues.push(idx);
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
fn compile_assign(
    target: &AssignTarget,
    value: &Expr,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    op: &Option<BinOp>,
) -> Result<(), String> {
    match (target, op) {
        (AssignTarget::Var(name), None) => {
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::StoreVar(name.clone()));
        }
        (AssignTarget::Var(name), Some(bin)) => {
            ops.push(Op::LoadVar(name.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Bin(*bin));
            ops.push(Op::StoreVar(name.clone()));
        }
        (AssignTarget::Member { object, property }, None) => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::SetProp);
        }
        (AssignTarget::Member { object, property }, Some(bin)) => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Compound(*bin));
        }
        (AssignTarget::Index { object, index }, None) => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::SetIndex);
        }
        (AssignTarget::Index { object, index }, Some(bin)) => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Compound(*bin));
        }
    }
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
            compile_expr(expr, ops, loop_ctx)?;
            ops.push(match op {
                UnaryOp::Not => Op::Not,
                UnaryOp::Neg => Op::Neg,
                UnaryOp::Typeof => Op::Typeof,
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
            compile_expr(callee, ops, loop_ctx)?;
            for a in args {
                compile_expr(a, ops, loop_ctx)?;
            }
            ops.push(Op::Call(args.len()));
        }
        Expr::Array(items) => {
            for it in items {
                compile_expr(it, ops, loop_ctx)?;
            }
            ops.push(Op::NewArray(items.len()));
        }
        Expr::Object(props) => {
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
                }
            }
            ops.push(Op::NewObject(props.len()));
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
        Expr::Function { name, params, body } => {
            let code = compile_function_body(body)?;
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
            });
        }
        Expr::Arrow { params, body } => {
            let code = compile_function_body(body)?;
            ops.push(Op::MakeFunction {
                name: "<arrow>".to_string(),
                params: params.clone(),
                code: std::rc::Rc::new(code),
            });
        }
        Expr::Assign { target, op, value } => {
            compile_assign(target, value, ops, loop_ctx, op)?;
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
