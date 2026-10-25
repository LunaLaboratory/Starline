import io
import re

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

def must(old, new, what, count=1):
    global s
    n = s.count(old)
    assert n == count, ("%s: expected %d, got %d" % (what, count, n))
    s = s.replace(old, new)

# --- 1) iterate_values: generator は drain_generator へ ---
must(
    """    fn iterate_values(&self, v: &Value) -> Result<Vec<Value>, String> {
        // generator の for-of (イテレータプロトコル) は未対応。
        if self.gen_id_of(v).is_some() {
            return Err("generator の for-of は未対応".into());
        }
        match v {""",
    """    fn iterate_values(&mut self, v: &Value) -> Result<Vec<Value>, String> {
        // generator は最後まで駆動して値を集める (for-of 用)。
        if let Some(id) = self.gen_id_of(v) {
            return self.drain_generator(id);
        }
        match v {""",
    "iterate_values",
)

# --- 2) drain_generator / gen_step を generator_next の直前に追加 ---
anchor = """    /// `gen.next()` の実行。再開時は結果が後から積まれるため Option を返す
    /// (Some = 即時結果、None = 再開して後から結果が積まれる)。"""
helper = '''    /// generator を最後まで回して値を集める (for-of 用)。
    /// 実行中 (再入) の generator は不可。
    fn drain_generator(&mut self, id: u32) -> Result<Vec<Value>, String> {
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator の for-of は未対応".into());
        }
        let mut out = Vec::new();
        loop {
            let (value, done) = self.gen_step(id)?;
            if done {
                break;
            }
            out.push(value);
        }
        Ok(out)
    }

    /// generator を1ステップ実行して (value, done) を返す。
    /// 本体の generator は再開の時点でフレームが積まれるので、
    /// 結果 ({value, done} オブジェクト) がスタックに積まれるまで
    /// VM ループをその深さのぶん回す。
    fn gen_step(&mut self, id: u32) -> Result<(Value, bool), String> {
        // 完了済みなら即 {undefined, true}。
        if self.generators.get(&id).map(|st| st.done).unwrap_or(true) {
            return Ok((Value::Undefined, true));
        }
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        // 未開始/中断中なら (再) 開いてフレームを積む。
        self.resume_generator(id)?;
        // {value, done} が積まれるまで実行する。
        // yield/return で generator フレームから降りるので、
        // 積んだ深さ (depth) 未満になるまで回せば結果が積まれている。
        let depth = self.frames.len();
        if self.step_all(depth)? {
            return Err("generator の実行中にフレームが空になった".into());
        }
        let result = self.stack.pop().ok_or("generator の結果が積まれていない")?;
        let value = self
            .heap
            .get_obj(&result)
            .and_then(|m| m.get("value").cloned())
            .unwrap_or(Value::Undefined);
        let done = self
            .heap
            .get_obj(&result)
            .and_then(|m| m.get("done").cloned())
            .map(|v| matches!(v, Value::Bool(true)))
            .unwrap_or(false);
        Ok((value, done))
    }

''' + anchor
must(anchor, helper, "gen_step helper")

# --- 3) generator_next の尾部を resume_generator 抽出版に置換 ---
old_tail = """        if self.generators[&id].frame.is_some() {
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
new_tail = """        self.resume_generator(id)?;
        Ok(None)
    }

    /// generator を (再) 開いてフレームを積む。
    /// 結果は後の yield/return で {value, done} として積まれる。
    /// (初回起動・中断からの再開の両方をする)
    fn resume_generator(&mut self, id: u32) -> Result<(), String> {
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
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
        let args = self
            .generators
            .get(&id)
            .map(|st| st.args.clone())
            .unwrap_or_default();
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
must(old_tail, new_tail, "generator_next tail")

io.open(p, "w", encoding="utf-8").write(s)
print("all edits applied")
for probe in ("fn drain_generator", "fn gen_step", "fn resume_generator", "fn step_all"):
    print("  ", probe, s.count(probe))
