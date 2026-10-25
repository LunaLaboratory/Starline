import io

# ---- ast.rs: Yield に delegate フラグを追加 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/ast.rs"
s = io.open(p, encoding="utf-8").read()
old = """    /// `yield expr` / `yield` (generator 内でのみ有効。`yield*` は未対応)。
    Yield {
        value: Option<Box<Expr>>,
    },"""
new = """    /// `yield expr` / `yield` (generator 内でのみ有効)。
    /// `delegate` が真なら `yield*` (別の反復子に委譲する)。
    Yield {
        value: Option<Box<Expr>>,
        delegate: bool,
    },"""
assert s.count(old) == 1, ("ast", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("ast ok")

# ---- parser.rs: delegate を伝達 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()
old = """        Expression::YieldExpression(y) => {
            if y.delegate {
                return Err("yield* は未対応".into());
            }
            Ok(Expr::Yield {
                value: match &y.argument {
                    Some(e) => Some(Box::new(convert_ts_expr(e)?)),
                    None => None,
                },
            })"""
new = """        Expression::YieldExpression(y) => Ok(Expr::Yield {
            delegate: y.delegate,
            value: match &y.argument {
                Some(e) => Some(Box::new(convert_ts_expr(e)?)),
                None => None,
            },
        }),"""
assert s.count(old) == 1, ("parser0", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("parser ok (yield*)")
