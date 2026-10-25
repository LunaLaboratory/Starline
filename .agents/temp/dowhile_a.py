import io

# ---- ast.rs: DoWhile と Sequence ----
p = "projects/software/bang-runtime/crates/bang-engine/src/ast.rs"
s = io.open(p, encoding="utf-8").read()

old = """    /// 三項演算子 `test ? cons : alt`"""
new = """    /// `do body while (test)`
    DoWhile {
        body: Vec<Stmt>,
        test: Box<Expr>,
    },
    /// カンマ演算子 `a, b` (最後の式の値を返す)
    Sequence(Vec<Expr>),
    /// 三項演算子 `test ? cons : alt`"""
assert s.count(old) == 1, ("ast expr", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("ast ok")

# ---- parser.rs: do-while と comma ----
p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

old = """        Expression::ArrayExpression(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el.as_expression() {
                    Some(e) => items.push(convert_ts_expr(e)?),
                    None => return Err("配列の穴(spread/elision)は未対応".into()),
                }
            }
            Ok(Expr::Array(items))
        }"""
new = """        Expression::ArrayExpression(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el.as_expression() {
                    Some(e) => items.push(convert_ts_expr(e)?),
                    None => return Err("配列の穴(spread/elision)は未対応".into()),
                }
            }
            Ok(Expr::Array(items))
        }
        Expression::SequenceExpression(seq) => {
            // カンマ演算子: 各式を順に評評価し、最後の値を返す。
            let mut items = Vec::new();
            for e in seq.expressions.iter() {
                items.push(convert_ts_expr(e)?);
            }
            Ok(Expr::Sequence(items))
        }"""
assert s.count(old) == 1, ("seq ts", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("parser expr ok")
