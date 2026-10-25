import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) generator_next の再開/初回起動部分をヘルパーに切り出し、それを使う
old = """        if self.generators[&id].frame.is_some() {
            // 中断状態から再開する。スタック断片は yield 時の作業領域を復元する。
            // resume_stack は「この呼出し側の深さ」に更新してから断片を積む。
            // (更新前の値で切ると、呼出し側の値を巻き込む)
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            // 断片は yield 時に「base より上」として退避したものなので、
            // 復元後の深さ = 現在の深さ + 断片長。これを次回の base にする。
            let seg = std::mem::take(&mut st.stack_seg);
            let frame = st.frame.take().ok_or("generator の再開に失敗")?;
            st.resume_stack = self.stack.len();
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(None);
        }
        // 初回起動: 引数を束縛したフレームを作る (足りない分は undefined)。
        let env = Self::bind_params(&func.params, &args);
        let frame = Frame {
            code: func.code.clone(),
            ip: 0,
            env,
            parents: func.env.clone(),
            handlers: Vec::new(),
            construct_this: None,
            gen_id: Some(id),
        };
        let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
        st.resume_frames = self.frames.len();
        st.resume_stack = self.stack.len();
        self.frames.push(frame);
        Ok(None)
    }"""
new = """        self.resume_generator(id)?;
        Ok(None)
    }

    /// generator を (再) 開いてフレームを積む。
    /// 結果は後の yield/return で {value, done} として積まれる。
    fn resume_generator(&mut self, id: u32) -> Result<(), String> {
        let func = match &self.generators.get(&id).ok_or("不明な generator")?.body {
            GenBody::Func(f) => f.clone(),
            GenBody::Items { .. } => return Err("内部反復子は再開しない".into()),
        };
        if self.generators[&id].frame.is_some() {
            // 中断状態から再開する。スタック断片は yield 時の作業領域を復元する。
            // resume_stack は「この呼出し側の深さ」に更新してから断片を積む。
            // (更新前の値で切ると、呼出し側の値を巻き込む)
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            // 断片は yield 時に「base より上」として退避したものなので、
            // 復元後の深さ = 現在の深さ + 断片長。これを次回の base にする。
            let seg = std::mem::take(&mut st.stack_seg);
            let frame = st.frame.take().ok_or("generator の再開に失敗")?;
            st.resume_stack = self.stack.len();
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(());
        }
        // 初回起動: 引数を束縛したフレームを作る (足りない分は undefined)。
        let args = self.generators.get(&id).map(|st| st.args.clone()).unwrap_or_default();
        let env = Self::bind_params(&func.params, &args);
        let frame = Frame {
            code: func.code.clone(),
            ip: 0,
            env,
            parents: func.env.clone(),
            handlers: Vec::new(),
            construct_this: None,
            gen_id: Some(id),
        };
        let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
        st.resume_frames = self.frames.len();
        st.resume_stack = self.stack.len();
        self.frames.push(frame);
        Ok(())
    }"""
assert s.count(old) == 1, ("gen next tail", s.count(old))
s = s.replace(old, new, 1)

# 2) start_generator は resume_generator と同じ (初回/再開の両方を見分ける)
old2 = """        if resuming.is_some() {
            self.resume_generator(id)?;
        } else {
            self.start_generator(id)?;
        }"""
new2 = """        self.resume_generator(id)?;"""
assert s.count(old2) == 1, ("gen_step calls", s.count(old2))
s = s.replace(old2, new2, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("resume_generator extracted")
