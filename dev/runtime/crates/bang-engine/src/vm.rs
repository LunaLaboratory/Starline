//! 値スタック + フレームスタック VM。Host ABI は Host トレイトで抽象化し、
//! Rust側は文字列をプリミティブとして渡す (GCオブジェクトは渡さない)。

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use crate::gc::{Builtin, FuncData, Heap, Value};
use crate::parser;

/// スコープ環境。Rc/RefCell にしてクロージャが同一のスコープを参照できるようにする。
pub type Env = Rc<RefCell<HashMap<String, Value>>>;

fn new_env() -> Env {
    Rc::new(RefCell::new(HashMap::new()))
}

#[derive(Debug, Clone)]
pub enum Op {
    ConstNumber(f64),
    ConstString(String),
    ConstBool(bool),
    ConstNull,
    ConstUndefined,
    LoadVar(String),
    StoreVar(String),
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Gt,
    Jump(usize),
    JumpIfFalse(usize),
    JumpIfTrue(usize),
    JumpIfFalseKeep(usize),
    JumpIfTrueKeep(usize),
    GetProp(String),
    /// スタック先頭を複製する (switch の case 判定用)。
    Peek,
    /// キーを積む (オブジェクトリテラル/プロパティ代入用)。
    PushKey(String),
    /// [obj, value] → value
    SetProp,
    /// [obj, index, value] → value
    SetIndex,
    /// [obj, index] → value
    GetIndex,
    /// 配列生成: 直近 n 個の値を要素にする。
    NewArray(usize),
    /// オブジェクト生成: 直近 2n 個 (key, value の組) をプロパティにする。
    NewObject(usize),
    /// 文字列連結: 直近 n 個の値を連結する。
    Concat(usize),
    Not,
    Neg,
    Typeof,
    Le,
    Ge,
    StrictEq,
    StrictNe,
    /// for-in の反復子を初期化する (オブジェクトを pop)。
    ForInInit,
    /// 反復子から次のキーを取り出す (キーと継続フラグを積む)。
    ForInNext,
    /// for-in の反復子を解放する。
    ForInEnd,
    Call(usize),
    MakeFunction {
        name: String,
        params: Vec<String>,
        code: Rc<Vec<Op>>,
    },
    Return(Option<usize>),
    Pop,
    Halt,
}

/// Bang の Host ABI: host.call(module, operation, arguments)。
/// 引数はプリミティブ/文字列 (GC管理外の StrHost) のみ渡す。
pub trait Host {
    fn call(&mut self, module: &str, operation: &str, args: &[Value]) -> Value;
}

/// 標準の Host: console.log を標準出力へ。
pub struct StdHost;

impl Host for StdHost {
    fn call(&mut self, module: &str, operation: &str, args: &[Value]) -> Value {
        if module == "console" && operation == "log" {
            let parts: Vec<String> = args.iter().map(display_host_value).collect();
            println!("{}", parts.join(" "));
        }
        Value::Undefined
    }
}

/// 出力を検証するための Host (テスト)。
pub struct RecordHost {
    pub lines: Vec<String>,
}

impl RecordHost {
    pub fn new() -> Self {
        Self { lines: Vec::new() }
    }
}

impl Host for RecordHost {
    fn call(&mut self, _module: &str, _op: &str, args: &[Value]) -> Value {
        self.lines
            .push(args.iter().map(display_host_value).collect::<Vec<_>>().join(" "));
        Value::Undefined
    }
}

pub fn display_host_value(v: &Value) -> String {
    match v {
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Undefined => "undefined".into(),
        Value::Builtin(_) => "[builtin]".into(),
        Value::Method(_, _) => "[function]".into(),
        Value::Func(_) => "[function]".into(),
        Value::Obj(_) => "[object]".into(),
        Value::Arr(_) => "[array]".into(),
        Value::Str(_) => "[string]".into(),
        Value::StrHost(s) => s.clone(),
    }
}

struct Frame {
    code: Rc<Vec<Op>>,
    ip: usize,
    /// このフレームのローカル環境。
    env: Env,
    /// レキシカルな親スコープの連鎖 (クロージャで捕捉)。
    parents: Vec<Env>,
}

