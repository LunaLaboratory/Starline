import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

old = """        Expr::Yield { value } => {
            // yield 式は値をスタックに積んで中断する。再開時は undefined になる。
            match value {
                Some(e) => compile_expr(e, ops, loop_ctx)?,
                None => ops.push(Op::ConstUndefined),
            }
            ops.push(Op::Yield);
            ops.push(Op::ConstUndefined);
        }"""
new = """        Expr::Yield { value, delegate } => {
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
        }"""
assert s.count(old) == 1, ("yield", s.count(old))
s = s.replace(old, new, 1)

helper = '''/// `yield*` の委譲で使う一時変数名の連番。
/// (単調増加させるので eval の再入でも衝突しない)
static YIELD_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// `yield* it` を while ルーブに展開する。
/// ```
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
    ops.push(Op::StoreVar(it.clone()));
    let top = ops.len();
    // %res = %it.next();
    ops.push(Op::LoadVar(it.clone()));
    ops.push(Op::ConstString("next".to_string()));
    ops.push(Op::GetProp);
    ops.push(Op::Call(0));
    ops.push(Op::StoreVar(res.clone()));
    // if (%res.done) break;
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::ConstString("done".to_string()));
    ops.push(Op::GetProp);
    let jf = ops.len();
    ops.push(Op::JumpIfTrue(0));
    // yield %res.value;
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::ConstString("value".to_string()));
    ops.push(Op::GetProp);
    ops.push(Op::Yield);
    ops.push(Op::LoadSent);
    ops.push(Op::Pop);
    ops.push(Op::Jump(top));
    let end = ops.len();
    patch(ops, &[jf], end);
    // yield* 式の値は %res.value。
    ops.push(Op::LoadVar(res.clone()));
    ops.push(Op::ConstString("value".to_string()));
    ops.push(Op::GetProp);
    Ok(())
}

'''
anchor = "fn compile_expr(e: &Expr, ops: &mut Vec<Op>, loop_ctx: &mut LoopCtx) -> Result<(), String> {"
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, helper + anchor, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("compiler yield* inserted")
