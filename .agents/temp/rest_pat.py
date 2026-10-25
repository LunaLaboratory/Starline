import io

# ---- ast.rs: ArrayRestPat を追加 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/ast.rs"
s = io.open(p, encoding="utf-8").read()
old = """    /// 配列パターンの rest 要素 (`...rest`)
    ArrayRest(String),"""
new = """    /// 配列パターンの rest 要素 (`...rest`)
    ArrayRest(String),
    /// 配列パターンの rest にパターンが来る場合 (`...[a, b]`)。
    /// SliceFrom で配列にした値に対してこのパターンを分配する。
    ArrayRestPat(Box<BindPattern>),"""
assert s.count(old) == 1, ("ast", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("ast ok")

# ---- parser.rs: rest に任意パターンを許す ----
p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()
old = """            if let Some(r) = &a.rest {
                match &r.argument {
                    oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                        items.push(Some(BindPattern::ArrayRest(id.name.to_string())));
                    }
                    _ => return Err("配列 rest は識別子のみ対応".into()),
                }
            }"""
new = """            if let Some(r) = &a.rest {
                // rest は識別子とは限らない (`[...[a, b]] = x` も合法)。
                match &r.argument {
                    oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                        items.push(Some(BindPattern::ArrayRest(id.name.to_string())));
                    }
                    other => items.push(Some(BindPattern::ArrayRestPat(Box::new(
                        convert_bind_pattern(other)?,
                    )))),
                }
            }"""
assert s.count(old) == 1, ("parser array rest", s.count(old))
s = s.replace(old, new, 1)

old = """            if let Some(rest) = &o.rest {
                match &rest.argument {
                    oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                        members.push(ObjectBindMember {
                            property: Some(id.name.to_string()),
                            computed: None,
                            target: BindPattern::Ident(id.name.to_string()),
                            rest: true,
                        });
                    }
                    _ => return Err("オブジェクト rest は識別子のみ対応".into()),
                }
            }"""
new = """            if let Some(rest) = &o.rest {
                // rest も任意のパターンを許す (`{a, ...{b}} = x`)。
                let target = match &rest.argument {
                    oxc_ast::ast::BindingPattern::BindingIdentifier(id) => {
                        BindPattern::Ident(id.name.to_string())
                    }
                    other => convert_bind_pattern(other)?,
                };
                members.push(ObjectBindMember {
                    property: None,
                    computed: None,
                    target,
                    rest: true,
                });
            }"""
assert s.count(old) == 1, ("parser obj rest", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("parser ok")

# ---- compiler.rs: ArrayRestPat を処理 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()
old = """        BindPattern::ArrayRest(name) => {
            // 単独の rest (SliceFrom で切り出し済みの値を束縛)。
            ops.push(Op::Peek);
            ops.push(Op::StoreVar(name.clone()));
        }"""
new = """        BindPattern::ArrayRest(name) => {
            // 単独の rest (SliceFrom で切り出し済みの値を束縛)。
            ops.push(Op::Peek);
            ops.push(Op::StoreVar(name.clone()));
        }
        BindPattern::ArrayRestPat(inner) => {
            // rest にパターン: 先頭には SliceFrom で切った配列が来ている。
            // (識別子のときと同じく、このパターンを分配して値を残す)
            compile_destructure(inner, ops, loop_ctx)?;
        }"""
assert s.count(old) == 1, ("compiler", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("compiler ok")
