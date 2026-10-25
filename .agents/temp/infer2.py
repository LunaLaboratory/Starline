import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

# 1) infer_function_name を arrow にも対応させる
old = """fn infer_function_name(value: &Expr, name: &str) -> Expr {
    match value {
        Expr::Function { name: fname, .. } if fname == "<anonymous>" => {
            let mut v = value.clone();
            if let Expr::Function { name: slot, .. } = &mut v {
                slot.clone_from(&name.to_string());
            }
            v
        }
        _ => value.clone(),
    }
}"""
new = """fn infer_function_name(value: &Expr, name: &str) -> Expr {
    match value {
        Expr::Function { name: fname, .. } if fname == "<anonymous>" => {
            let mut v = value.clone();
            if let Expr::Function { name: slot, .. } = &mut v {
                slot.clone_from(&name.to_string());
            }
            v
        }
        // アロー関数は無名だったので、Function に変換して名前を付ける。
        Expr::Arrow { params, body } => Expr::Function {
            name: name.to_string(),
            params: params.clone(),
            body: body.clone(),
            is_generator: false,
        },
        _ => value.clone(),
    }
}"""
assert s.count(old) == 1, ("infer", s.count(old))
s = s.replace(old, new, 1)

# 2) 既定値の中の無名関数にも名前を推論する
old = """        BindPattern::Default(inner, default) => {
            // [v] -> Peek [v, v] -> nullish なら既定値へ分岐
            ops.push(Op::Peek);"""
new = """        BindPattern::Default(inner, default) => {
            // 識別子への無名関数/アローの既定値には名前を推論する
            // (`[fn = function () {}]` / `a = () => {}`)。
            let hinted = match inner.as_ref() {
                crate::ast::BindPattern::Ident(n) => infer_function_name(default, n),
                _ => (**default).clone(),
            };
            // [v] -> Peek [v, v] -> nullish なら既定値へ分岐
            ops.push(Op::Peek);"""
assert s.count(old) == 1, ("default arm", s.count(old))
s = s.replace(old, new, 1)

old = """            let at_def = ops.len();
            patch(ops, &[ldef], at_def);
            ops.push(Op::Pop);
            compile_expr(default, ops, loop_ctx)?;"""
new = """            let at_def = ops.len();
            patch(ops, &[ldef], at_def);
            ops.push(Op::Pop);
            compile_expr(&hinted, ops, loop_ctx)?;"""
assert s.count(old) == 1, ("default compile", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("arrow + default inference ok")
