import io

p = "projects/software/bang-runtime/crates/bang-engine/src/gc.rs"
s = io.open(p, encoding="utf-8").read()
old = """            Builtin::MathAbs => "abs","""
new = """            Builtin::ArrayIsArray => "isArray",
            Builtin::ObjectKeys => "keys",
            Builtin::ObjectValues => "values",
            Builtin::ObjectEntries => "entries",
            Builtin::ObjectAssign => "assign",
            Builtin::ObjectFreeze => "freeze",
            Builtin::ObjectGetOwnPropertyNames => "getOwnPropertyNames",
            Builtin::ObjectDefineProperty => "defineProperty",
            Builtin::ObjectGetOwnPropertyDescriptor => "getOwnPropertyDescriptor",
            Builtin::MathAbs => "abs","""
assert s.count(old) == 1, ("operation", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("gc operations added")

# ---- vm.rs: object_builtin 実装 + call_builtin 接続 + install ----
p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) object_builtin を math_builtin の直前に挿入
anchor = "    /// Math.* の計算。対象外のBuiltinなら None を返す (Hostへ委譲)。"
helper = '''    /// Array.* / Object.* など Rust 側で実装する静的メソッド。
    /// 対象外の Builtin なら None (Host へ委譲)。
    fn object_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let v = match b {
            Builtin::ArrayIsArray => {
                Value::Bool(matches!(args.first(), Some(Value::Arr(_))))
            }
            Builtin::ObjectKeys | Builtin::ObjectGetOwnPropertyNames => {
                // 列挙可能の区別はしていない (keys == getOwnPropertyNames)。
                let target = args.first().ok_or("Object.keys の引数不足")?;
                let names = self
                    .heap
                    .get_obj(target)
                    .ok_or("Object.keys はオブジェクトが必要")?
                    .keys()
                    .cloned();
                let items: Vec<Value> = names
                    .into_iter()
                    .map(|k| Value::StrHost(k))
                    .collect();
                self.heap.alloc_arr(items)
            }
            Builtin::ObjectValues => {
                let target = args.first().ok_or("Object.values の引数不足")?;
                let vals = self
                    .heap
                    .get_obj(target)
                    .ok_or("Object.values はオブジェクトが必要")?
                    .values()
                    .cloned();
                self.heap.alloc_arr(vals)
            }
            Builtin::ObjectEntries => {
                let target = args.first().ok_or("Object.entries の引数不足")?;
                let pairs = self
                    .heap
                    .get_obj(target)
                    .ok_or("Object.entries はオブジェクトが必要")?
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect::<Vec<_>>();
                let items: Vec<Value> = pairs
                    .into_iter()
                    .map(|(k, v)| {
                        let mut m = std::collections::BTreeMap::new();
                        m.insert("key".to_string(), Value::StrHost(k));
                        m.insert("value".to_string(), v);
                        self.heap.alloc_obj(m)
                    })
                    .collect();
                self.heap.alloc_arr(items)
            }
            Builtin::ObjectAssign => {
                // 第1引数に後続の引数のプロパティを書き込む。
                let target = args.first().cloned().ok_or("Object.assign の対象不足")?;
                if self.heap.get_obj(&target).is_none() {
                    return Err("Object.assign の対象はオブジェクトが必要".into());
                }
                for src in args.iter().skip(1) {
                    let fields = match self.heap.get_obj(src) {
                        Some(m) => m.clone(),
                        None => continue,
                    };
                    for (k, v) in fields {
                        self.set_member(target.clone(), Value::StrHost(k), v)?;
                    }
                }
                target
            }
            Builtin::ObjectFreeze => {
                // 凍結状態は追跡しない (値を返すだけ)。
                args.first().cloned().unwrap_or(Value::Undefined)
            }
            Builtin::ObjectDefineProperty => {
                // データディスクリプタ ({value, writable, ...}) のみ対応。
                // getter/setter (get/set に関数を入れる形) は未対応。
                let target = args.first().cloned().ok_or("defineProperty の対象不足")?;
                let key = args.get(1).ok_or("defineProperty のキー不足")?;
                let desc = args.get(2).ok_or("defineProperty のディスクリプタ不足")?;
                let key_str = self.to_js_string(key)?;
                if let Some(Value::Obj(_)) = desc {
                    let has_get = matches!(
                        self.heap.get_obj(desc).and_then(|m| m.get("get")),
                        Some(Value::Func(_)) | Some(Value::Builtin(_))
                    );
                    if has_get {
                        return Err("getter/setter ディスクリプタは未対応".into());
                    }
                }
                let value = self
                    .heap
                    .get_obj(desc)
                    .and_then(|m| m.get("value").cloned())
                    .unwrap_or(Value::Undefined);
                self.set_member(target.clone(), Value::StrHost(key_str), value)?;
                target
            }
            Builtin::ObjectGetOwnPropertyDescriptor => {
                let target = args.first().ok_or("getOwnPropertyDescriptor の対象不足")?;
                let key = args.get(1).ok_or("getOwnPropertyDescriptor のキー不足")?;
                let key_str = self.to_js_string(key)?;
                match self
                    .heap
                    .get_obj(target)
                    .and_then(|m| m.get(&key_str).cloned())
                {
                    Some(value) => {
                        let mut m = std::collections::BTreeMap::new();
                        m.insert("value".to_string(), value);
                        m.insert("writable".to_string(), Value::Bool(true));
                        m.insert("enumerable".to_string(), Value::Bool(true));
                        m.insert("configurable".to_string(), Value::Bool(true));
                        self.heap.alloc_obj(m)
                    }
                    None => Value::Undefined,
                }
            }
            _ => return Ok(None),
        };
        Ok(Some(v))
    }

''' + anchor
assert s.count(anchor) == 1, ("anchor", s.count(anchor))
s = s.replace(anchor, helper, 1)

