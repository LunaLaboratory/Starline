import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

# VarDecl: Pop を追加
old = """        Stmt::VarDecl { target, init, .. } => {
            compile_pattern_binding(target, init.as_ref(), ops, loop_ctx)?;
        }"""
new = """        Stmt::VarDecl { target, init, .. } => {
            compile_pattern_binding(target, init.as_ref(), ops, loop_ctx)?;
            ops.push(Op::Pop);
        }"""
assert s.count(old) == 1, ("vardecl", s.count(old))
s = s.replace(old, new, 1)

# Destructure-assign: keep に応じて Pop
old2 = """        (AssignTarget::Destructure(pat), None) => {
            compile_pattern_binding(pat, Some(value), ops, loop_ctx)?;
        }"""
new2 = """        (AssignTarget::Destructure(pat), None) => {
            compile_pattern_binding(pat, Some(value), ops, loop_ctx)?;
            ops.push(Op::Pop);
        }"""
assert s.count(old2) == 1, ("ds assign", s.count(old2))
s = s.replace(old2, new2, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("callers balanced")
