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
    JumpIfFalseKeep(usize),
    JumpIfTrueKeep(usize),
    GetProp(String),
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
        Value::Func(_) => "[function]".into(),
        Value::Obj(_) => "[object]".into(),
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
    host: H,
}

impl<H: Host> Vm<H> {
    pub fn new(host: H) -> Self {
        let mut vm = Self {
            heap: Heap::new(),
            globals: new_env(),
            stack: Vec::new(),
            frames: Vec::new(),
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
                    let fields = self
                        .heap
                        .get_obj(&obj)
                        .ok_or("オブジェクトでない値へのプロパティアクセス")?;
                    let v = fields
                        .get(&name)
                        .cloned()
                        .ok_or_else(|| format!("未定義のプロパティ: {name}"))?;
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
            other => Err(format!("呼出不可: {other:?}")),
        }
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
}
