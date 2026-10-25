import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

# 1) std::boxed::Box を使う
old = """    t: &oxc_ast::ast::Box<'_, oxc_ast::ast::ArrayAssignmentTarget<'_>>,"""
new = """    t: &std::boxed::Box<'_, oxc_ast::ast::ArrayAssignmentTarget<'_>>,"""
assert s.count(old) == 1
s = s.replace(old, new, 1)

# 2) MaybeDefault の非既定ケースは AssignmentTarget の参照に読み替える
old = """        other => {
            // 非既定のケースは AssignmentTarget としてそのまま読み出す。
            let target: &oxc_ast::ast::AssignmentTarget<'_> = other;
            convert_assign_target_pattern(target)
        }
    }
}"""
new = """        // 非既定のケースは構成要素が AssignmentTarget そのもの。
        AssignmentTargetMaybeDefault::ArrayAssignmentTarget(a) => {
            convert_assign_target_pattern(&oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(
                a.clone(),
            ))
        }
        AssignmentTargetMaybeDefault::ObjectAssignmentTarget(o) => {
            convert_assign_target_pattern(&oxc_ast::ast::AssignmentTarget::ObjectAssignmentTarget(
                o.clone(),
            ))
        }
        AssignmentTargetMaybeDefault::AssignmentTargetIdentifier(id) => {
            Ok(BindPattern::Ident(id.name.to_string()))
        }
        other => Err(format!("代入ターゲット未対応: {other:?}")),
    }
}"""
assert s.count(old) == 1, ("maybedefault", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("ok")
