import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

# rest の扱いを素直に直す (ArrayRestPat でそのまま包む)
old = """            if let Some(r) = &a.rest {
                let mut rest_pat = vec![Some(convert_assign_target_pattern(&r.argument)?)];
                // rest は常に最後の要素として ArrayRestPat に入れる。
                let last = items.len();
                items.push(Some(BindPattern::ArrayRestPat(Box::new(
                    BindPattern::Array(std::mem::take(&mut rest_pat)),
                ))));
                let _ = last;
            }"""
new = """            if let Some(r) = &a.rest {
                // rest は最後の要素。パターンごと ArrayRestPat に入れる。
                let inner = convert_assign_target_pattern(&r.target)?;
                items.push(Some(BindPattern::ArrayRestPat(Box::new(inner))));
            }"""
assert s.count(old) == 1, ("rest", s.count(old))
s = s.replace(old, new, 1)

# 既定値付き代入ターゲットを正しく扱う
old = """/// `a` または `a = 既定値` の形を束縛パターンへ。
fn convert_assign_target_maybe_default(
    t: &oxc_ast::ast::AssignmentTargetMaybeDefault<'_>,
) -> Result<BindPattern, String> {
    use oxc_ast::ast::AssignmentTargetMaybeDefault;
    match t {
        AssignmentTargetMaybeDefault::AssignmentTarget(inner) => {
            convert_assign_target_pattern(inner)
        }
        AssignmentTargetMaybeDefault::Default(_, _) => {
            // 既定値付き (`[a = 1] = x`)。oxc の default はフィールド名が
            // binding_identifier/expression なので中身を取り出す。
            Err("代入ターゲットの既定値は未対応".into())
        }
    }
}"""
new = """/// `a` または `a = 既定値` の形を束縛パターンへ。
fn convert_assign_target_maybe_default(
    t: &oxc_ast::ast::AssignmentTargetMaybeDefault<'_>,
) -> Result<BindPattern, String> {
    use oxc_ast::ast::AssignmentTargetMaybeDefault;
    match t {
        AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
            // 既定値付き (`[a = 1] = x`)。左辺をパターンに、右辺を既定値にする。
            let inner = convert_assign_target_pattern(&d.binding)?;
            let default = convert_expr(&d.init)?;
            Ok(BindPattern::Default(Box::new(inner), Box::new(default)))
        }
        other => convert_assign_target_pattern(&other.clone().into()),
    }
}"""
assert s.count(old) == 1, ("default", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("fixed")
