import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

def rep(old, new, tag):
    global s
    assert s.count(old) == 1, (tag, s.count(old))
    s = s.replace(old, new, 1)
    print(tag, "done")

# 1) Op::Yield 実行 (Throw の直後)
rep(
    """                Op::Throw => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.exception = Some(v);
                }""",
    """                Op::Throw => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.exception = Some(v);
                }
                Op::Yield => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    // generator の外での yield はエラー。
                    let fi2 = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
                    let gid = self.frames[fi2].gen_id.ok_or("yield は generator の外では使えない")?;
                    let base = self.generators.get(&gid).map(|st| st.resume_stack).unwrap_or(0);
                    // 現在のフレームを複製して保存し、スタック断片と共に退避する。
                    let saved = self.frames[fi2].clone();
                    let seg: Vec<Value> = self.stack.split_off(base);
                    // generator フレームと、それより上のフレームを外す。
                    while self.frames.len() > self.generators[&gid].resume_frames {
                        self.frames.pop();
                    }
                    if let Some(st) = self.generators.get_mut(&gid) {
                        st.frame = Some(saved);
                        st.stack_seg = seg;
                    }
                    // 呼出元に {value, done:false} を返す。
                    let ret = self.gen_result_obj(v, false)?;
                    self.stack.push(ret);
                }""",
    "yield arm",
)

# 2) get_member: generator の next
rep(
    """            Value::Obj(_) => {
                // JS仕様どおり、存在しないプロパティは undefined (例外にしない)。
                let fields = self.heap.get_obj(obj).ok_or("オブジェクトでない値")?;
                Ok(fields.get(&name).cloned().unwrap_or(Value::Undefined))
            }""",
    """            Value::Obj(_) => {
                let fields = self.heap.get_obj(obj).ok_or("オブジェクトでない値")?;
                // generator オブジェクトの `.next` は組込みメソッド。
                if name == "next" {
                    if let Some(Value::Number(_)) = fields.get("__gen") {
                        return Ok(Value::Method(Builtin::GeneratorNext, Box::new(obj.clone())));
                    }
                }
                // JS仕様どおり、存在しないプロパティは undefined (例外にしない)。
                Ok(fields.get(&name).cloned().unwrap_or(Value::Undefined))
            }""",
    "get_member next",
)

# 3) do_call Func: generator 分岐
rep(
    """                if args.len() != data.params.len() {
                    return Err(format!(
                        "引数数不一致: {} に {} 個渡された",
                        data.name,
                        args.len()
                    ));
                }
                let env = new_env();""",
    """                if args.len() != data.params.len() {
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
                let env = new_env();""",
    "do_call gen branch",
)

# 4) Method arm: GeneratorNext 特別扱い
rep(
    """            Value::Method(b, recv) => {
                let ret = self.call_method(b, *recv, &args)?;
                self.stack.push(ret);
                Ok(())
            }""",
    """            Value::Method(b, recv) => {
                // `.next()` は再開時に結果が後から積まれるため、即時 push しない。
                if b == Builtin::GeneratorNext {
                    if let Some(v) = self.generator_next(*recv, &args)? {
                        self.stack.push(v);
                    }
                    return Ok(());
                }
                let ret = self.call_method(b, *recv, &args)?;
                self.stack.push(ret);
                Ok(())
            }""",
    "method arm",
)

# 5) Return: generator 完了の wrap (construct_this とは排他)
rep(
    """                    // コンストラクタ呼出: オブジェクトを返した場合はそれを、
                    // そうでなければ this を返す (JS の new の意味論)。
                    match fr.construct_this {
                        Some(t) => match &v {
                            Value::Obj(_) => self.stack.push(v),
                            _ => self.stack.push(t),
                        },
                        None => self.stack.push(v),
                    }""",
    """                    // generator の完了: {value, done:true} を返し、状態を完了にする。
                    // (new との併用は無いため construct_this より優先する)
                    if let Some(gid) = fr.gen_id {
                        if let Some(st) = self.generators.get_mut(&gid) {
                            st.done = true;
                            st.frame = None;
                            st.stack_seg.clear();
                        }
                        let wrapped = self.gen_result_obj(v, true)?;
                        self.stack.push(wrapped);
                    } else {
                        // コンストラクタ呼出: オブジェクトを返した場合はそれを、
                        // そうでなければ this を返す (JS の new の意味論)。
                        match fr.construct_this {
                            Some(t) => match &v {
                                Value::Obj(_) => self.stack.push(v),
                                _ => self.stack.push(t),
                            },
                            None => self.stack.push(v),
                        }
                    }""",
    "return gen",
)

io.open(p, "w", encoding="utf-8").write(s)
print("part2a written")
