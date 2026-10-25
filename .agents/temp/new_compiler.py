import io

# ===== 3) compiler.rs: Expr::New -> Op::New =====
p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()
anchor = """        Expr::Call { callee, args } => {"""
assert s.count(anchor) == 1, ("call anchor", s.count(anchor))
# Call のコンパイル本体を確認してから挿入
i = s.index(anchor)
# Call 本体の終わり (次の Expr:: アーム) を探す
j = s.index("        Expr::", i + len(anchor))
call_body = s[i:j]
new_block = anchor + """
            compile_expr(callee, ops, loop_ctx)?;
            for a in args {
                compile_expr(a, ops, loop_ctx)?;
            }
            ops.push(Op::Call(args.len()));
        }
        Expr::New { callee, args } => {
            compile_expr(callee, ops, loop_ctx)?;
            for a in args {
                compile_expr(a, ops, loop_ctx)?;
            }
            ops.push(Op::New(args.len()));
"""
# 既存 Call 本体を new_block の Call 部分と差し替えではなく、新アームだけ追加する。
# まず既存の Call アーム全体を取得する。
old_full = s[i:j]
# old_full は "Expr::Call { callee, args } => {\n ... \n        }\n" のはず
assert old_full.rstrip().endswith("}"), old_full[-80:]
insert = """        Expr::New { callee, args } => {
            compile_expr(callee, ops, loop_ctx)?;
            for a in args {
                compile_expr(a, ops, loop_ctx)?;
            }
            ops.push(Op::New(args.len()));
        }
"""
s = s[:i] + old_full + insert + s[j:]
io.open(p, "w", encoding="utf-8").write(s)
print("compiler New arm added")
