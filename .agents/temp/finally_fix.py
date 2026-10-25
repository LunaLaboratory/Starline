import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

old = """        Stmt::Break => {
            let fns = loop_ctx.finally_stack.clone();
            for f in fns.iter().rev() {
                for s in f {
                    compile_stmt(s, ops, loop_ctx)?;
                }
            }
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.breaks.push(idx);
        }
        Stmt::Continue => {
            let fns = loop_ctx.finally_stack.clone();
            for f in fns.iter().rev() {
                for s in f {
                    compile_stmt(s, ops, loop_ctx)?;
                }
            }
            let idx = ops.len();
            ops.push(Op::Jump(0));
            loop_ctx.continues.push(idx);
        }"""
new = """        Stmt::Break => {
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
assert s.count(old) == 1, ("break/continue", s.count(old))
s = s.replace(old, new, 1)

# ヘルパーを compile_stmt の直前に置く
anchor = "fn compile_stmt(s: &Stmt, ops: &mut Vec<Op>, loop_ctx: &mut LoopCtx) -> Result<(), String> {"
helper = '''/// break/continue のとき、外へ出る前に実行する finally 本文を展開する。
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

''' + anchor
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, helper, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("finally emission fixed")
