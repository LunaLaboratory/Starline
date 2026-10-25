import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()
old = """            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            let seg = std::mem::take(&mut st.stack_seg);
            let frame = st.frame.take().ok_or("generator の再開に失敗")?;
            // 断片を積んだ「後」の深さを記録する。次回 yield では
            // この深さから上を generator 作業領域として退避する。
            st.resume_stack = self.stack.len() + seg.len();
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(None);"""
new = """            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            // 断片は yield 時に「base より上」として退避したものなので、
            // 復元後の深さ = 現在の深さ + 断片長。これを次回の base にする。
            let seg = std::mem::take(&mut st.stack_seg);
            let frame = st.frame.take().ok_or("generator の再開に失敗")?;
            st.resume_stack = self.stack.len();
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(None);"""
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("ok")
