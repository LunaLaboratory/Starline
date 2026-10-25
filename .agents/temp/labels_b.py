import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

# break/continue のラベルを受け取る (JS・TS の 2 箇所)
old = """        Statement::BreakStatement(_) => Ok(Stmt::Break),
        Statement::ContinueStatement(_) => Ok(Stmt::Continue),"""
new = """        Statement::BreakStatement(b) => Ok(Stmt::Break(
            b.label.as_ref().map(|l| l.name.to_string()),
        )),
        Statement::ContinueStatement(c) => Ok(Stmt::Continue(
            c.label.as_ref().map(|l| l.name.to_string()),
        )),"""
cnt = s.count(old)
assert cnt == 2, ("break/continue", cnt)
s = s.replace(old, new)

# LabeledStatement (TS 側)
old = """        Statement::WhileStatement(w) => {
            let test = convert_ts_expr(&w.test)?;
            let body = convert_ts_body_or_stmt(&w.body)?;
            Ok(Stmt::While { test, body })
        }"""
new = old + """
        Statement::LabeledStatement(l) => Ok(Stmt::Labeled {
            label: l.label.name.to_string(),
            body: Box::new(convert_ts_stmt_inner(&l.body)?),
        }),"""
assert s.count(old) == 1, ("ts while", s.count(old))
s = s.replace(old, new, 1)

# LabeledStatement (JS 側)
old = """        Statement::WhileStatement(w) => {
            let test = convert_expr(&w.test)?;
            let body = match &w.body {
                oxc_ast::ast::Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::While { test, body })
        }"""
new = old + """
        Statement::LabeledStatement(l) => Ok(Stmt::Labeled {
            label: l.label.name.to_string(),
            body: Box::new(convert_stmt(&l.body)?),
        }),"""
assert s.count(old) == 1, ("js while", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("parser ok")
