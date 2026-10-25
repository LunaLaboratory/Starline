import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# A) generator_next の冒頭: sent 記録 + Items 反復子
old = """    fn generator_next(&mut self, recv: Value, _args: &[Value]) -> Result<Option<Value>, String> {
        let id = self.gen_id_of(&recv).ok_or("next は generator にのみ対応")?;
        // 借用を分けるため先に状態を読む。
        let (done, func, args) = match self.generators.get(&id) {
            Some(st) => (st.done, st.func.clone(), st.args.clone()),
            None => return Err("不明な generator".into()),
        };"""
new = """    fn generator_next(&mut self, recv: Value, args: &[Value]) -> Result<Option<Value>, String> {
        let id = self.gen_id_of(&recv).ok_or("next は generator にのみ対応")?;
        // `.next(v)` の v は yield 式の評価値として復帰時に読み出す。
        let sent = args.first().cloned();
        // 内部反復子 (配列・文字列) は順に値を返すだけ。
        // (フレームを持たないので即時結果を返せる)
        let iter_result: Option<(Value, bool)> = {
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.sent = sent;
            match &mut st.body {
                GenBody::Items { items, next } => {
                    if st.done || *next >= items.len() {
                        st.done = true;
                        Some((Value::Undefined, true))
                    } else {
                        let v = items[*next].clone();
                        *next += 1;
                        Some((v, false))
                    }
                }
                GenBody::Func(_) => None,
            }
        };
        if let Some((v, done)) = iter_result {
            let obj = self.gen_result_obj(v, done)?;
            return Ok(Some(obj));
        }
        // 借用を分けるため先に関数データを読む。
        let func = match &self.generators.get(&id).ok_or("不明な generator")?.body {
            GenBody::Func(f) => f.clone(),
            GenBody::Items { .. } => unreachable!("内部反復子は上で処理済み"),
        };
        let (done, args) = match self.generators.get(&id) {
            Some(st) => (st.done, st.args.clone()),
            None => return Err("不明な generator".into()),
        };"""
assert s.count(old) == 1, ("gen_next head", s.count(old))
s = s.replace(old, new, 1)

# B) 初回起動: func を body 経由で読む
old = """        // 初回起動: 引数を束縛したフレームを作る。
        if args.len() != func.params.len() {
            return Err(format!(
                "引数数不一致: {} に {} 個渡された",
                func.name,
                args.len()
            ));
        }"""
new = """        // 初回起動: 引数を束縛したフレームを作る。
        if args.len() != func.params.len() {
            return Err(format!(
                "引数数不一致: {} に {} 個渡された",
                match &func.body {
                    GenBody::Func(f) => f.name.clone(),
                    _ => "?".to_string(),
                },
                args.len()
            ));
        }"""
assert s.count(old) == 1, ("first start", s.count(old))
s = s.replace(old, new, 1)

# C) 反復可能な値から内部反復子を作るヘルパを gen_id_of の前に挿入
old = """    /// `{value, done}` の結果オブジェクトを作る。"""
new = """    /// `yield*` 用に、反復可能な値を内部反復子へ変換する。
    /// generator はそのまま、配列・文字列は内部反復子に包む。
    fn make_iter_state(&mut self, v: &Value) -> Result<Value, String> {
        if self.gen_id_of(v).is_some() {
            return Ok(v.clone());
        }
        let items = match v {
            Value::Arr(_) => self.heap.as_array(v).unwrap_or_default(),
            Value::Str(_) => self
                .heap
                .get_str(v)
                .unwrap_or("")
                .chars()
                .map(|c| Value::StrHost(c.to_string()))
                .collect(),
            Value::Obj(_) => return Err("yield* は配列・文字列・generator が必要".into()),
            other => return Err(format!("yield* は反復不可: {other:?}")),
        };
        let id = self.next_gen_id;
        self.next_gen_id += 1;
        self.generators.insert(
            id,
            GeneratorState {
                body: GenBody::Items { items, next: 0 },
                args: Vec::new(),
                frame: None,
                stack_seg: Vec::new(),
                resume_frames: 0,
                resume_stack: 0,
                done: false,
                sent: None,
            },
        );
        let mut fields = BTreeMap::new();
        fields.insert("__gen".to_string(), Value::Number(id as f64));
        let obj = self.heap.alloc_obj(fields);
        Ok(obj)
    }

    /// `{value, done}` の結果オブジェクトを作る。"""
assert s.count(old) == 1, ("make_iter_state", s.count(old))
s = s.replace(old, new, 1)

# D) GC roots: sent も生かす
old = """            roots.extend(st.stack_seg.iter().cloned());
            roots.extend(st.args.iter().cloned());"""
new = """            roots.extend(st.stack_seg.iter().cloned());
            roots.extend(st.args.iter().cloned());
            roots.extend(st.sent.iter().cloned());"""
assert s.count(old) == 1, ("gc roots", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("vm part2 ok")
