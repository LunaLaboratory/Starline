import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) 共通の引数束縛ヘルパを追加 (do_call の直前)
anchor = "    fn do_call(&mut self, callee: Value, args: Vec<Value>) -> Result<(), String> {"
helper = """    /// 引数を env に束縛する。足りない分は undefined (JS の既定動作)。
    /// 余った分は無視する (`arguments` は未対応)。
    fn bind_params(params: &[String], args: &[Value]) -> Env {
        let env = new_env();
        {
            let mut m = env.borrow_mut();
            for (i, p) in params.iter().enumerate() {
                let v = args.get(i).cloned().unwrap_or(Value::Undefined);
                m.insert(p.clone(), v);
            }
        }
        env
    }

"""
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, helper + anchor, 1)

# 2) do_call: 厳密な引数数チェックを外して bind_params を使う
old = """            Value::Func(_) => {
                let data = self
                    .heap
                    .get_func(&callee)
                    .ok_or("関数オブジェクトの取得失敗")?;
                if args.len() != data.params.len() {
                    return Err(format!(
                        "引数数不一致: {} に {} 個渡された",
                        data.name,
                        args.len()
                    ));
                }
                // generator 関数の呼出: 本体は実行せず generator オブジェクトを返す。
                if data.is_generator {
                    return self.call_generator(data.clone(), args);
                }
                let env = new_env();
                {
                    let mut m = env.borrow_mut();
                    for (p, a) in data.params.iter().zip(args.iter()) {
                        m.insert(p.clone(), a.clone());
                    }
                }
                self.frames.push(Frame {"""
new = """            Value::Func(_) => {
                let data = self
                    .heap
                    .get_func(&callee)
                    .ok_or("関数オブジェクトの取得失敗")?;
                // generator 関数の呼出: 本体は実行せず generator オブジェクトを返す。
                if data.is_generator {
                    return self.call_generator(data.clone(), args);
                }
                let env = Self::bind_params(&data.params, &args);
                self.frames.push(Frame {"""
assert s.count(old) == 1, ("do_call", s.count(old))
s = s.replace(old, new, 1)

# 3) do_new 側も同様
old = """                let this_obj = self
                    .heap
                    .alloc_obj(std::collections::BTreeMap::new());
                let env = new_env();
                {
                    let mut m = env.borrow_mut();
                    m.insert("this".to_string(), this_obj.clone());
                    for (p, a) in data.params.iter().zip(args.iter()) {
                        m.insert(p.clone(), a.clone());
                    }
                }"""
new = """                let this_obj = self
                    .heap
                    .alloc_obj(std::collections::BTreeMap::new());
                let mut env = Self::bind_params(&data.params, &args);
                {
                    let mut m = env.borrow_mut();
                    m.insert("this".to_string(), this_obj.clone());
                }"""
assert s.count(old) == 1, ("do_new", s.count(old))
s = s.replace(old, new, 1)

# 4) generator 初回起動も同様
old = """        // 初回起動: 引数を束縛したフレームを作る。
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
        }"""
new = """        // 初回起動: 引数を束縛したフレームを作る (足りない分は undefined)。
        let env = Self::bind_params(&func.params, &args);"""
assert s.count(old) == 1, ("gen start", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("arity lenient ok")
