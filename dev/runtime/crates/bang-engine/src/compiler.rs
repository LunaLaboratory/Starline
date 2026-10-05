//! Bang内部AST → バイトコードへのコンパイラ (初版は最小命令セット)。

use crate::ast::{BinOp, Expr, Stmt, VarKind};
use crate::vm::Op;

pub fn compile(stmts: &[Stmt]) -> Result<Vec<Op>, String> {
    let mut ops = Vec::new();
    for s in stmts {
        compile_stmt(s, &mut ops)?;
    }
    ops.push(Op::Halt);
    Ok(ops)
}

fn compile_stmt(s: &Stmt, ops: &mut Vec<Op>) -> Result<(), String> {
    match s {
        Stmt::Expression(e) => {
            compile_expr(e, ops)?;
            ops.push(Op::Pop);
            Ok(())
        }
        Stmt::VarDecl { name, init, .. } => {
            match init {
                Some(e) => compile_expr(e, ops)?,
                None => ops.push(Op::ConstUndefined),
            }
            ops.push(Op::StoreVar(name.clone()));
            Ok(())
        }
        Stmt::Block(body) => {
            for s2 in body {
                compile_stmt(s2, ops)?;
            }
            Ok(())
        }
    }
}

fn compile_expr(e: &Expr, ops: &mut Vec<Op>) -> Result<(), String> {
    match e {
        Expr::Number(n) => ops.push(Op::ConstNumber(*n)),
        Expr::String(s) => ops.push(Op::ConstString(s.clone())),
        Expr::Bool(b) => ops.push(Op::ConstBool(*b)),
        Expr::Null => ops.push(Op::ConstNull),
        Expr::Identifier(name) => ops.push(Op::LoadVar(name.clone())),
        Expr::Binary { op, left, right } => {
            compile_expr(left, ops)?;
            compile_expr(right, ops)?;
            ops.push(match op {
                BinOp::Add => Op::Add,
                BinOp::Sub => Op::Sub,
                BinOp::Mul => Op::Mul,
                BinOp::Div => Op::Div,
                BinOp::Eq => Op::Eq,
                BinOp::Ne => Op::Ne,
            });
        }
        Expr::Member { object, property } => {
            compile_expr(object, ops)?;
            ops.push(Op::GetProp(property.clone()));
        }
        Expr::Call { callee, args } => {
            compile_expr(callee, ops)?;
            for a in args {
                compile_expr(a, ops)?;
            }
            ops.push(Op::Call(args.len()));
        }
    }
    Ok(())
}