pub struct Vm<H: Host> {
    heap: Heap,
    globals: Env,
    stack: Vec<Value>,
    frames: Vec<Frame>,
    /// for-in の反復子スタック。
    forin: Vec<std::vec::IntoIter<String>>,
    host: H,
}

impl<H: Host> Vm<H> {
    pub fn new(host: H) -> Self {
        let mut vm = Self {
            heap: Heap::new(),
            globals: new_env(),
            stack: Vec::new(),
            frames: Vec::new(),
            forin: Vec::new(),
            host,
        };
        vm.install_builtins();
        vm
    }

    fn install_builtins(&mut self) {
        let mut console = BTreeMap::new();
        console.insert("log".to_string(), Value::Builtin(Builtin::ConsoleLog));
        let obj = self.heap.alloc_obj(console);
        self.globals
            .borrow_mut()
            .insert("console".to_string(), obj);
    }

    pub fn run_source(&mut self, source: &str) -> Result<(), String> {
        let ast = parser::parse(source)?;
        let ops = crate::compiler::compile(&ast)?;
        self.run(&ops)
    }

    pub fn run(&mut self, ops: &[Op]) -> Result<(), String> {
        let env = new_env();
        self.frames.push(Frame {
            code: Rc::new(ops.to_vec()),
            ip: 0,
            env,
            parents: vec![self.globals.clone()],
        });
        loop {
            let fi = match self.frames.len().checked_sub(1) {
                Some(i) => i,
                None => return Ok(()),
            };
            let ip = self.frames[fi].ip;
            if ip >= self.frames[fi].code.len() {
                self.frames.pop();
                continue;
            }
            let op = self.frames[fi].code[ip].clone();
            self.frames[fi].ip += 1;
            match op {
                Op::ConstNumber(n) => self.stack.push(Value::Number(n)),
                Op::ConstString(s) => {
                    let v = self.heap.alloc_str(&s);
                    self.stack.push(v);
                }
                Op::ConstBool(b) => self.stack.push(Value::Bool(b)),
                Op::ConstNull => self.stack.push(Value::Null),
                Op::ConstUndefined => self.stack.push(Value::Undefined),
                Op::LoadVar(name) => {
                    let v = self
                        .lookup(&name)
                        .ok_or_else(|| format!("未定義の変数: {name}"))?;
                    self.stack.push(v);
                }
                Op::StoreVar(name) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.frames[fi].env.borrow_mut().insert(name, v);
                }
                Op::Add => self.binop(|a, b| a + b)?,
                Op::Sub => self.binop(|a, b| a - b)?,
                Op::Mul => self.binop(|a, b| a * b)?,
                Op::Div => self.binop(|a, b| a / b)?,
                Op::Eq => self.cmpop(|a, b| a == b)?,
                Op::Ne => self.cmpop(|a, b| a != b)?,
                Op::Lt => self.cmpop(|a, b| a < b)?,
                Op::Gt => self.cmpop(|a, b| a > b)?,
                Op::Jump(t) => self.frames[fi].ip = t,
                Op::JumpIfTrue(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    if self.truthy(&v) {
                        self.frames[fi].ip = t;
                    }
                }
                Op::Peek => {
                    let v = self.stack.last().ok_or("スタック不足")?.clone();
                    self.stack.push(v);
                }
                Op::PushKey(k) => self.stack.push(Value::StrHost(k.clone())),
                Op::SetProp => {
                    let value = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let ret = value.clone();
                    self.set_member(obj, key, value)?;
                    self.stack.push(ret);
                }
                Op::SetIndex => {
                    let value = self.stack.pop().ok_or("スタック不足")?;
                    let index = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let ret = value.clone();
                    self.set_member(obj, index, value)?;
                    self.stack.push(ret);
                }
                Op::GetIndex => {
                    let index = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.get_member(&obj, &index)?;
                    self.stack.push(v);
                }
                Op::NewArray(n) => {
                    let items = self.pop_n(n)?;
                    let v = self.heap.alloc_arr(items);
                    self.stack.push(v);
                }
                Op::NewObject(n) => {
                    let flat = self.pop_n(n * 2)?;
                    let mut fields = BTreeMap::new();
                    for pair in flat.chunks(2) {
                        let key = match &pair[0] {
                            Value::StrHost(s) => s.clone(),
                            Value::Number(x) => crate::gc::number_to_index_key(*x),
                            Value::Str(_) => self
                                .heap
                                .get_str(&pair[0])
                                .map(|s| s.to_string())
                                .unwrap_or_default(),
                            other => return Err(format!("オブジェクトキーが不正: {other:?}")),
                        };
                        fields.insert(key, pair[1].clone());
                    }
                    let v = self.heap.alloc_obj(fields);
                    self.stack.push(v);
                }
                Op::Concat(n) => {
                    let parts = self.pop_n(n)?;
                    let mut s = String::new();
                    for p in parts {
                        s.push_str(&self.to_js_string(&p)?);
                    }
                    let v = self.heap.alloc_str(&s);
                    self.stack.push(v);
                }
                Op::Not => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.stack.push(Value::Bool(!self.truthy(&v)));
                }
                Op::Neg => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    match v {
                        Value::Number(n) => self.stack.push(Value::Number(-n)),
                        _ => return Err("数値以外の単項マイナス".into()),
                    }
                }
                Op::Typeof => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let t = match &v {
                        Value::Undefined => "undefined",
                        Value::Null => "object",
                        Value::Bool(_) => "boolean",
                        Value::Number(_) => "number",
                        Value::Str(_) | Value::StrHost(_) => "string",
                        Value::Func(_) | Value::Builtin(_) => "function",
                        Value::Obj(_) | Value::Arr(_) => "object",
                        Value::Method(_, _) => "function",
                    };
                    let v = self.heap.alloc_str(t);
                    self.stack.push(v);
                }
                Op::Le => self.cmpop(|a, b| a <= b)?,
                Op::Ge => self.cmpop(|a, b| a >= b)?,
                Op::StrictEq => self.stricteq(true)?,
                Op::StrictNe => self.stricteq(false)?,
                Op::ForInInit => {
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let keys = self.enum_keys(&obj)?;
                    self.forin.push(keys.into_iter());
                }
                Op::ForInNext => {
                    let next = self.forin.last_mut().and_then(|it| it.next());
                    let flag = next.is_some();
                    let key = match next {
                        Some(k) => self.heap.alloc_str(&k),
                        None => Value::Undefined,
                    };
                    self.stack.push(key);
                    self.stack.push(Value::Bool(flag));
                }
                Op::ForInEnd => {
                    self.forin.pop();
                }
                Op::JumpIfFalse(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    if !self.truthy(&v) {
                        self.frames[fi].ip = t;
                    }
                }
                Op::JumpIfFalseKeep(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let keep = self.truthy(&v);
                    self.stack.push(v);
                    if !keep {
                        self.frames[fi].ip = t;
                    }
                }
                Op::JumpIfTrueKeep(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let keep = self.truthy(&v);
                    self.stack.push(v);
                    if keep {
                        self.frames[fi].ip = t;
                    }
                }
                Op::GetProp(name) => {
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.get_member(&obj, &Value::StrHost(name.clone()))?;
                    self.stack.push(v);
                }
                Op::Call(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    self.do_call(callee, args)?;
                }
                Op::MakeFunction { name, params, code } => {
                    // クロージャは生成時点のスコープ連鎖 ( innermost → globals ) を捕捉する。
                    let mut parents = self.frames[fi].parents.clone();
                    parents.push(self.frames[fi].env.clone());
                    let data = Rc::new(FuncData {
                        name,
                        params,
                        code,
                        env: parents,
                    });
                    let v = self.heap.alloc_func(data);
                    self.stack.push(v);
                }
                Op::Return(_) => {
                    let v = self.stack.pop().unwrap_or(Value::Undefined);
                    if self.frames.len() == 1 {
                        self.stack.clear();
                        return Ok(());
                    }
                    self.frames.pop();
                    self.stack.push(v);
                }
                Op::Pop => {
                    self.stack.pop();
                }
                Op::Halt => {
                    if self.frames.len() == 1 {
                        return Ok(());
                    }
                    self.frames.pop();
                }
            }
        }
    }

    /// スタックから n 個を取り出す (順序を保つ)。
    fn pop_n(&mut self, n: usize) -> Result<Vec<Value>, String> {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.insert(0, self.stack.pop().ok_or("スタック不足")?);
        }
        Ok(v)
    }

    /// プロパティ取得。配列の length/添字、オブジェクトのプロパティ、組み込みメソッド]。
    fn get_member(&self, obj: &Value, key: &Value) -> Result<Value, String> {
        let name = match key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self
                .heap
                .get_str(key)
                .map(|s| s.to_string())
                .unwrap_or_default(),
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        match obj {
            Value::Arr(_) => {
                if name == "length" {
                    return Ok(Value::Number(
                        self.heap.as_array(obj).map(|a| a.len()).unwrap_or(0) as f64,
                    ));
                }
                if let Some(idx) = name.parse::<usize>().ok() {
                    let items = self.heap.as_array(obj).unwrap_or_default();
                    return Ok(items.get(idx).cloned().unwrap_or(Value::Undefined));
                }
                match name.as_str() {
                    "push" => Ok(Value::Method(Builtin::ArrayPush, Box::new(obj.clone()))),
                    "pop" => Ok(Value::Method(Builtin::ArrayPop, Box::new(obj.clone()))),
                    "join" => Ok(Value::Method(Builtin::ArrayJoin, Box::new(obj.clone()))),
                    other => Err(format!("未対応のArrayプロパティ: {other}")),
                }
            }
            Value::Obj(_) => {
                let fields = self
                    .heap
                    .get_obj(obj)
                    .ok_or("オブジェクトでない値")?;
                fields
                    .get(&name)
                    .cloned()
                    .ok_or_else(|| format!("未定義のプロパティ: {name}"))
            }
            Value::Str(_) => {
                let s = self.heap.get_str(obj).unwrap_or("").to_string();
                if name == "length" {
                    return Ok(Value::Number(s.chars().count() as f64));
                }
                match name.as_str() {
                    "toUpperCase" => Ok(Value::Method(Builtin::StrToUpper, Box::new(obj.clone()))),
                    "toLowerCase" => Ok(Value::Method(Builtin::StrToLower, Box::new(obj.clone()))),
                    other => Err(format!("未対応のStringプロパティ: {other}")),
                }
            }
            other => Err(format!("プロパティアクセス不可: {other:?}")),
        }
    }

    /// プロパティ設定。オブジェクトはフィールド更新、配列は添字/ push のみ許可。
    fn set_member(&mut self, obj: Value, key: Value, value: Value) -> Result<(), String> {
        let name = match &key {
            Value::StrHost(s) => s.clone(),
            Value::Number(n) => crate::gc::number_to_index_key(*n),
            Value::Str(_) => self
                .heap
                .get_str(&key)
                .map(|s| s.to_string())
                .unwrap_or_default(),
            other => return Err(format!("プロパティキーが不正: {other:?}")),
        };
        match obj {
            Value::Obj(i) => {
                let Some(cell) = self.heap.cell_mut_obj(i) else {
                    return Err("オブジェクトでない値への代入".into());
                };
                cell.insert(name, value);
                Ok(())
            }
            Value::Arr(i) => {
                if name == "length" {
                    return Err("配列 length への代入は未対応".into());
                }
                match name.parse::<usize>() {
                    Ok(idx) => {
                        if !self.heap.arr_set(&Value::Arr(i), idx, value) {
                            return Err(format!("添字 {idx} は配列範囲外"));
                        }
                        Ok(())
                    }
                    Err(_) => Err(format!("未対応の配列プロパティ: {name}")),
                }
            }
            other => Err(format!("代入不可: {other:?}")),
        }
    }

    /// for-in で列挙するキー (整数昇順 → 文字列挿入順)。
    fn enum_keys(&self, obj: &Value) -> Result<Vec<String>, String> {
        match obj {
            Value::Obj(_) => {
                let fields = self.heap.get_obj(obj).ok_or("オブジェクトでない値")?;
                Ok(fields.keys().cloned().collect())
            }
            Value::Arr(_) => {
                let n = self.heap.as_array(obj).map(|a| a.len()).unwrap_or(0);
                Ok((0..n).map(|i| i.to_string()).collect())
            }
            Value::Str(_) => {
                let s = self.heap.get_str(obj).unwrap_or("").to_string();
                Ok((0..s.chars().count()).map(|i| i.to_string()).collect())
            }
            other => Err(format!("列挙不可: {other:?}")),
        }
    }

    /// JS の toString 相当の変換 (Host ABI 境界でも使う)。
    fn to_js_string(&self, v: &Value) -> Result<String, String> {
        match v {
            Value::Str(_) => Ok(self.heap.get_str(v).unwrap_or("").to_string()),
            Value::StrHost(s) => Ok(s.clone()),
            Value::Number(n) => Ok(crate::gc::number_to_js_string(*n)),
            Value::Bool(b) => Ok(b.to_string()),
            Value::Null => Ok("null".into()),
            Value::Undefined => Ok("undefined".into()),
            Value::Arr(_) => {
                let items = self.heap.as_array(v).unwrap_or_default();
                let parts: Result<Vec<String>, String> = items
                    .iter()
                    .map(|x| self.to_js_string(x))
                    .collect();
                Ok(parts?.join(","))
            }
            Value::Obj(_) => Ok("[object Object]".into()),
            Value::Func(_) | Value::Builtin(_) | Value::Method(_, _) => Ok("function".into()),
        }
    }

    fn stricteq(&mut self, want_equal: bool) -> Result<(), String> {
        let b = self.stack.pop().ok_or("スタック不足")?;
        let a = self.stack.pop().ok_or("スタック不足")?;
        let same = match (&a, &b) {
            (Value::Number(x), Value::Number(y)) => x == y,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Str(x), Value::Str(y)) => {
                self.heap.get_str(&Value::Str(*x)) == self.heap.get_str(&Value::Str(*y))
            }
            (Value::Undefined, Value::Undefined) | (Value::Null, Value::Null) => true,
            (Value::Obj(x), Value::Obj(y)) | (Value::Arr(x), Value::Arr(y)) => x == y,
            (Value::Func(x), Value::Func(y)) => x == y,
            _ => false,
        };
        self.stack.push(Value::Bool(if want_equal { same } else { !same }));
        Ok(())
    }

    /// Host ABI へ渡す値へ変換する。GC管理下の文字列はプリミティブ (StrHost) へ落とす。
    fn to_host_value(&self, v: &Value) -> Value {
        match v {
            Value::Str(_) => match self.heap.get_str(v) {
                Some(s) => Value::StrHost(s.to_string()),
                None => Value::Undefined,
            },
            other => other.clone(),
        }
    }

    fn do_call(&mut self, callee: Value, args: Vec<Value>) -> Result<(), String> {
        match callee {
            Value::Builtin(b) => {
                let host_args: Vec<Value> = args.iter().map(|v| self.to_host_value(v)).collect();
                let ret = self.host.call(b.module(), b.operation(), &host_args);
                self.stack.push(ret);
                Ok(())
            }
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
                let env = new_env();
                {
                    let mut m = env.borrow_mut();
                    for (p, a) in data.params.iter().zip(args.iter()) {
                        m.insert(p.clone(), a.clone());
                    }
                }
                self.frames.push(Frame {
                    code: data.code.clone(),
                    ip: 0,
                    env,
                    parents: data.env.clone(),
                });
                Ok(())
            }
            Value::Method(b, recv) => {
                let ret = self.call_method(b, *recv, &args)?;
                self.stack.push(ret);
                Ok(())
            }
            other => Err(format!("呼出不可: {other:?}")),
        }
    }

    /// 配列/文字列の組み込みメソッド (レシーバ付き)。
    fn call_method(&mut self, b: Builtin, recv: Value, args: &[Value]) -> Result<Value, String> {
        match b {
            Builtin::ArrayPush => {
                if args.len() != 1 {
                    return Err("push の引数は1個".into());
                }
                self.heap.arr_push(&recv, args[0].clone());
                Ok(Value::Number(
                    self.heap.as_array(&recv).map(|a| a.len()).unwrap_or(0) as f64,
                ))
            }
            Builtin::ArrayPop => {
                let mut items = self.heap.as_array(&recv).unwrap_or_default();
                let v = items.pop().unwrap_or(Value::Undefined);
                self.replace_array(&recv, items)?;
                Ok(v)
            }
            Builtin::ArrayJoin => {
                let sep = match args.first() {
                    Some(Value::StrHost(s)) => s.clone(),
                    Some(Value::Str(_)) => self
                        .heap
                        .get_str(&args[0])
                        .map(|s| s.to_string())
                        .unwrap_or_default(),
                    _ => ",".to_string(),
                };
                let items = self.heap.as_array(&recv).unwrap_or_default();
                let parts: Result<Vec<String>, String> =
                    items.iter().map(|x| self.to_js_string(x)).collect();
                let joined = parts?.join(&sep);
                Ok(Value::StrHost(joined))
            }
            Builtin::StrToUpper | Builtin::StrToLower => {
                let s = self.heap.get_str(&recv).unwrap_or("").to_string();
                let out = if b == Builtin::StrToUpper {
                    s.to_uppercase()
                } else {
                    s.to_lowercase()
                };
                Ok(Value::StrHost(out))
            }
            Builtin::ConsoleLog => {
                let parts: Vec<String> = args.iter().map(display_host_value).collect();
                println!("{}", parts.join(" "));
                Ok(Value::Undefined)
            }
        }
    }

    /// 配列の内容を丸ごと置き換える (pop 用)。
    fn replace_array(&mut self, v: &Value, items: Vec<Value>) -> Result<(), String> {
        if let Value::Arr(i) = v {
            if let Some(cell) = self.heap.cell_mut_arr(*i) {
                *cell = items;
                return Ok(());
            }
        }
        Err("配列の更新に失敗".into())
    }

    /// 変数探索: 現在フレーム → レキシカル親スコープ → グローバル環境。
    fn lookup(&self, name: &str) -> Option<Value> {
        if let Some(f) = self.frames.last() {
            for env in std::iter::once(&f.env).chain(f.parents.iter()) {
                if let Some(v) = env.borrow().get(name) {
                    return Some(v.clone());
                }
            }
        } else if let Some(v) = self.globals.borrow().get(name) {
            return Some(v.clone());
        }
        None
    }

    fn truthy(&self, v: &Value) -> bool {
        match v {
            Value::Undefined | Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0 && !n.is_nan(),
            _ => true,
        }
    }

    fn binop(&mut self, f: impl Fn(f64, f64) -> f64) -> Result<(), String> {
        let b = self.stack.pop().ok_or("スタック不足")?;
        let a = self.stack.pop().ok_or("スタック不足")?;
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => self.stack.push(Value::Number(f(x, y))),
            _ => return Err("数値以外の算術演算".into()),
        }
        Ok(())
    }

    fn cmpop(&mut self, f: impl Fn(f64, f64) -> bool) -> Result<(), String> {
        let b = self.stack.pop().ok_or("スタック不足")?;
        let a = self.stack.pop().ok_or("スタック不足")?;
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => self.stack.push(Value::Bool(f(x, y))),
            _ => return Err("数値以外の比較演算".into()),
        }
        Ok(())
    }

    /// GC: スタック・フレーム環境・グローバル環境をルートに回収する。
    pub fn gc(&mut self) {
        let mut roots: Vec<Value> = self.stack.clone();
        for env in self.frames.iter().flat_map(|f| {
            std::iter::once(&f.env)
                .chain(f.parents.iter())
        }) {
            roots.extend(env.borrow().values().cloned());
        }
        roots.extend(self.globals.borrow().values().cloned());
        for v in roots {
            self.heap.mark_value(&v);
        }
        self.heap.sweep();
    }

    pub fn heap_live(&self) -> usize {
        self.heap.live_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_and_console() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let x = 1 + 2; console.log(x);").unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn undefined_var_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("console.log(y);").is_err());
    }

    #[test]
    fn if_else_branch() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let x = 5; if (x > 3) { console.log(1); } else { console.log(2); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn while_loop_counts() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let i = 0; let s = 0; while (i < 4) { s = s + i; i = i + 1; } console.log(s);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn break_and_continue() {
        let mut vm = Vm::new(RecordHost::new());
        // i=1,3,4,5 を加算し、i=6 で break → 1+3+4+5 = 13
        vm.run_source(
            "let i = 0; let s = 0; while (true) { i = i + 1; if (i > 5) { break; } if (i == 2) { continue; } s = s + i; } console.log(s);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["13"]);
    }

    #[test]
    fn nested_loop_break_only_inner() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let i = 0; while (i < 2) { let j = 0; while (true) { j = j + 1; if (j > 2) { break; } } i = i + 1; } console.log(i);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn function_call_and_return() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function add(a, b) { return a + b; } console.log(add(2, 3));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn recursion_works() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function fact(n) { if (n < 1) { return 1; } return n * fact(n - 1); } console.log(fact(5));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["120"]);
    }

    #[test]
    fn wrong_arity_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm
            .run_source("function add(a, b) { return a + b; } console.log(add(1));")
            .is_err());
    }

    #[test]
    fn logical_short_circuit() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(0 && 1); console.log(2 || 3);").unwrap();
        assert_eq!(vm.host.lines, vec!["0", "2"]);
    }

    #[test]
    fn for_loop_sums() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = 0; for (let i = 0; i < 5; i = i + 1) { s = s + i; } console.log(s);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn for_loop_without_update_infinite_guard() {
        // update 無しの for は条件が偽になるまで回れば終わる (無限ループ regressions)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let i = 0; for (; i < 3;) { i = i + 1; } console.log(i);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn for_in_object_keys() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let o = { a: 1, b: 2 }; let n = 0; for (const k in o) { n = n + 1; } console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn for_in_break() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let o = { a: 1, b: 2, c: 3 }; let n = 0; for (const k in o) { n = n + 1; break; } console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn switch_selects_case() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let x = 2; switch (x) { case 1: console.log(\"one\"); break; case 2: console.log(\"two\"); break; default: console.log(\"other\"); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["two"]);
    }

    #[test]
    fn switch_default_used() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("switch (9) { case 1: console.log(\"one\"); break; default: console.log(\"other\"); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["other"]);
    }

    #[test]
    fn array_literal_and_index() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let a = [1, 2, 3]; console.log(a[0]); console.log(a.length); console.log(a[2]);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "3", "3"]);
    }

    #[test]
    fn array_index_assignment() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let a = [1, 2]; a[1] = 9; console.log(a[1]);").unwrap();
        assert_eq!(vm.host.lines, vec!["9"]);
    }

    #[test]
    fn object_literal_and_member() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let o = { x: 1, y: 2 }; console.log(o.y); o.y = 5; console.log(o.y);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2", "5"]);
    }

    #[test]
    fn array_push_pop_join() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let a = [1]; a.push(2); a.push(3); console.log(a.length); console.log(a.join(\"-\")); console.log(a.pop()); console.log(a.length);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "1-2-3", "3", "2"]);
    }

    #[test]
    fn string_length_and_case() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = \"abc\"; console.log(s.length); console.log(s.toUpperCase());")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "ABC"]);
    }

    #[test]
    fn template_literal_concatenates() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 3; let s = `n=${n} done`; console.log(s);").unwrap();
        assert_eq!(vm.host.lines, vec!["n=3 done"]);
    }

    #[test]
    fn template_with_number_has_no_trailing_dot() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = `${2.50}`; console.log(s);").unwrap();
        assert_eq!(vm.host.lines, vec!["2.5"]);
    }

    #[test]
    fn strict_equality_and_typeof() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(1 === 1); console.log(1 === \"1\"); console.log(typeof 1); console.log(typeof \"a\");",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true", "false", "number", "string"]
        );
    }

    #[test]
    fn unary_not_and_neg() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(!0); console.log(-5);").unwrap();
        assert_eq!(vm.host.lines, vec!["true", "-5"]);
    }

    #[test]
    fn comparison_le_ge() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(2 <= 2); console.log(3 >= 4);").unwrap();
        assert_eq!(vm.host.lines, vec!["true", "false"]);
    }
}
