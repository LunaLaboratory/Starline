import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()
old = """        if let Some(frame) = self.generators.get_mut(&id).and_then(|st| st.frame.take()) {
            // 中断状態から再開する。スタック断片は yield 時の作業領域を復元する。
            // resume_stack は「この呼出し側の深さ」に更新してから断片を積む。
            // (変更前に読むと、前回中断時の呼出し側の深さで切ってしまう)
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            st.resume_stack = self.stack.len();
            let seg = std::mem::take(&mut st.stack_seg);
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(None);
        }"""
new = """        if self.generators[&id].frame.is_some() {
            // 中断状態から再開する。スタック断片は yield 時の作業領域を復元する。
            // resume_stack は「この呼出し側の深さ」に更新してから断片を積む。
            // (更新前の値で切ると、呼出し側の値を巻き込む)
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            st.resume_stack = self.stack.len();
            let seg = std::mem::take(&mut st.stack_seg);
            let frame = st.frame.take().ok_or("generator の再開に失敗")?;
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(None);
        }"""
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("resume rewritten")
