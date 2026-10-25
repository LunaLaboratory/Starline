import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# iterate_values を &mut self にして generator を最後まで駆動できるようにする。
old = """    fn iterate_values(&self, v: &Value) -> Result<Vec<Value>, String> {
        // generator の for-of (イテレータプロトコル) は未対応。
        if self.gen_id_of(v).is_some() {
            return Err("generator の for-of は未対応".into());
        }
        match v {"""
new = """    fn iterate_values(&mut self, v: &Value) -> Result<Vec<Value>, String> {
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
assert s.count(old) == 1, ("iterate", s.count(old))
s = s.replace(old, new, 1)

# generator_next から「1ステップ実行」部分を切り出す (for-of と .next が共有)。
old = """    /// `gen.next()` の実行。再開時は結果が後から積まれるため Option を返す
    /// (Some = 即時結果、None = 再開して後から結果を積むで下さい)。
    fn generator_next(&mut self, recv: Value, args: &[Value]) -> Result<Option<Value>, String> {"""
new = """    /// generator を1ステップ実行して (value, done) を返す。
    /// 関数本体の generator は「再開」で frames が積まれるため、
    /// 結果は次の Yield/Return で積まれる (遅延)。
    /// for-of ではこれを done=true まで繰り返す。
    fn gen_step(&mut self, id: u32) -> Result<(Value, bool), String> {
        // 未完了・未開始: 本体を (再) 開いて、最初の yield / return まで走らせる。
        // 実行は VM ループが行うため、ここでは結果を直接は持てない。
        // そのため for-of 用に「実行して結果を受け取る」小さなループを回す。
        let vm_self = self as *mut Self;
        // 再入チェック
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        // generator を起動/再開する (フレームを積む)。結果は後でスタックに積まるので、
        // 積まれた {value, done} を取り出すまで VM ループを回す。
        let depth = self.frames.len();
        let placeholder = self.gen_result_obj(Value::Undefined, false)?;
        // 起動/再開は generator_next と同じ手順を踏む。
        let started = if self.generators.get(&id).and_then(|st| st.frame.is_some().then_some(())) .is_some() {
            self.resume_generator(id)?
        } else {
            self.start_generator(id)?
        };
        let _ = (vm_self, placeholder, depth);
        started
    }

    /// `gen.next()` の実行。再開時は結果が後から積まれるため Option を返す
    /// (Some = 即時結果、None = 再開して後で結果を積む)。
    fn generator_next(&mut self, recv: Value, args: &[Value]) -> Result<Option<Value>, String> {"""
assert s.count(old) == 1, ("gen_next head", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("iterate_values patched (partial)")
