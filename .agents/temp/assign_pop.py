import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

old = """        (AssignTarget::Member { object, property }, None) => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::SetProp);
        }
        (AssignTarget::Member { object, property }, Some(bin)) => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Compound(*bin));
        }
        (AssignTarget::Index { object, index }, None) => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::SetIndex);
        }
        (AssignTarget::Index { object, index }, Some(bin)) => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Compound(*bin));
        }
    }
    Ok(())
}"""
new = """        (AssignTarget::Member { object, property }, None) => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::SetProp);
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
        (AssignTarget::Member { object, property }, Some(bin)) => {
            compile_expr(object, ops, loop_ctx)?;
            ops.push(Op::PushKey(property.clone()));
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Compound(*bin));
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
        (AssignTarget::Index { object, index }, None) => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::SetIndex);
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
        (AssignTarget::Index { object, index }, Some(bin)) => {
            compile_expr(object, ops, loop_ctx)?;
            compile_expr(index, ops, loop_ctx)?;
            compile_expr(value, ops, loop_ctx)?;
            ops.push(Op::Compound(*bin));
            if !keep_value {
                ops.push(Op::Pop);
            }
        }
    }
    Ok(())
}"""
assert s.count(old) == 1, ("member/index", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("pop on !keep_value added")
