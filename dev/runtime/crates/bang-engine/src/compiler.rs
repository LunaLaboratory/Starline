//! Bang内部AST → バイトコードへのコンパイラ。

use crate::ast::{BinOp, Expr, LogicOp, Stmt};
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

/// 未パッチのジャンプ位置を確定させる。ジャンプ命令の種別を網羅する点に注意。
fn patch(ops: &mut [Op], targets: &[usize], target: usize) {
    for &t in targets {
        match &mut ops[t] {
            Op::Jump(t2)
            | Op::JumpIfFalse(t2)
            | Op::JumpIfFalseKeep(t2)
            | Op::JumpIfTrueKeep(t2) => *t2 = target,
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
        Stmt::Assign { name, value } => {
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::StoreVar(name.clone()));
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
            let cont_targets = inner.continues.clone();
            let break_targets = inner.breaks.clone();
            patch(ops, &cont_targets, top);
            ops.push(Op::Jump(top));
            let end = ops.len();
            patch(ops, &[jf], end);
            patch(ops, &break_targets, end);
            *loop_ctx = *inner.parent.unwrap();
        }
        Stmt::Function { name, params, body } => {
            let mut fops = Vec::new();
            for s2 in body {
                compile_stmt(s2, &mut fops, &mut LoopCtx::none())?;
            }
            fops.push(Op::Return(None));
            ops.push(Op::MakeFunction {
                name: name.clone(),
                params: params.clone(),
                code: std::rc::Rc::new(fops),
            });
            ops.push(Op::StoreVar(name.clone()));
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
            }
        }
        Expr::Member { object, property } => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::GetProp(property.clone()));
        }
        Expr::Call { callee, args } => {
            compile_expr(callee, ops, loop_ctx)?;
            for a in args {
                compile_expr(a, ops, loop_ctx)?;
            }
            ops.push(Op::Call(args.len()));
        }
    }
    Ok(())
}
