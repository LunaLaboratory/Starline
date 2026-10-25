import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()
i = s.index("                Op::Yield => {")
depth = 0
j = i
while True:
    ch = s[j]
    if ch == '{':
        depth += 1
    elif ch == '}':
        depth -= 1
        if depth == 0:
            break
    j += 1
end = j + 1
new_arm = """                Op::Yield => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let fi2 = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
                    let gid = self.frames[fi2].gen_id.ok_or("yield は generator の外では使えない")?;
                    let base = self.generators[&gid].resume_stack;
                    // base 以降の generator 作業領域を断片に退避し、
                    // 呼出し側が呼び出した位置 (base) まで戻す。
                    let seg: Vec<Value> = if self.stack.len() > base {
                        self.stack.split_off(base)
                    } else {
                        Vec::new()
                    };
                    let saved = self.frames[fi2].clone();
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
s = s[:i] + new_arm + s[end:]
io.open(p, "w", encoding="utf-8").write(s)

# resume: 断片を積む直前に resume_stack を現在の深さに更新する
old_resume = """            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            st.resume_stack = self.stack.len();
            let seg = std::mem::take(&mut st.stack_seg);
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(None);"""
new_resume = """            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            // 断片を積む「前の」深さを記録する (次回 yield で切る位置)。
            st.resume_stack = self.stack.len();
            let seg = std::mem::take(&mut st.stack_seg);
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(None);"""
assert "st.resume_stack = self.stack.len();" in s, "resume stack line"
io.open(p, "w", encoding="utf-8").write(s)
print("ok")
