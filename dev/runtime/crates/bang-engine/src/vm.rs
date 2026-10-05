//! 値スタック VM。Host ABI の最小実装として Host トレイト経由で外部呼出を行う。

use std::collections::BTreeMap;
use std::collections::HashMap;

use crate::gc::{Builtin, Heap, Value};
use crate::parser;

#[derive(Debug)]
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
    GetProp(String),
    Call(usize),
    Pop,
    Halt,
}

/// Bang の Host ABI: Rust側からは host.call(module, operation, arguments) の抽象で扱う。
pub trait Host {
    fn call(&mut self, module: &str, operation: &str, args: &[Value]) -> Value;
}

/// 標準の Host: console.log を標準出力へ。
pub struct StdHost;

impl Host for StdHost {
    fn call(&mut self, module: &str, operation: &str, args: &[Value]) -> Value {
        match (module, operation) {
            ("console", "log") => {
                let parts: Vec<String> = args
                    .iter()
                    .map(|v| match v {
                        Value::Number(n) => n.to_string(),
                        Value::Bool(b) => b.to_string(),
                        Value::Null => "null".into(),
                        Value::Undefined => "undefined".into(),
                        Value::Builtin(_) => "[builtin]".into(),
                        _ => "[object]".into(),
                    })
                    .collect();
                println!("{}", parts.join(" "));
                Value::Undefined
            }
            _ => Value::Undefined,
        }
    }
}

pub struct Vm<H: Host> {
    heap: Heap,
    env: HashMap<String, Value>,
    stack: Vec<Value>,
    host: H,
}

impl<H: Host> Vm<H> {
    pub fn new(host: H) -> Self {
        let mut vm = Self {
            heap: Heap::new(),
            env: HashMap::new(),
            stack: Vec::new(),
            host,
        };
        vm.install_builtins();
        vm
    }

    fn install_builtins(&mut self) {
        let mut console = BTreeMap::new();
        console.insert("log".to_string(), Value::Builtin(Builtin::ConsoleLog));
        let obj = self.heap.alloc_obj(console);
        self.env.insert("console".to_string(), obj);
    }

    pub fn run_source(&mut self, source: &str) -> Result<(), String> {
        let ast = parser::parse(source)?;
        let ops = crate::compiler::compile(&ast)?;
        self.run(&ops)
    }

    pub fn run(&mut self, ops: &[Op]) -> Result<(), String> {
        let mut ip = 0usize;
        while ip < ops.len() {
            match &ops[ip] {
                Op::ConstNumber(n) => self.stack.push(Value::Number(*n)),
                Op::ConstString(s) => {
                    let v = self.heap.alloc_str(s);
                    self.stack.push(v);
                }
                Op::ConstBool(b) => self.stack.push(Value::Bool(*b)),
                Op::ConstNull => self.stack.push(Value::Null),
                Op::ConstUndefined => self.stack.push(Value::Undefined),
                Op::LoadVar(name) => {
                    let v = self
                        .env
                        .get(name)
                        .cloned()
                        .ok_or_else(|| format!("未定義の変数: {name}"))?;
                    self.stack.push(v);
                }
                Op::StoreVar(name) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.env.insert(name.clone(), v);
                }
                Op::Add => self.binop(|a, b| a + b)?,
                Op::Sub => self.binop(|a, b| a - b)?,
                Op::Mul => self.binop(|a, b| a * b)?,
                Op::Div => self.binop(|a, b| a / b)?,
                Op::Eq => self.cmpop(|a, b| a == b)?,
                Op::Ne => self.cmpop(|a, b| a != b)?,
                Op::GetProp(name) => {
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let fields = self
                        .heap
                        .get_obj(&obj)
                        .ok_or("オブジェクトでない値へのプロパティアクセス")?;
                    let v = fields
                        .get(name)
                        .cloned()
                        .ok_or_else(|| format!("未定義のプロパティ: {name}"))?;
                    self.stack.push(v);
                }
                Op::Call(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..*nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    let ret = match callee {
                        Value::Builtin(Builtin::ConsoleLog) => {
                            self.host.call("console", "log", &args)
                        }
                        other => return Err(format!("呼出不可: {other:?}")),
                    };
                    self.stack.push(ret);
                }
                Op::Pop => {
                    self.stack.pop();
                }
                Op::Halt => return Ok(()),
            }
            ip += 1;
        }
        Ok(())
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

    /// GC: スタックとグローバル環境をルートに回収する。
    pub fn gc(&mut self) {
        for v in self.stack.clone() {
            self.heap.mark_value(&v);
        }
        for v in self.env.values().cloned().collect::<Vec<_>>() {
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
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone)]
    struct RecHost(Rc<RefCell<Vec<Vec<String>>>>);

    impl Host for RecHost {
        fn call(&mut self, module: &str, operation: &str, args: &[Value]) -> Value {
            self.0.borrow_mut().push(
                args.iter()
                    .map(|v| match v {
                        Value::Number(n) => n.to_string(),
                        Value::Bool(b) => b.to_string(),
                        _ => String::new(),
                    })
                    .collect(),
            );
            let _ = (module, operation);
            Value::Undefined
        }
    }

    #[test]
    fn run_arithmetic_and_console() {
        let rec = Rc::new(RefCell::new(Vec::new()));
        let mut vm = Vm::new(RecHost(rec.clone()));
        vm.run_source("let x = 1 + 2; console.log(x);").unwrap();
        assert_eq!(rec.borrow()[0], vec!["3".to_string()]);
    }

    #[test]
    fn undefined_var_is_error() {
        let mut vm = Vm::new(StdHost);
        assert!(vm.run_source("console.log(y);").is_err());
    }
}
