import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

# 1) Stmt::Assign: keep_value=false
old = """        Stmt::Assign { target, op, value } => {
            compile_assign(target, value, ops, loop_ctx, op)?;
        }"""
new = """        Stmt::Assign { target, op, value } => {
            // 文形式の代入は値を残さない (SetProp/SetIndex/Compound の
            // 戻り値は捨てる。残すとスタックがずれ、Return 時の値を壊す)。
            compile_assign(target, value, ops, loop_ctx, op, false)?;
        }"""
assert s.count(old) == 1, ("stmt assign", s.count(old))
s = s.replace(old, new, 1)

# 2) Expr::Assign: keep_value=true
old2 = """        Expr::Assign { target, op, value } => {
            compile_assign(target, value, ops, loop_ctx, op)?;
        }"""
new2 = """        Expr::Assign { target, op, value } => {
            compile_assign(target, value, ops, loop_ctx, op, true)?;
        }"""
assert s.count(old2) == 1, ("expr assign", s.count(old2))
s = s.replace(old2, new2, 1)

# 3) compile_assign に keep_value を追加
old3 = """fn compile_assign(
    target: &AssignTarget,
    value: &Expr,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    op: &Option<BinOp>,
) -> Result<(), String> {"""
new3 = """fn compile_assign(
    target: &AssignTarget,
    value: &Expr,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
    op: &Option<BinOp>,
    keep_value: bool,
) -> Result<(), String> {"""
assert s.count(old3) == 1, ("sig", s.count(old3))
s = s.replace(old3, new3, 1)

# 4) SetProp/SetIndex/Compound の後に keep_value=false なら Pop
for opname in ["Op::SetProp;", "Op::SetIndex;"]:
    old4 = f"""            compile_expr(value, ops, loop_ctx)?;
            ops.push({opname}"""
    # Member/Index の4箇所 (None/Some) を個別に処理するため、まず該当ブロック全体を置換
    pass

io.open(p, "w", encoding="utf-8").write(s)
print("step 1-3 done")
