import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

# ---- 1) compile_pattern_binding: 末尾 Pop を除去 (呼出側で管理) ----
old = """fn compile_pattern_binding(
    pattern: &crate::ast::BindPattern,
    init: Option<&Expr>,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    match init {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    compile_destructure(pattern, ops, loop_ctx)?;
    ops.push(Op::Pop);
    Ok(())
}"""
new = """/// 分割代入の右辺を評価し、パターンへ分配する。
/// 終了時のスタック: [右辺値] (呼出側が Pop または保持する)。
fn compile_pattern_binding(
    pattern: &crate::ast::BindPattern,
    init: Option<&Expr>,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    match init {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    compile_destructure(pattern, ops, loop_ctx)?;
    Ok(())
}"""
assert s.count(old) == 1, ("binding", s.count(old))
s = s.replace(old, new, 1)

# ---- 2) compile_destructure 全面刷新 ----
start = s.index("/// スタック上の値に対してパターンを分配する (値は Pop せず残す)。")
end = s.index("/// `o.p++` / `a[i]--` 等のメンバ更新。")
new_ds = '''/// スタック上の値に対してパターンを分配する。
/// 前提: スタック先頭が分配対象の値。終了時も同じ値が先頭に残る。
/// (各要素の分配後に Pop するため、全体の深さは変わらない)
fn compile_destructure(
    pattern: &crate::ast::BindPattern,
    ops: &mut Vec<Op>,
    loop_ctx: &mut LoopCtx,
) -> Result<(), String> {
    use crate::ast::BindPattern;
    match pattern {
        BindPattern::Ident(name) => {
            ops.push(Op::Peek);
            ops.push(Op::StoreVar(name.clone()));
        }
        BindPattern::Default(inner, default) => {
            // [v] -> Peek [v, v] -> nullish なら既定値へ分岐
            ops.push(Op::Peek);
            let ldef = ops.len();
            ops.push(Op::JumpIfNullish(0));
            // 定義済み: テスト用コピーを捨てる -> [v]
            ops.push(Op::Pop);
            let lend = ops.len();
            ops.push(Op::Jump(0));
            // nullish: 元の undefined を捨てて既定値を積む -> [d]
            let at_def = ops.len();
            patch(ops, &[ldef], at_def);
            ops.push(Op::Pop);
            compile_expr(default, ops, loop_ctx)?;
            let at_end = ops.len();
            patch(ops, &[lend], at_end);
            compile_destructure(inner, ops, loop_ctx)?;
        }
        BindPattern::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let Some(p) = item else { continue };
                match p {
                    // rest は残り全部を切り出して束縛する。
                    BindPattern::ArrayRest(_) => {
                        ops.push(Op::Peek);
                        ops.push(Op::SliceFrom(i));
                        compile_destructure(p, ops, loop_ctx)?;
                        ops.push(Op::Pop);
                    }
                    _ => {
                        ops.push(Op::Peek);
                        ops.push(Op::PushKey(i.to_string()));
                        ops.push(Op::GetIndexDirect);
                        compile_destructure(p, ops, loop_ctx)?;
                        ops.push(Op::Pop);
                    }
                }
            }
        }
        BindPattern::ArrayRest(name) => {
            // 単独の rest (SliceFrom で切り出し済みの値を束縛)。
            ops.push(Op::Peek);
            ops.push(Op::StoreVar(name.clone()));
        }
        BindPattern::Object(members) => {
            for m in members {
                if m.rest {
                    // rest: 除外キー以外を集めて束縛する。
                    ops.push(Op::Peek);
                    let exclude: Vec<String> = members
                        .iter()
                        .filter(|o| !o.rest)
                        .filter_map(|o| o.property.clone())
                        .collect();
                    ops.push(Op::ObjectRest(exclude));
                    compile_destructure(&m.target, ops, loop_ctx)?;
                    ops.push(Op::Pop);
                    continue;
                }
                // [src] -> [src, src] -> [src, src, key] -> [src, src[key]]
                ops.push(Op::Peek);
                if let Some(e) = &m.computed {
                    compile_expr(e, ops, loop_ctx)?;
                    ops.push(Op::ToStringTop);
                } else if let Some(k) = &m.property {
                    ops.push(Op::PushKey(k.clone()));
                } else {
                    return Err("オブジェクトパターンのキー不明".into());
                }
                ops.push(Op::GetIndexDirect);
                compile_destructure(&m.target, ops, loop_ctx)?;
                ops.push(Op::Pop);
            }
        }
    }
    Ok(())
}

'''
s = s[:start] + new_ds + s[end:]
io.open(p, "w", encoding="utf-8").write(s)
print("destructure rewritten")
