import io

p = "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs"
s = io.open(p, encoding="utf-8").read()

old = """    ops.push(Op::LoadVar(it.clone()));
    ops.push(Op::ConstString("next".to_string()));
    ops.push(Op::GetProp("next".to_string()));"""
new = """    ops.push(Op::LoadVar(it.clone()));
    ops.push(Op::GetProp("next".to_string()));"""
assert s.count(old) == 1, ("next", s.count(old))
s = s.replace(old, new, 1)

old = 'ops.push(Op::LoadVar(res.clone()));\n    ops.push(Op::ConstString("done".to_string()));\n    ops.push(Op::GetProp("done".to_string()));'
new = 'ops.push(Op::LoadVar(res.clone()));\n    ops.push(Op::GetProp("done".to_string()));'
assert s.count(old) == 1, ("done", s.count(old))
s = s.replace(old, new, 1)

# value は 2 箇所 (yield %res.value と yield* 式の値) あるのでまとめて置換。
old = 'ops.push(Op::LoadVar(res.clone()));\n    ops.push(Op::ConstString("value".to_string()));\n    ops.push(Op::GetProp("value".to_string()));'
new = 'ops.push(Op::LoadVar(res.clone()));\n    ops.push(Op::GetProp("value".to_string()));'
assert s.count(old) == 2, ("value", s.count(old))
s = s.replace(old, new)
io.open(p, "w", encoding="utf-8").write(s)
print("yield* getprop fixed")

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

old = """                Op::Add => self.binop(|a, b| a + b)?,"""
new = """                Op::Add => {
                    // `+` は片方が文字列なら連結、そうでなければ数値加算。
                    let b = self.stack.pop().ok_or("スタック不足")?;
                    let a = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.add_values(a, b)?;
                    self.stack.push(v);
                }"""
assert s.count(old) == 1, ("add op", s.count(old))
s = s.replace(old, new, 1)

anchor = """    fn cmpop(&mut self, f: impl Fn(f64, f64) -> bool) -> Result<(), String> {"""
helper = """    /// JS の `+`。片方が文字列なら連結、それ以外は数値加算。
    fn add_values(&mut self, a: Value, b: Value) -> Result<Value, String> {
        let is_str = |v: &Value| matches!(v, Value::Str(_) | Value::StrHost(_));
        if is_str(&a) || is_str(&b) {
            let sa = self.to_js_string(&a)?;
            let sb = self.to_js_string(&b)?;
            let joined = format!("{sa}{sb}");
            return Ok(self.heap.alloc_str(&joined));
        }
        let na = self.to_number(&a)?;
        let nb = self.to_number(&b)?;
        Ok(Value::Number(na + nb))
    }

    /// 算術演算用の数値化 (真偽値・null・undefined も数値になる)。
    fn to_number(&self, v: &Value) -> Result<f64, String> {
        match v {
            Value::Number(n) => Ok(*n),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Value::Null => Ok(0.0),
            Value::Undefined => Ok(f64::NAN),
            other => Err(format!("数値が必要: {other:?}")),
        }
    }

"""
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, helper + anchor, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("vm add_values ok")
