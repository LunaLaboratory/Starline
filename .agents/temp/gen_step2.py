import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) iterate_values で generator を駆動する
old = """    fn iterate_values(&mut self, v: &Value) -> Result<Vec<Value>, String> {
        // generator は最後まで駆動して値を集める。
        // (for-of は配列と同じ先行評価なので、無限 generator は停止しない)
        if let Some(id) = self.gen_id_of(v) {
            let mut out = Vec::new();
            // 実行中の generator の再入は不可。
            if self.frames.iter().any(|f| f.gen_id == Some(id)) {
                return Err("実行中の generator の for-of は未対応".into());
            }
            loop {
                let (value, done) = self.gen_step(id)?;
                if done {
                    break;
                }
                out.push(value);
            }
            return Ok(out);
        }
        match v {"""
new = """    fn iterate_values(&mut self, v: &Value) -> Result<Vec<Value>, String> {
        // generator は最後まで駆動して値を集める。
        // (for-of は配列と同じ先行評価なので、無限 generator は停止しない)
        if let Some(id) = self.gen_id_of(v) {
            return self.drain_generator(id);
        }
        match v {"""
assert s.count(old) == 1, ("iterate", s.count(old))
s = s.replace(old, new, 1)

# 2) drain_generator / gen_step を追加 (gen_step は generator_next の前)
anchor = """    fn generator_next(&mut self, recv: Value, args: &[Value]) -> Result<Option<Value>, String> {"""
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
    /// VM ループを `depth + 1` フレームまで回す。
    fn gen_step(&mut self, id: u32) -> Result<(Value, bool), String> {
        // 完了済みなら即 {undefined, true}。
        if self.generators.get(&id).map(|st| st.done).unwrap_or(true) {
            return Ok((Value::Undefined, true));
        }
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        // 未開始/中断中なら再開する (フレームを積む)。
        let resuming = self.generators.get(&id).and_then(|st| st.frame.is_some().then_some(()));
        if resuming.is_some() {
            self.resume_generator(id)?;
        } else {
            self.start_generator(id)?;
        }
        // {value, done} が積まれるまで実行する。
        // depth+1 = generator フレームの深さ。yield/return で
        // そこから降りるまで回せば結果が積まれている。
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
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, helper, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("gen_step added")
