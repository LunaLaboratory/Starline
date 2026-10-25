import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

# 1) 名前推論ヘルパを compile_pattern_binding の直前に置く
anchor = "fn compile_pattern_binding("
helper = '''/// 無名関数式に名前を推論する。
/// `var fn = function () {}` / `fn = function () {}` では
/// ES 仕様どおり `fn.name === "fn"` になる。
fn infer_function_name(value: &Expr, name: &str) -> Expr {
    match value {
        Expr::Function { name: fname, .. } if fname == "<anonymous>" => {
            let mut v = value.clone();
            if let Expr::Function { name, .. } = &mut v {
                *name = name.to_string();
            }
            v
        }
        _ => value.clone(),
    }
}

'''
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, helper + anchor, 1)

# 2) compile_pattern_binding で名前推論を使う
old = """    match init {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    compile_destructure(pattern, ops, loop_ctx)?;
    Ok(())
}"""
new = """    // `[fn = function () {}]` のような識別子への無名関数は名前を推論する。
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
}"""
assert s.count(old) == 1, ("pattern binding", s.count(old))
s = s.replace(old, new, 1)

# 3) 代入 (`fn = function () {}`) でも推論
old = """        (AssignTarget::Var(name), None) => {
            compile_expr(value, ops, loop_ctx)?;"""
new = """        (AssignTarget::Var(name), None) => {
            let hinted = infer_function_name(value, name);
            compile_expr(&hinted, ops, loop_ctx)?;"""
assert s.count(old) == 1, ("assign var", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("name inference ok")
