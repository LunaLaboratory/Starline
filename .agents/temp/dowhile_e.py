import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

old = """        Stmt::For {
            init,
            test,
            update,
            body,
        } => {"""
new = """        Stmt::DoWhile { body, test } => {
            // do body while (test) は本文を先に実行してからテストへ。
            let mut inner = LoopCtx::nested();
            let outer = std::mem::replace(loop_ctx, LoopCtx::none());
            inner.finally_stack = outer.finally_stack.clone();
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
        } => {"""
assert s.count(old) == 1, ("dowhile", s.count(old))
s = s.replace(old, new, 1)

old = """        Expr::Template(parts) => {"""
new = """        // カンマ演算子: 最後以外は値を捨てて、最後の値を残す。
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
        Expr::Template(parts) => {"""
assert s.count(old) == 1, ("sequence", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("compiler ok")
