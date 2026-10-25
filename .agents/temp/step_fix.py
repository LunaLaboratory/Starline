import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# run は step_all(1) の結果を捨てる
old = """        self.step_all(1)
    }"""
new = """        // トップフレームが終わったらプログラム終了。
        self.step_all(1)?;
        Ok(())
    }"""
assert s.count(old) == 1, ("run tail", s.count(old))
s = s.replace(old, new, 1)

# Halt / Return (frames.len()==1) は Ok(false)
old = """                Op::Halt => {
                    if self.frames.len() == 1 {
                        return Ok(());
                    }
                    self.frames.pop();
                }"""
new = """                Op::Halt => {
                    if self.frames.len() == 1 {
                        return Ok(false);
                    }
                    self.frames.pop();
                }"""
assert s.count(old) == 1, ("halt", s.count(old))
s = s.replace(old, new, 1)

old = """                    if self.frames.len() == 1 {
                        self.stack.clear();
                        return Ok(());
                    }"""
new = """                    if self.frames.len() == 1 {
                        self.stack.clear();
                        return Ok(false);
                    }"""
assert s.count(old) == 1, ("return top", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("step_all ok")