# 2) call_builtin に接続
old = """        if b == Builtin::Eval {
            return self.eval_builtin(args);
        }"""
new = """        if let Some(v) = self.object_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::Eval {
            return self.eval_builtin(args);
        }"""
assert s.count(old) == 1, ("call_builtin", s.count(old))
s = s.replace(old, new, 1)

# 3) install_builtins に Array / Object / Symbol を追加
old = """        // Math: Rust側で計算する (Hostは介在しない)。"""
new = """        // Array: Rust側で実装する静的メソッドのみ。
        // (Array.prototype のメソッドは配列値へのプロパティアクセスで解決する)
        let mut array_obj = BTreeMap::new();
        array_obj.insert(
            "isArray".to_string(),
            Value::Builtin(Builtin::ArrayIsArray),
        );
        let array_obj = self.heap.alloc_obj(array_obj);
        self.globals.borrow_mut().insert("Array".into(), array_obj);

        // Object: Rust側で実装する静的メソッド。
        let mut object_obj = BTreeMap::new();
        for (name, b) in [
            ("keys", Builtin::ObjectKeys),
            ("values", Builtin::ObjectValues),
            ("entries", Builtin::ObjectEntries),
            ("assign", Builtin::ObjectAssign),
            ("freeze", Builtin::ObjectFreeze),
            ("getOwnPropertyNames", Builtin::ObjectGetOwnPropertyNames),
            ("defineProperty", Builtin::ObjectDefineProperty),
            (
                "getOwnPropertyDescriptor",
                Builtin::ObjectGetOwnPropertyDescriptor,
            ),
        ] {
            object_obj.insert(name.to_string(), Value::Builtin(b));
        }
        let object_obj = self.heap.alloc_obj(object_obj);
        self.globals.borrow_mut().insert("Object".into(), object_obj);

        // Symbol: well-known symbol は専用値として文字列化する表現を使う。
        let mut symbol_obj = BTreeMap::new();
        for name in [
            "iterator",
            "asyncIterator",
            "hasInstance",
            "toPrimitive",
            "toStringTag",
            "species",
            "dispose",
            "asyncDispose",
        ] {
            symbol_obj.insert(
                name.to_string(),
                Value::StrHost(format!("Symbol(Symbol.{name})")),
            );
        }
        let symbol_obj = self.heap.alloc_obj(symbol_obj);
        self.globals.borrow_mut().insert("Symbol".into(), symbol_obj);

        // Math: Rust側で計算する (Hostは介在しない)。"""
assert s.count(old) == 1, ("install", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("vm object builtins ok")
