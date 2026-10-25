import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) Op に「飛び先を可変で返す」メソッドを追加 (enum 定義の直後)
anchor = """    /// スタック値を投げる。
    Throw,"""
method = """    /// 飛び先 (IP) を持つ命令ならその可変参照を返す。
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
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, anchor + "\n" + method, 1)

# 2) eval のスプライスで飛び先を補正する
old = """        if let Some(f) = self.frames.last_mut() {
            let at = f.ip;
            Rc::make_mut(&mut f.code).splice(at..at, ops);
        }
        Ok(false)
    }"""
new = """        if let Some(f) = self.frames.last_mut() {
            let at = f.ip;
            let code = Rc::make_mut(&mut f.code);
            let n = ops.len();
            // 既存コードの「at 以降を指す飛び先」を n 個分後ろへずらす。
            // (これを忘れると if/for/try などの分岐先がずれて壊れる)
            for op in code.iter_mut() {
                if let Some(t) = op.jump_target_mut() {
                    if *t >= at {
                        *t += n;
                    }
                }
            }
            // 挿入するコード側の飛び先は 0 基点なので、at を足して絶対位置にする。
            for op in ops.iter_mut() {
                if let Some(t) = op.jump_target_mut() {
                    *t += at;
                }
            }
            // 登録中の例外ハンドラ捕获先も同じだけ後ろへずらす。
            for h in f.handlers.iter_mut() {
                if h.0 >= at {
                    h.0 += n;
                }
            }
            code.splice(at..at, ops);
        }
        Ok(false)
    }"""
assert s.count(old) == 1, ("splice", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("jump shift ok")
