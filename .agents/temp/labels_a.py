import io

# ---- ast.rs: Break/Continue にラベル、Labeled 文を追加 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/ast.rs"
s = io.open(p, encoding="utf-8").read()

old = """    While {
        test: Expr,
        body: Vec<Stmt>,
    },"""
new = """    While {
        test: Expr,
        body: Vec<Stmt>,
    },
    /// `LABEL: stmt` (ラベル付き文。ループ以外は無視して中身をそのまま扱う)
    Labeled {
        label: String,
        body: Box<Stmt>,
    },"""
assert s.count(old) == 1, ("labeled", s.count(old))
s = s.replace(old, new, 1)

import re
# Break / Continue の定義を探す
m = re.search(r"\n    (Break|Continue)[^\n]*\n", s)
print("break/continue decls:")
for mm in re.finditer(r"\n    (Break|Continue)(\([^)]*\))?,\n", s):
    print("  ", mm.group(0).strip())
s2 = s
s2 = s2.replace("\n    Break,\n", "\n    /// `break` / `break LABEL` (ラベル付きはループ脱出先の指定)\n    Break(Option<String>),\n", 1)
s2 = s2.replace("\n    Continue,\n", "\n    /// `continue` / `continue LABEL`\n    Continue(Option<String>),\n", 1)
assert s2 != s, "break decl not found"
io.open(p, "w", encoding="utf-8").write(s2)
print("ast ok")
