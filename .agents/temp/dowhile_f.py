import io

p = "projects/software/bang-runtime/crates/bang-engine/src/ast.rs"
s = io.open(p, encoding="utf-8").read()

# 1) Expr 側に誤って入った DoWhile を除去し、Stmt 側へ移す
bad = """    /// `do body while (test)`
    DoWhile {
        body: Vec<Stmt>,
        test: Box<Expr>,
    },
    /// カンマ演算子 `a, b` (最後の式の値を返す)
    Sequence(Vec<Expr>),
"""
assert s.count(bad) == 1, ("bad", s.count(bad))
s = s.replace(bad, """    /// カンマ演算子 `a, b` (最後の式の値を返す)
    Sequence(Vec<Expr>),
""", 1)

# 2) Stmt の While の後に DoWhile を追加
old = """    While {
        test: Expr,
        body: Vec<Stmt>,
    },"""
new = """    While {
        test: Expr,
        body: Vec<Stmt>,
    },
    /// `do body while (test)`
    DoWhile {
        body: Vec<Stmt>,
        test: Box<Expr>,
    },"""
assert s.count(old) == 1, ("stmt while", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("ast fixed")
