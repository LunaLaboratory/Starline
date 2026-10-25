import io

# ---- ast.rs: VarKind に「宣言なし代入」を追加 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/ast.rs"
s = io.open(p, encoding="utf-8").read()
old = """pub enum VarKind {
    Var,
    Let,
    Const,
}"""
new = """pub enum VarKind {
    Var,
    Let,
    Const,
    /// `for ([a] of x)` のように宣言を使わない代入形。
    /// (コンパイラは for-of/for-in の target を StoreVar するので等価)
    Assign,
}"""
assert s.count(old) == 1, ("ast", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("ast ok")

# ---- parser.rs: 代入ターゲットの for-head に対応 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

old = """        other => Err(format!("for Headsの未対応形式: {other:?}")),
    }
}"""
new = """        // `for ([a, b] of x)` / `for ({a} of x)` など宣言を使わない形。
        // target は束縛パターンに変換できる (メンバ代入は未対応)。
        oxc_ast::ast::ForStatementLeft::ArrayAssignmentTarget(a) => {
            Ok((VarKind::Assign, convert_assign_target_pattern(
                &oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(a.clone()),
            )?))
        }
        oxc_ast::ast::ForStatementLeft::ObjectAssignmentTarget(o) => {
            Ok((VarKind::Assign, convert_assign_target_pattern(
                &oxc_ast::ast::AssignmentTarget::ObjectAssignmentTarget(o.clone()),
            )?))
        }
        oxc_ast::ast::ForStatementLeft::AssignmentTargetIdentifier(id) => Ok((
            VarKind::Assign,
            BindPattern::Ident(id.name.to_string()),
        )),
        other => Err(format!("for Headsの未対応形式: {other:?}")),
    }
}

/// 代入ターゲット (宣言なしの `[a] = x` / `{a} = x` の左辺) を
/// 束縛パターンへ変換する。メンバ代入 (`o.p` / `a[i]`) は未対応。
fn convert_assign_target_pattern(
    t: &oxc_ast::ast::AssignmentTarget<'_>,
) -> Result<BindPattern, String> {
    use oxc_ast::ast::AssignmentTarget;
    match t {
        AssignmentTarget::Identifier(id) => Ok(BindPattern::Ident(id.name.to_string())),
        AssignmentTarget::ArrayAssignmentTarget(a) => {
            let mut items = Vec::new();
            for el in a.elements.iter() {
                match el {
                    Some(e) => items.push(Some(convert_assign_target_maybe_default(e)?)),
                    None => items.push(None),
                }
            }
            if let Some(r) = &a.rest {
                let mut rest_pat = vec![Some(convert_assign_target_pattern(&r.argument)?)];
                // rest は常に最後の要素として ArrayRestPat に入れる。
                let last = items.len();
                items.push(Some(BindPattern::ArrayRestPat(Box::new(
                    BindPattern::Array(std::mem::take(&mut rest_pat)),
                ))));
                let _ = last;
            }
            Ok(BindPattern::Array(items))
        }
        AssignmentTarget::ObjectAssignmentTarget(o) => {
            let mut members = Vec::new();
            for prop in &o.properties {
                let property = match &prop.key {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
                    oxc_ast::ast::PropertyKey::StringLiteral(s) => Some(s.value.to_string()),
                    oxc_ast::ast::PropertyKey::NumericLiteral(n) => {
                        Some(crate::gc::number_to_index_key(n.value))
                    }
                    _ => None,
                };
                let computed = match &prop.key {
                    oxc_ast::ast::PropertyKey::StaticIdentifier(_)
                    | oxc_ast::ast::PropertyKey::StringLiteral(_)
                    | oxc_ast::ast::PropertyKey::NumericLiteral(_) => None,
                    other => Some(Box::new(convert_expr_binding_key(other)?)),
                };
                members.push(ObjectBindMember {
                    property,
                    computed,
                    target: convert_assign_target_maybe_default(&prop.value)?,
                    rest: false,
                });
            }
            if let Some(rest) = &o.rest {
                match &rest.argument {
                    AssignmentTarget::Identifier(id) => {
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
assert s.count(old) == 1, ("for head", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("parser ok")
