import io

# ===== 1) ast.rs: Expr::New =====
p = "projects/software/bang-runtime/crates/bang-engine/src/ast.rs"
s = io.open(p, encoding="utf-8").read()
anchor = "    /// `this` (現状はグローバルオブジェクト相当)。"
assert s.count(anchor) == 1, ("ast anchor", s.count(anchor))
s = s.replace(
    anchor,
    "    /// `new F(args)`。F はユーザ関数にのみ対応 (組込み/class は未対応)。\n"
    "    New {\n"
    "        callee: Box<Expr>,\n"
    "        args: Vec<Expr>,\n"
    "    },\n" + anchor,
    1,
)
io.open(p, "w", encoding="utf-8").write(s)
print("ast New added")

# ===== 2) parser.rs: NewExpression 一般化 (Test262Error 特例は維持) =====
p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()
old = """        Expression::NewExpression(n) => {
            // `new` は未実装だが、Test262 の `new Test262Error(msg)` だけは
            // 呼出に desugar する (コンストラクタの this 束縛は行わない)。
            let is_test262_error = matches!(
                &n.callee,
                oxc_ast::ast::Expression::Identifier(id) if id.name.as_str() == "Test262Error"
            );
            if !is_test262_error {
                return Err("new 式は未対応 (Test262Error を除く)".into());
            }
            let mut args = Vec::new();
            for a in &n.arguments {
                match a.as_expression() {
                    Some(e2) => args.push(convert_expr(e2)?),
                    None => return Err("スプレッド等の引数は未対応".into()),
                }
            }
            Ok(Expr::Call {
                callee: Box::new(Expr::Identifier("Test262Error".to_string())),
                args,
            })
        }"""
new = """        Expression::NewExpression(n) => {
            let mut args = Vec::new();
            for a in &n.arguments {
                match a.as_expression() {
                    Some(e2) => args.push(convert_expr(e2)?),
                    None => return Err("スプレッド等の引数は未対応".into()),
                }
            }
            // Test262 の `new Test262Error(msg)` だけは呼出に desugar する
            // (組込みに this 束縛の意味が無いため)。
            if matches!(
                &n.callee,
                oxc_ast::ast::Expression::Identifier(id) if id.name.as_str() == "Test262Error"
            ) {
                return Ok(Expr::Call {
                    callee: Box::new(Expr::Identifier("Test262Error".to_string())),
                    args,
                });
            }
            Ok(Expr::New {
                callee: Box::new(convert_expr(&n.callee)?),
                args,
            })
        }"""
assert s.count(old) == 1, ("parser new", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("parser New generalized")
