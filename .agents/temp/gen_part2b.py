import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

def rep(old, new, tag):
    global s
    assert s.count(old) == 1, (tag, s.count(old))
    s = s.replace(old, new, 1)
    print(tag, "done")

# 1) unwind_exception: generator フレームが巻き込まれたら done にする
rep(
    """    fn unwind_exception(&mut self) -> bool {
        let exc = self.exception.clone().unwrap_or(Value::Undefined);
        while let Some(fr) = self.frames.last_mut() {
            if let Some((ip, stack_len)) = fr.handlers.pop() {
                self.stack.truncate(stack_len);
                self.exception = None;
                self.caught_stack.push(exc.clone());
                self.stack.push(exc);
                fr.ip = ip;
                return true;
            }
            self.frames.pop();
        }
        false
    }""",
    """    fn unwind_exception(&mut self) -> bool {
        let exc = self.exception.clone().unwrap_or(Value::Undefined);
        while let Some(fr) = self.frames.last_mut() {
            if let Some((ip, stack_len)) = fr.handlers.pop() {
                self.stack.truncate(stack_len);
                self.exception = None;
                self.caught_stack.push(exc.clone());
                self.stack.push(exc);
                fr.ip = ip;
                return true;
            }
            // generator 実行中に例外が外へ抜けた場合、その generator は完了扱いにする。
            if let Some(gid) = fr.gen_id {
                if let Some(st) = self.generators.get_mut(&gid) {
                    st.done = true;
                    st.frame = None;
                    st.stack_seg.clear();
                }
            }
            self.frames.pop();
        }
        false
    }""",
    "unwind gen",
)

# 2) gc(): generator の中断状態もルートにする
rep(
    """    /// GC: スタック・フレーム環境・グローバル環境をルートに回収する。
    pub fn gc(&mut self) {
        let mut roots: Vec<Value> = self.stack.clone();
        for env in self.frames.iter().flat_map(|f| {
            std::iter::once(&f.env)
                .chain(f.parents.iter())
        }) {
            roots.extend(env.borrow().values().cloned());
        }
        roots.extend(self.globals.borrow().values().cloned());""",
    """    /// GC: スタック・フレーム環境・グローバル環境・中断中 generator をルートに回収する。
    pub fn gc(&mut self) {
        let mut roots: Vec<Value> = self.stack.clone();
        for env in self.frames.iter().flat_map(|f| {
            std::iter::once(&f.env)
                .chain(f.parents.iter())
        }) {
            roots.extend(env.borrow().values().cloned());
        }
        // 中断中の generator が保持する環境・スタック断片も生かす。
        for st in self.generators.values() {
            if let Some(fr) = &st.frame {
                roots.extend(fr.env.borrow().values().cloned());
                for env in fr.parents.iter() {
                    roots.extend(env.borrow().values().cloned());
                }
            }
            roots.extend(st.stack_seg.iter().cloned());
            roots.extend(st.args.iter().cloned());
        }
        roots.extend(self.globals.borrow().values().cloned());""",
    "gc roots",
)

# 3) iterate_values: generator オブジェクトの for-of は未対応と明示
rep(
    """    fn iterate_values(&self, v: &Value) -> Result<Vec<Value>, String> {
        match v {
            Value::Arr(_) => Ok(self.heap.as_array(v).unwrap_or_default()),""",
    """    fn iterate_values(&self, v: &Value) -> Result<Vec<Value>, String> {
        // generator の for-of (イテレータプロトコル) は未対応。
        if self.gen_id_of(v).is_some() {
            return Err("generator の for-of は未対応".into());
        }
        match v {
            Value::Arr(_) => Ok(self.heap.as_array(v).unwrap_or_default()),""",
    "iterate guard",
)

# 4) helpers: do_new の前に追加
rep(
    "    /// Math.* の計算。対象外のBuiltinなら None を返す (Hostへ委譲)。",
    """    /// generator オブジェクトのヒープ idx を返す (generator でなければ None)。
    fn gen_id_of(&self, v: &Value) -> Option<u32> {
        match v {
            Value::Obj(_) => match self.heap.get_obj(v) {
                Some(m) => match m.get("__gen") {
                    Some(Value::Number(n)) => Some(*n as u32),
                    _ => None,
                },
                None => None,
            },
            _ => None,
        }
    }

    /// `{value, done}` の結果オブジェクトを作る。
    fn gen_result_obj(&mut self, value: Value, done: bool) -> Result<Value, String> {
        let mut fields = BTreeMap::new();
        fields.insert("value".to_string(), value);
        fields.insert("done".to_string(), Value::Bool(done));
        Ok(self.heap.alloc_obj(fields))
    }

    /// generator 関数の呼出: 本体は実行せず generator オブジェクトを返す。
    fn call_generator(&mut self, data: Rc<FuncData>, args: Vec<Value>) -> Result<(), String> {
        let id = self.next_gen_id;
        self.next_gen_id += 1;
        self.generators.insert(
            id,
            GeneratorState {
                func: data,
                args,
                frame: None,
                stack_seg: Vec::new(),
                resume_frames: 0,
                resume_stack: 0,
                done: false,
            },
        );
        let mut fields = BTreeMap::new();
        fields.insert("__gen".to_string(), Value::Number(id as f64));
        let obj = self.heap.alloc_obj(fields);
        self.stack.push(obj);
        Ok(())
    }

    /// `gen.next()` の実行。再開時は結果が後から積まれるため Option を返す
    /// (Some = 即時結果、None = 再開して後から結果が積まれる)。
    fn generator_next(&mut self, recv: Value, _args: &[Value]) -> Result<Option<Value>, String> {
        let id = self.gen_id_of(&recv).ok_or("next は generator にのみ対応")?;
        // 借用を分けるため先に状態を読む。
        let (done, func, args) = match self.generators.get(&id) {
            Some(st) => (st.done, st.func.clone(), st.args.clone()),
            None => return Err("不明な generator".into()),
        };
        if done {
            // 完了済みは何度呼んでも {value: undefined, done: true}。
            return Ok(Some(self.gen_result_obj(Value::Undefined, true)?));
        }
        // 実行中の generator への再入は未対応
        // (フレームが積まれている = 実行中のため)。
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        if self.generators[&id].frame.is_some() {
            // 中断状態から再開する。
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            st.resume_stack = self.stack.len();
            let seg = std::mem::take(&mut st.stack_seg);
            let frame = st.frame.take().ok_or("generator の再開に失敗")?;
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(None);
        }
        // 初回起動: 引数を束縛したフレームを作る。
        if args.len() != func.params.len() {
            return Err(format!(
                "引数数不一致: {} に {} 個渡された",
                func.name,
                args.len()
            ));
        }
        let env = new_env();
        {
            let mut m = env.borrow_mut();
            for (p, a) in func.params.iter().zip(args.iter()) {
                m.insert(p.clone(), a.clone());
            }
        }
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
        st.running = true;
        self.frames.push(frame);
        Ok(None)
    }

    /// Math.* の計算。対象外のBuiltinなら None を返す (Hostへ委譲)。""",
    "helpers",
)

io.open(p, "w", encoding="utf-8").write(s)
print("part2b written")
