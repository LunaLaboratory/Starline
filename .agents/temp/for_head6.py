import io

p = "projects/software/bang-runtime/crates/bang-engine/src/parser.rs"
s = io.open(p, encoding="utf-8").read()

old = """    t: &std::boxed::Box<'_, oxc_ast::ast::ArrayAssignmentTarget<'_>>,"""
new = """    t: &std::boxed::Box<oxc_ast::ast::ArrayAssignmentTarget<'_>>,"""
assert s.count(old) == 1
s = s.replace(old, new, 1)

# clone した Box を move する (参照ではなく値)
old = """        AssignmentTargetMaybeDefault::ArrayAssignmentTarget(a) => {
            convert_assign_target_pattern(&oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(
                a.clone(),
            ))
        }
        AssignmentTargetMaybeDefault::ObjectAssignmentTarget(o) => {
            convert_assign_target_pattern(&oxc_ast::ast::AssignmentTarget::ObjectAssignmentTarget(
                o.clone(),
            ))
        }"""
new = """        AssignmentTargetMaybeDefault::ArrayAssignmentTarget(a) => {
            convert_assign_target_pattern(&oxc_ast::ast::AssignmentTarget::ArrayAssignmentTarget(
                a.clone(),
            ))
        }
        AssignmentTargetMaybeDefault::ObjectAssignmentTarget(o) => {
            convert_assign_target_pattern(&oxc_ast::ast::AssignmentTarget::ObjectAssignmentTarget(
                o.clone(),
            ))
        }"""
assert s.count(old) == 1
io.open(p, "w", encoding="utf-8").write(s)
print("ok")
