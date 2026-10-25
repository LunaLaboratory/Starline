import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) Frame に construct_this を追加
old = """    /// try のハンドラ (捕获先IP, 捕获時のスタック位置)。
    handlers: Vec<(usize, usize)>,
}"""
new = """    /// try のハンドラ (捕获先IP, 捕获時のスタック位置)。
    handlers: Vec<(usize, usize)>,
    /// `new` 呼出時の this オブジェクト。Return 時に返す値を決めるのに使う。
    construct_this: Option<Value>,
}"""
assert s.count(old) == 1, ("frame", s.count(old))
s = s.replace(old, new, 1)

# 2) Frame 構築2箇所
old_run = """        self.frames.push(Frame {
            code: Rc::new(ops.to_vec()),
            ip: 0,
            env,
            parents: vec![self.globals.clone()],
            handlers: Vec::new(),
        });"""
new_run = """        self.frames.push(Frame {
            code: Rc::new(ops.to_vec()),
            ip: 0,
            env,
            parents: vec![self.globals.clone()],
            handlers: Vec::new(),
            construct_this: None,
        });"""
assert s.count(old_run) == 1, ("run frame", s.count(old_run))
s = s.replace(old_run, new_run, 1)

old_call = """                self.frames.push(Frame {
                    code: data.code.clone(),
                    ip: 0,
                    env,
                    parents: data.env.clone(),
                    handlers: Vec::new(),
                });"""
new_call = """                self.frames.push(Frame {
                    code: data.code.clone(),
                    ip: 0,
                    env,
                    parents: data.env.clone(),
                    handlers: Vec::new(),
                    construct_this: None,
                });"""
assert s.count(old_call) == 1, ("call frame", s.count(old_call))
s = s.replace(old_call, new_call, 1)

# 3) Op::New を enum に追加 (Call の次)
old_op = """                Op::Call(nargs) => {"""
assert s.count("    Call(usize),") == 1
s = s.replace(
    "    Call(usize),\n",
    "    Call(usize),\n    /// `new F(args)`: 新規オブジェクトを this に束縛して呼ぶ。\n    New(usize),\n",
    1,
)

# 4) Op::New の実行 + do_new
old_exec = """                Op::Call(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    self.do_call(callee, args)?;
                }"""
new_exec = """                Op::Call(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    self.do_call(callee, args)?;
                }
                Op::New(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    self.do_new(callee, args)?;
                }"""
assert s.count(old_exec) == 1, ("exec", s.count(old_exec))
s = s.replace(old_exec, new_exec, 1)

# 5) Return 時に construct_this を考慮
old_ret = """                Op::Return(_) => {
                    let v = self.stack.pop().unwrap_or(Value::Undefined);
                    if self.frames.len() == 1 {
                        self.stack.clear();
                        return Ok(());
                    }
                    self.frames.pop();
                    self.stack.push(v);
                }"""
new_ret = """                Op::Return(_) => {
                    let v = self.stack.pop().unwrap_or(Value::Undefined);
                    if self.frames.len() == 1 {
                        self.stack.clear();
                        return Ok(());
                    }
                    let fr = self.frames.pop().ok_or("フレーム不足")?;
                    // コンストラクタ呼出: オブジェクトを返した場合はそれを、
                    // そうでなければ this を返す (JS の new の意味論)。
                    match fr.construct_this {
                        Some(t) => match &v {
                            Value::Obj(_) => self.stack.push(v),
                            _ => self.stack.push(t),
                        },
                        None => self.stack.push(v),
                    }
                }"""
assert s.count(old_ret) == 1, ("ret", s.count(old_ret))
s = s.replace(old_ret, new_ret, 1)

# 6) do_new を do_call の後に追加
anchor = "    /// Math.* の計算。対象外のBuiltinなら None を返す (Hostへ委譲)。"
helper = """    /// `new F(args)` の実行。新規オブジェクトを this に束縛して呼ぶ。
    /// 組込み・メソッド・非関数への new は未対応でエラーにする。
    fn do_new(&mut self, callee: Value, args: Vec<Value>) -> Result<(), String> {
        match callee {
            Value::Func(_) => {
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
                let this_obj = self
                    .heap
                    .alloc_obj(std::collections::BTreeMap::new());
                let env = new_env();
                {
                    let mut m = env.borrow_mut();
                    m.insert("this".to_string(), this_obj.clone());
                    for (p, a) in data.params.iter().zip(args.iter()) {
                        m.insert(p.clone(), a.clone());
                    }
                }
                self.frames.push(Frame {
                    code: data.code.clone(),
                    ip: 0,
                    env,
                    parents: data.env.clone(),
                    handlers: Vec::new(),
                    construct_this: Some(this_obj),
                });
                Ok(())
            }
            other => Err(format!("new は関数にのみ対応: {other:?}")),
        }
    }

"""
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, helper + anchor, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("vm New done")
