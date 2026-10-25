import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

# JS 側 convert_expr の ArrayExpression の直後にも SequenceExpression を追加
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
new = """        Expression::ArrayExpression(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el.as_expression() {
                    Some(e) => items.push(convert_expr(e)?),
                    None => return Err("配列の穴(spread/elision)は未対応".into()),
                }
            }
            Ok(Expr::Array(items))
        }
        Expression::SequenceExpression(seq) => {
            // カンマ演算子: 各式を順に評価し、最後の値を返す。
            let mut items = Vec::new();
            for e in seq.expressions.iter() {
                items.push(convert_expr(e)?);
            }
            Ok(Expr::Sequence(items))
        }"""
assert s.count(old) == 1, ("seq js", s.count(old))
s = s.replace(old, new, 1)

# ---- Statement 側: do-while (JS と TS の両方) ----
for fn_name, conv in (("Stmt::DoWhile 変換", "convert_stmt"), ("TS do-while 変換", "convert_ts_stmt_inner")):
    anchor = """        Statement::WhileStatement(w) => {"""
    assert s.count(anchor) >= 1, ("while anchor", fn_name)

# convert_stmt 側
old = """fn convert_stmt(s: &oxc_ast::ast::Statement) -> Result<Stmt, String> {"""
# convert_stmt 内の While 変換の直後に DoWhile を挿入するため、While の腕を探す
idx = s.index("fn convert_stmt(")
end = s.index("fn convert_ts_body_or_stmt(")
body = s[idx:end]
assert "Statement::WhileStatement(w) => {" in body, "while in convert_stmt"
io.open(p, "w", encoding="utf-8").write(s)
print("seq js ok")
