import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

old = """    /// `yield` 式の評価値 (= 最後に `.next(v)` へ渡された値。未渡なら undefined)。
    LoadSent,"""
new = """    /// `yield` 式の評価値 (= 最後に `.next(v)` へ渡された値。未渡なら undefined)。
    LoadSent,
    /// `yield*` 用: 反復可能な値を内部反復子に変換する (generator はそのまま)。
    MakeIter,"""
assert s.count(old) == 1, ("enum", s.count(old))
s = s.replace(old, new, 1)

old = """                Op::LoadSent => {"""
new = """                Op::MakeIter => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let it = self.make_iter_state(&v)?;
                    self.stack.push(it);
                }
                Op::LoadSent => {"""
assert s.count(old) == 1, ("arm", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("MakeIter ok")

# ---- compiler: iter 評価後に MakeIter を挿入 ----
p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()
old = """    match iter {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    ops.push(Op::StoreVar(it.clone()));"""
new = """    match iter {
        Some(e) => compile_expr(e, ops, loop_ctx)?,
        None => ops.push(Op::ConstUndefined),
    }
    // 配列・文字列は内部反復子に包む (generator はそのまま通す)。
    ops.push(Op::MakeIter);
    ops.push(Op::StoreVar(it.clone()));"""
assert s.count(old) == 1, ("compile", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("compiler MakeIter ok")
