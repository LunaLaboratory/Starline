import io

# ---- compiler: ArrayRestPat も SliceFrom 側へ ----
p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()
old = """                match p {
                    // rest は残り全部を切り出して束縛する。
                    BindPattern::ArrayRest(_) => {"""
new = """                match p {
                    // rest は残り全部を切り出して束縛する。
                    // (パターンが来る場合も SliceFrom で配列にしてから分配する)
                    BindPattern::ArrayRest(_) | BindPattern::ArrayRestPat(_) => {"""
assert s.count(old) == 1, ("compiler arm", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("compiler arm ok")

# ---- parser: オブジェクト rest は元の制限に戻す (oxc 自体が拒否するため到了着不能) ----
p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()
old = """            if let Some(rest) = &o.rest {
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
new = """            if let Some(rest) = &o.rest {
                // オブジェクト rest は識別子のみ (`{a, ...r} = x`)。
                // (oxc が `...{b}` のような形を構文エラーにするため、ここには来ない)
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
assert s.count(old) == 1, ("parser obj rest", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("parser obj rest reverted")
