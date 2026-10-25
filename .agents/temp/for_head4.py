import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

# 1) ForStatementLeft から AssignmentTarget を作る (Box を move)
old = """        oxc_ast::ast::ForStatementLeft::ArrayAssignmentTarget(a) => {
            Ok((VarKind::Assign, convert_assign_target_pattern(
                &oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(a.clone()),
            )?))
        }
        oxc_ast::ast::ForStatementLeft::ObjectAssignmentTarget(o) => {
            Ok((VarKind::Assign, convert_assign_target_pattern(
                &oxc_ast::ast::AssignmentTarget::ObjectAssignmentTarget(o.clone()),
            )?))
        }"""
new = """        oxc_ast::ast::ForStatementLeft::ArrayAssignmentTarget(a) => {
            let pat = convert_assignment_target_pattern_from_box(a)?;
            Ok((VarKind::Assign, pat))
        }
        oxc_ast::ast::ForStatementLeft::ObjectAssignmentTarget(o) => {
            let pat = convert_assignment_target_pattern_from_box(o)?;
            Ok((VarKind::Assign, pat))
        }"""
assert s.count(old) == 1, ("for head", s.count(old))
s = s.replace(old, new, 1)

# 2) Box 直受けの薄いラッパーを追加
old = """/// 代入ターゲット (宣言なしの `[a] = x` / `{a} = x` の左辺) を"""
new = """/// `ForStatementLeft` から Box で来るパターンをそのまま変換する薄いラッパー。
fn convert_assignment_target_pattern_from_box(
    t: &oxc_ast::ast::Box<'_, oxc_ast::ast::ArrayAssignmentTarget<'_>>,
) -> Result<BindPattern, String> {
    convert_assign_target_pattern(&oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(
        t.clone(),
    ))
}

/// 代入ターゲット (宣言なしの `[a] = x` / `{a} = x` の左辺) を"""
assert s.count(old) == 1, ("wrapper", s.count(old))
s = s.replace(old, new, 1)

# 3) MaybeDefault の非既定ケース: 中身を取り出す
old = """        other => convert_assign_target_pattern(other),
    }
}"""
new = """        other => {
            // 非既定のケースは AssignmentTarget としてそのまま読み出す。
            let target: &oxc_ast::ast::AssignmentTarget<'_> = other;
            convert_assign_target_pattern(target)
        }
    }
}"""
assert s.count(old) == 1, ("maybedefault", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("ok")
