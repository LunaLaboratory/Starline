import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

start = s.index("                Op::Yield => {")
depth = 0
i = start
while True:
    ch = s[i]
    if ch == '{':
        depth += 1
    elif ch == '}':
        depth -= 1
        if depth == 0:
            break
    i += 1
arm_end = i + 1

new_arm = """                Op::Yield => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let fi2 = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
                    let gid = self.frames[fi2].gen_id.ok_or("yield は generator の外では使えない")?;
                    let base = self.generators[&gid].resume_stack;
                    // 現在のフレーム状態を保存する (IP は yield 命令の次を指す)。
                    // スタックは base までの呼出し側部分をそのまま残し、
                    // generator 作業領域だけを断片に退避する。
                    let saved = self.frames[fi2].clone();
                    let seg: Vec<Value> = if self.stack.len() > base {
                        self.stack.split_off(base)
                    } else {
                        Vec::new()
                    };
                    while self.frames.len() > self.generators[&gid].resume_frames {
                        self.frames.pop();
                    }
                    {
                        let st = self.generators.get_mut(&gid).ok_or("未知の generator")?;
                        st.frame = Some(saved);
                        st.stack_seg = seg;
                    }
                    let ret = self.gen_result_obj(v, false)?;
                    self.stack.push(ret);
                }"""
s = s[:start] + new_arm + s[arm_end:]
io.open(p, "w", encoding="utf-8").write(s)
print("yield arm replaced")
