import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

old = """        Expression::ArrayExpression(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el.as_expression() {
                    Some(e) => items.push(convert_expr(e)?),
                    None => return Err("配列の穴(spread/elision)は未対応".into()),
                }
            }
            Ok(Expr::Array(items))
        }"""
new = old + """
        Expression::SequenceExpression(seq) => {
            let mut items = Vec::new();
            for e in seq.expressions.iter() {
                items.push(convert_expr(e)?);
            }
            Ok(Expr::Sequence(items))
        }"""
assert s.count(old) == 1, ("seq js", s.count(old))
s = s.replace(old, new, 1)

old = """        Statement::WhileStatement(w) => {
            let test = convert_ts_expr(&w.test)?;
            let body = convert_ts_body_or_stmt(&w.body)?;
            Ok(Stmt::While { test, body })
        }"""
new = old + """
        Statement::DoWhileStatement(d) => {
            let test = convert_ts_expr(&d.test)?;
            let body = convert_ts_body_or_stmt(&d.body)?;
            Ok(Stmt::DoWhile { body, test })
        }"""
assert s.count(old) == 1, ("ts while", s.count(old))
s = s.replace(old, new, 1)

old = """        Statement::WhileStatement(w) => {
            let test = convert_expr(&w.test)?;
            let body = match &w.body {
                oxc_ast::ast::Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::While { test, body })
        }"""
new = old + """
        Statement::DoWhileStatement(d) => {
            let test = convert_expr(&d.test)?;
            let body = match &d.body {
                oxc_ast::ast::Statement::BlockStatement(b) => convert_body(&b.body)?,
                other => vec![convert_stmt(other)?],
            };
            Ok(Stmt::DoWhile { body, test })
        }"""
assert s.count(old) == 1, ("js while", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("parser statements ok")
