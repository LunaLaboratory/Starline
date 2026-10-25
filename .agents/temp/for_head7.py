import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

start = s.index("/// `ForStatementLeft` から Box で来るパターンをそのまま変換する薄いラッパー。")
end = s.index("fn convert_body(")
new_block = '''/// 配列の代入ターゲット (`[a, b] = x` の左辺) を束縛パターンへ。
fn convert_array_assign_target(
    a: &oxc_ast::ast::ArrayAssignmentTarget<'_>,
) -> Result<BindPattern, String> {
    let mut items = Vec::new();
    for el in a.elements.iter() {
        match el {
            Some(e) => items.push(Some(convert_assign_target_maybe_default(e)?)),
            None => items.push(None),
        }
    }
    if let Some(r) = &a.rest {
        // rest は最後の要素。パターンごと ArrayRestPat に入れる。
        let inner = convert_assign_target_pattern(&r.target)?;
        items.push(Some(BindPattern::ArrayRestPat(Box::new(inner))));
    }
    Ok(BindPattern::Array(items))
}

/// オブジェクトの代入ターゲット (`{a, b: c} = x` の左辺) を束縛パターンへ。
fn convert_object_assign_target(
    o: &oxc_ast::ast::ObjectAssignmentTarget<'_>,
) -> Result<BindPattern, String> {
    use oxc_ast::ast::AssignmentTargetProperty;
    let mut members = Vec::new();
    for prop in &o.properties {
        match prop {
            // `{a}` / `{a = 1}`
            AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(p) => {
                let inner = match &p.init {
                    Some(e) => BindPattern::Default(
                        Box::new(BindPattern::Ident(p.binding.name.to_string())),
                        Box::new(convert_expr(e)?),
                    ),
                    None => BindPattern::Ident(p.binding.name.to_string()),
                };
                members.push(ObjectBindMember {
                    property: Some(p.binding.name.to_string()),
                    computed: None,
                    target: inner,
                    rest: false,
                });
            }
            // `{k: v}` / `{k: v = 1}`
            AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                let property = match &p.name {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
                    oxc_ast::ast::PropertyKey::StringLiteral(s) => Some(s.value.to_string()),
                    oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                        Some(crate::gc::number_to_index_key(n.value))
                    }
                    _ => None,
                };
                let computed = match &p.name {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(_)
                    | oxc_ast::ast::PropertyKey::StringLiteral(_)
                    | oxc_ast::ast::PropertyKey::NumericLiteral(_) => None,
                    other => Some(Box::new(convert_expr_binding_key(other)?)),
                };
                members.push(ObjectBindMember {
                    property,
                    computed,
                    target: convert_assign_target_maybe_default(&p.binding)?,
                    rest: false,
                });
            }
        }
    }
    if let Some(rest) = &o.rest {
        match &rest.target {
            oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) => {
                members.push(ObjectBindMember {
                    property: Some(id.name.to_string()),
                    computed: None,
                    target: BindPattern::Ident(id.name.to_string()),
                    rest: true,
                });
            }
            _ => return Err("オブジェクト rest は識別子のみ対応".into()),
        }
    }
    Ok(BindPattern::Object(members))
}

/// 代入ターゲット (宣言なしの `[a] = x` / `{a} = x` の左辺) を
/// 束縛パターンへ変換する。メンバ代入 (`o.p` / `a[i]`) は未対応。
fn convert_assign_target_pattern(
    t: &oxc_ast::ast::AssignmentTarget<'_>,
) -> Result<BindPattern, String> {
    use oxc_ast::ast::AssignmentTarget;
    match t {
        AssignmentTarget::AssignmentTargetIdentifier(id) => {
            Ok(BindPattern::Ident(id.name.to_string()))
        }
        AssignmentTarget::ArrayAssignmentTarget(a) => convert_array_assign_target(a),
        AssignmentTarget::ObjectAssignmentTarget(o) => convert_object_assign_target(o),
        // `for (o.p of x)` のようなメンバ代入は未対応。
        other => Err(format!("代入ターゲット未対応: {other:?}")),
    }
}

/// `a` または `a = 既定値` の形を束縛パターンへ。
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
        AssignmentTargetMaybeDefault::ArrayAssignmentTarget(a) => convert_array_assign_target(a),
        AssignmentTargetMaybeDefault::ObjectAssignmentTarget(o) => convert_object_assign_target(o),
        AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(id) => {
            Ok(BindPattern::Ident(id.name.to_string()))
        }
        other => Err(format!("代入ターゲット未対応: {other:?}")),
    }
}

'''
s = s[:start] + new_block + s[end:]

# ForStatementLeft 側も新しいヘルパーへ
old = """        oxc_ast::ast::ForStatementLeft::ArrayAssignmentTarget(a) => {
            let pat = convert_assignment_target_pattern_from_box(a)?;
            Ok((VarKind::Assign, pat))
        }
        oxc_ast::ast::ForStatementLeft::ObjectAssignmentTarget(o) => {
            let pat = convert_assignment_target_pattern_from_box(o)?;
            Ok((VarKind::Assign, pat))
        }"""
new = """        oxc_ast::ast::ForStatementLeft::ArrayAssignmentTarget(a) => {
            Ok((VarKind::Assign, convert_array_assign_target(a)?))
        }
        oxc_ast::ast::ForStatementLeft::ObjectAssignmentTarget(o) => {
            Ok((VarKind::Assign, convert_object_assign_target(o)?))
        }"""
assert s.count(old) == 1, ("for head", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("rewritten cleanly")
