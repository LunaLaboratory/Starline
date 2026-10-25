import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# enum 内に誤って挿入したメソッドを除去
bad = """    /// 飛び先 (IP) を持つ命令ならその可変参照を返す。
    /// eval で命令列を途中挿入するとき、挿入以降の飛び先をずらすのに使う。
    pub fn jump_target_mut(&mut self) -> Option<&mut usize> {
        match self {
            Op::Jump(t)
            | Op::JumpIfFalse(t)
            | Op::JumpIfTrue(t)
            | Op::JumpIfFalseKeep(t)
            | Op::JumpIfTrueKeep(t)
            | Op::JumpIfNullish(t)
            | Op::PushHandler(t) => Some(t),
            _ => None,
        }
    }
"""
assert s.count(bad) == 1, ("bad", s.count(bad))
s = s.replace(bad, "", 1)

# enum の終わりの直後に impl を置く
anchor = """    Halt,
}
"""
assert s.count(anchor) == 1, ("enum end", s.count(anchor))
impl = """    Halt,
}

impl Op {
    /// 飛び先 (IP) を持つ命令ならその可変参照を返す。
    /// `eval` が命令列を途中挿入するとき、挿入以降の飛び先をずらすのに使う。
    pub fn jump_target_mut(&mut self) -> Option<&mut usize> {
        match self {
            Op::Jump(t)
            | Op::JumpIfFalse(t)
            | Op::JumpIfTrue(t)
            | Op::JumpIfFalseKeep(t)
            | Op::JumpIfTrueKeep(t)
            | Op::JumpIfNullish(t)
            | Op::PushHandler(t) => Some(t),
            _ => None,
        }
    }
}
"""
s = s.replace(anchor, impl, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("impl moved out")
