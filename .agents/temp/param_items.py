import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

old = """    let mut out = Vec::new();
    let mut prologue = Vec::new();
    for (i, p) in items.iter().enumerate() {
        match &p.pattern {
            oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                out.push(id.name.to_string())
            }
            other => {
                let tmp = format!("__bang_arg{i}");
                out.push(tmp.clone());
                prologue.push(Stmt::Assign {
                    target: AssignTarget::Destructure(convert_bind_pattern(other)?),
                    op: None,
                    value: Expr::Identifier(tmp),
                });
            }
        }
    }
    Ok((out, prologue))"""
new = """    let mut out = Vec::new();
    let mut prologue = Vec::new();
    for (i, p) in items.iter().enumerate() {
        let pat = convert_bind_pattern(&p.pattern)?;
        // 既定値 (`b = 10`) は oxc では FormalParameter::initializer に入る。
        // パターン側に織り込んで BindPattern::Default にする。
        let pat = match &p.initializer {
            Some(def) => BindPattern::Default(Box::new(pat), Box::new(convert_expr(def)?)),
            None => pat,
        };
        match pat {
            // 識別子で既定値も無ければ、そのまま引数名に使う。
            BindPattern::Ident(name) => out.push(name),
            // パターン (または既定値付き) は一時名で受け取り、
            // 本体先頭の prologue で分配する。
            pat => {
                let tmp = format!("__bang_arg{i}");
                out.push(tmp.clone());
                prologue.push(Stmt::Assign {
                    target: AssignTarget::Destructure(pat),
                    op: None,
                    value: Expr::Identifier(tmp),
                });
            }
        }
    }
    Ok((out, prologue))"""
assert s.count(old) == 1, ("param_items", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("param items patched")
