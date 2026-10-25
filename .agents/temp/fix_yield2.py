import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()
start = s.index("                Op::Yield => {")
end = s.index("                Op::MakeFunction {")
# Yield アームの終端を探す
seg_start = start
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
                    // generator の外での yield はエラー。
                    let fi2 = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
                    let gid = self.frames[fi2].gen_id.ok_or("yield は generator の外では使えない")?;
                    // base を超える分が generator の作業領域 (安全側にクランプ)。
                    let base = self.generators.get(&gid).map(|st| st.resume_stack).unwrap_or(0);
                    let seg: Vec<Value> = if self.stack.len() > base {
                        self.stack.split_off(base)
                    } else {
                        Vec::new()
                    };
                    let saved = self.frames[fi2].clone();
                    while self.frames.len() > self.generators[&gid].resume_frames {
                        self.frames.pop();
                    }
                    if let Some(st) = self.generators.get_mut(&gid) {
                        st.frame = Some(saved);
                        st.stack_seg = seg;
                    }
                    // 呼び出し元に {value, done:false} を返す。
                    let ret = self.gen_result_obj(v, false)?;
                    self.stack.push(ret);
                }"""
s = s[:start] + new_arm + s[arm_end:]
io.open(p, "w", encoding="utf-8").write(s)
print("yield arm replaced")
