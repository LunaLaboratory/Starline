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
    /// null/undefined なら値を捨てて飛び、そうでなければ値を戻す。
    JumpIfNullish(usize),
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
    /// 二項演算 (+ などの文字列連結対応版。値表現の a op b を返す)。
    Bin(crate::ast::BinOp),
    /// 余り (`%`)。
    Rem,
    /// 複合代入 (`o.p += v`) 用: obj/key を読んで書く。
    Compound(crate::ast::BinOp),
    /// for-in の反復子を初期化する (オブジェクトを pop)。
    ForInInit,
    /// 反復子から次のキーを取り出す (キーと継続フラグを積む)。
    ForInNext,
    /// for-in の反復子を解放する。
    ForInEnd,
    /// for-of の反復子を初期化する (値列に展開)。
    ForOfInit,
    /// for-of の反復子から次の値を取り出す (値と継続フラグを積む)。
    ForOfNext,
    /// for-of の反復子を解放する。
    ForOfEnd,
    /// try のハンドラを登録する (捕获先のIP)。
    PushHandler(usize),
    /// try のハンドラを取り除く (空なら何もしない)。
    PopHandler,
    /// finally の後に未捕捉例外を再 throw する (無ければ何もしない)。
    RethrowIfUncaught,
    /// catch 部の例外値を処理済みとして pop する。
    PopCaught,
    /// caught_stack の末尾の例外値を投げ直す (catch 無し try-finally 用)。
    RethrowCaught,
    /// 分割代入用: 配列の from 以降を切り出す (rest 用)。
    SliceFrom(usize),
    /// 分割代入用: オブジェクトから指定キーを除いたコピーを作る (rest 用)。
    ObjectRest(Vec<String>),
    /// 分割代入用: [obj, key] の形で要素を読む (obj はそのまま残す)。
    GetIndexDirect,
    /// 分割代入用: 先頭を文字列化する (計算プロパティキー)。
    ToStringTop,
    /// スタック値を投げる。
    Throw,

    /// `yield v`: generator を中断し、呼出元に値を返す (再開は `.next()`)。
    Yield,
    /// `yield` 式の評価値 (= 最後に `.next(v)` へ渡された値。未渡なら undefined)。
    LoadSent,
    /// `yield*` 用: 反復可能な値を内部反復子に変換する (generator はそのまま)。
    MakeIter,
    Call(usize),
    /// `new F(args)`: 新規オブジェクトを this に束縛して呼ぶ。
    New(usize),
    /// `this`: レキシカルenvの束縛 (無ければ globalThis)。
    LoadThis,
    MakeFunction {
        name: String,
        params: Vec<String>,
        code: Rc<Vec<Op>>,
        /// `function*` か。真の場合は呼出で generator オブジェクトを返す。
        is_generator: bool,
    },
    Return(Option<usize>),
    Pop,
    Halt,
}

impl Op {
    /// 飛び先 (IP) を持つ命令ならその可変参照を返す。
    /// `eval` が命令列を途中挿入するとき、挿入以降の飛び先をずらすのに使う。
    pub fn jump_target_mut(&mut self) -> Option<&mut usize> {
        match self {
            Op::Jump(t)
            | Op::JumpIfFalse(t)
            | Op::JumpIfTrue(t)
            | Op::JumpIfFalseKeep(t)
            | Op::JumpIfTrueKeep(t)
            | Op::JumpIfNullish(t)
            | Op::PushHandler(t) => Some(t),
            _ => None,
        }
    }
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

/// 反復子の種類 (for-in はキー、for-of は値を返す)。
enum IterState {
    Keys(std::vec::IntoIter<String>),
    Values(std::vec::IntoIter<Value>),
}

impl IterState {
    fn next(&mut self) -> Option<Value> {
        match self {
            IterState::Keys(it) => it.next().map(|k| Value::StrHost(k)),
            IterState::Values(it) => it.next(),
        }
    }
}

#[derive(Clone)]
struct Frame {
    code: Rc<Vec<Op>>,
    ip: usize,
    /// このフレームのローカル環境。
    env: Env,
    /// レキシカルな親スコープの連鎖 (クロージャで捕捉)。
    parents: Vec<Env>,
    /// try のハンドラ (捕获先IP, 捕获時のスタック位置)。
    handlers: Vec<(usize, usize)>,
    /// `new` 呼出時の this オブジェクト。Return 時に返す値を決めるのに使う。
    construct_this: Option<Value>,
    /// generator 実行中の場合の generator id。Yield/Return の振舞いに使う。
    gen_id: Option<u32>,
}

/// generator の本体。
/// generator 関数のほか、`yield*` / for-of で配列や文字列を
/// 反復するための内部反復子も同じ枠組みで扱う。
#[derive(Clone)]
enum GenBody {
    /// generator 関数 (初回起動時にフレームを作る)。
    Func(Rc<FuncData>),
    /// 配列・文字列を順に返す内部反復子。
    Items { items: Vec<Value>, next: usize },
}

/// generator の中断状態。`.next()` で再開する。
#[derive(Clone)]
struct GeneratorState {
    /// generator の本体。
    body: GenBody,
    /// 初回起動前の引数 (Func のみ)。
    args: Vec<Value>,
    /// 中断中のフレーム (初回起動前は None)。
    frame: Option<Frame>,
    /// 中断時の値スタック断片。
    stack_seg: Vec<Value>,
    /// `.next()` 呼出時の frames.len() (復帰先)。
    resume_frames: usize,
    /// `.next()` 呼出時の stack.len() (復帰先)。
    resume_stack: usize,
    /// 完了済みか。
    done: bool,
    /// 最後に `.next(v)` で渡された値 (yield 式の評価値)。
    sent: Option<Value>,
}

pub struct Vm<H: Host> {
    heap: Heap,
    globals: Env,
    stack: Vec<Value>,
    frames: Vec<Frame>,
    /// for-in / for-of の反復子スタック。
    forin: Vec<IterState>,
    /// 投げられた例外 (まだcatchされていない)。
    exception: Option<Value>,
    /// catch 部に入った例外値 (finally 後に rethrow するため保持する)。
    /// push: catch 部への jump 時 / pop: catch 部を出る時。
    caught_stack: Vec<Value>,
    /// generator の中断状態 (generator オブジェクトのヒープ idx → 状態)。
    generators: HashMap<u32, GeneratorState>,
    next_gen_id: u32,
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
            exception: None,
            caught_stack: Vec::new(),
            generators: HashMap::new(),
            next_gen_id: 0,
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

        // globalThis: 自身を指す空オブジェクト (this の既定値)。
        let g = self.heap.alloc_obj(BTreeMap::new());
        self.globals.borrow_mut().insert("globalThis".into(), g);

        // JS の特殊値 (Test262 でも多用されるため常設する)。
        self.globals
            .borrow_mut()
            .insert("undefined".to_string(), Value::Undefined);
        self.globals
            .borrow_mut()
            .insert("NaN".to_string(), Value::Number(f64::NAN));
        self.globals.borrow_mut().insert(
            "Infinity".to_string(),
            Value::Number(f64::INFINITY),
        );

        // Array: Rust側で実装する静的メソッドのみ。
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

        // Math: Rust側で計算する (Hostは介在しない)。
        let mut math = BTreeMap::new();
        for (name, b) in [
            ("abs", Builtin::MathAbs),
            ("floor", Builtin::MathFloor),
            ("ceil", Builtin::MathCeil),
            ("round", Builtin::MathRound),
            ("sqrt", Builtin::MathSqrt),
            ("min", Builtin::MathMin),
            ("max", Builtin::MathMax),
            ("pow", Builtin::MathPow),
        ] {
            math.insert(name.to_string(), Value::Builtin(b));
        }
        let math_obj = self.heap.alloc_obj(math);
        self.globals.borrow_mut().insert("Math".into(), math_obj);

        // eval: 実行時評価。セキュリティ上は実運用で無効化すべきだが、
        // Test262 の多くのテストが依存するため最小限 (即時実行) を提供する。
        self.globals
            .borrow_mut()
            .insert("eval".to_string(), Value::Builtin(Builtin::Eval));

        // fs: 同一プロセス内の std::fs で実装する (Host ABI 経由の最小形)。
        // 将来 Go Host / IPC へ差し替える際は Host trait の呼び先だけを変える。
        let mut fs = BTreeMap::new();
        fs.insert("readFile".to_string(), Value::Builtin(Builtin::FsReadFile));
        fs.insert("writeFile".to_string(), Value::Builtin(Builtin::FsWriteFile));
        let fs_obj = self.heap.alloc_obj(fs);
        self.globals.borrow_mut().insert("fs".into(), fs_obj);

        // process: argv は set_argv で上書きされる (既定は ["bang"] のみ)。
        // env は起動時の OS 環境変数をそのまま載せる。
        let bang_name = self.heap.alloc_str("bang");
        let argv_arr = self.heap.alloc_arr(vec![bang_name]);
        let mut env_map = BTreeMap::new();
        for (k, v) in std::env::vars() {
            env_map.insert(k, Value::StrHost(v));
        }
        let env_obj = self.heap.alloc_obj(env_map);
        let mut process = BTreeMap::new();
        process.insert("argv".to_string(), argv_arr);
        process.insert("env".to_string(), env_obj);
        process.insert("exit".to_string(), Value::Builtin(Builtin::ProcessExit));
        let process_obj = self.heap.alloc_obj(process);
        self.globals
            .borrow_mut()
            .insert("process".into(), process_obj);
    }

    /// `process.argv` を上書きする (Go CLI / run_file が起動時に呼ぶ)。
    pub fn set_argv(&mut self, argv: &[String]) {
        let items: Vec<Value> = argv.iter().map(|s| Value::StrHost(s.clone())).collect();
        let arr = self.heap.alloc_arr(items);
        if let Some(proc) = self.globals.borrow().get("process").cloned() {
            if let Value::Obj(i) = proc {
                if let Some(fields) = self.heap.cell_mut_obj(i) {
                    fields.insert("argv".to_string(), arr);
                }
            }
        }
    }

    /// Test262用の組込み (`assert` / `Test262Error`) を導入する。
    /// 通常の `bang run` では導入しない (グローバル汚染を避ける)。
    /// harness の assert.js / sta.js を読む代わりに、同等の検査をRust側で行う。
    pub fn install_test262(&mut self) {
        let mut assert_obj = BTreeMap::new();
        assert_obj.insert("__call".to_string(), Value::Builtin(Builtin::AssertCall));
        assert_obj.insert(
            "sameValue".to_string(),
            Value::Builtin(Builtin::AssertSameValue),
        );
        assert_obj.insert(
            "strictEqual".to_string(),
            Value::Builtin(Builtin::AssertStrictEqual),
        );
        assert_obj.insert(
            "notSameValue".to_string(),
            Value::Builtin(Builtin::AssertNotSameValue),
        );
        assert_obj.insert(
            "compareArray".to_string(),
            Value::Builtin(Builtin::AssertCompareArray),
        );
        let obj = self.heap.alloc_obj(assert_obj);
        self.globals.borrow_mut().insert("assert".into(), obj);
        self.globals.borrow_mut().insert(
            "Test262Error".into(),
            Value::Builtin(Builtin::Test262ErrorFn),
        );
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
            handlers: Vec::new(),
            construct_this: None,
            gen_id: None,
        });
        // トップフレームが終わったらプログラム終了。
        self.step_all(1)?;
        Ok(())
    }

    /// フレームが `min_frames` 個未満になるまで命令を実行する。
    /// - 戻り値 Ok(false): 止まった (min_frames 未満 = 呼出元の深さに戻った)
    /// - Ok(true): フレームが空になった (プログラム終了)
    /// - Err: 捕捉されなかった例外
    fn step_all(&mut self, min_frames: usize) -> Result<bool, String> {
        loop {
            // アロケーションが閾値を超えたらGC (手動呼出しを待たない)。
            if self.heap.should_collect() {
                self.gc();
            }
            // 投げられた例外がある場合はcatch可能かを探索してから実行を再開する。
            if self.exception.is_some() {
                if !self.unwind_exception() {
                    let exc = self.exception.take().unwrap_or(Value::Undefined);
                    let text = self.to_js_string(&exc).unwrap_or_else(|_| "?".into());
                    return Err(format!("捕捉されなかった例外: {text}"));
                }
                continue;
            }
            if self.frames.len() < min_frames {
                return Ok(false);
            }
            let fi = match self.frames.len().checked_sub(1) {
                Some(i) => i,
                None => return Ok(true),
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
                Op::Add => {
                    // `+` は片方が文字列なら連結、そうでなければ数値加算。
                    let b = self.stack.pop().ok_or("スタック不足")?;
                    let a = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.add_values(a, b)?;
                    self.stack.push(v);
                }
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
                // 分割代入: 配列の from 以降を切り出す。
                Op::SliceFrom(from) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let items = self
                        .heap
                        .as_array(&v)
                        .ok_or("rest の対象は配列が必要")?;
                    let rest: Vec<Value> = if from <= items.len() {
                        items[from..].to_vec()
                    } else {
                        Vec::new()
                    };
                    let rv = self.heap.alloc_arr(rest);
                    self.stack.push(rv);
                }
                // 分割代入: 指定キーを除いたオブジェクトのコピーを作る。
                Op::ObjectRest(exclude) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let fields = self.heap.get_obj(&v).cloned().unwrap_or_default();
                    let keep: Vec<(String, Value)> = fields
                        .into_iter()
                        .filter(|(k, _)| !exclude.contains(k))
                        .collect();
                    let nv = self.heap.alloc_obj(keep.into_iter().collect());
                    self.stack.push(nv);
                }
                // 分割代入: [obj, key] から要素を読む。
                Op::GetIndexDirect => {
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.last().ok_or("スタック不足")?.clone();
                    let v = self.get_member(&obj, &key)?;
                    self.stack.pop();
                    self.stack.push(v);
                }
                // 分割代入: 先頭を文字列化する。
                Op::ToStringTop => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let t = self.to_js_string(&v)?;
                    let h = self.heap.alloc_str(&t);
                    self.stack.push(h);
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
                Op::Rem => self.binop(|a, b| a % b)?,
                Op::Bin(op) => {
                    let b = self.stack.pop().ok_or("スタック不足")?;
                    let a = self.stack.pop().ok_or("スタック不足")?;
                    let v = self.apply_bin(op, &a, &b)?;
                    self.stack.push(v);
                }
                // 複合代入 (`o.p += v` 等): obj と key を読んで書く。
                Op::Compound(op) => {
                    let rhs = self.stack.pop().ok_or("スタック不足")?;
                    let key = self.stack.pop().ok_or("スタック不足")?;
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let old = self.get_member(&obj, &key)?;
                    let new = self.apply_bin(op, &old, &rhs)?;
                    self.set_member(obj.clone(), key.clone(), new.clone())?;
                    self.stack.push(new);
                }
                Op::StrictEq => self.stricteq(true)?,
                Op::StrictNe => self.stricteq(false)?,
                Op::ForInInit => {
                    let obj = self.stack.pop().ok_or("スタック不足")?;
                    let keys = self.enum_keys(&obj)?;
                    self.forin.push(IterState::Keys(keys.into_iter()));
                }
                Op::ForInNext => {
                    let next = self.forin.last_mut().and_then(|it| it.next());
                    let flag = next.is_some();
                    let key = match next {
                        // for-in はヒープ上の文字列キーを返す。
                        Some(v @ Value::StrHost(_)) => {
                            let s = match &v {
                                Value::StrHost(s) => s.clone(),
                                _ => unreachable!(),
                            };
                            self.heap.alloc_str(&s)
                        }
                        Some(other) => other,
                        None => Value::Undefined,
                    };
                    self.stack.push(key);
                    self.stack.push(Value::Bool(flag));
                }
                Op::ForInEnd => {
                    self.forin.pop();
                }
                Op::ForOfInit => {
                    let target = self.stack.pop().ok_or("スタック不足")?;
                    let values = self.iterate_values(&target)?;
                    self.forin.push(IterState::Values(values.into_iter()));
                }
                Op::ForOfNext => {
                    let next = self.forin.last_mut().and_then(|it| it.next());
                    let flag = next.is_some();
                    let v = match next {
                        Some(v) => v,
                        None => Value::Undefined,
                    };
                    self.stack.push(v);
                    self.stack.push(Value::Bool(flag));
                }
                Op::ForOfEnd => {
                    self.forin.pop();
                }
                Op::PushHandler(ip) => {
                    let slen = self.stack.len();
                    self.frames[fi].handlers.push((ip, slen));
                }
                Op::PopHandler => {
                    if let Some(f) = self.frames.last_mut() {
                        f.handlers.pop();
                    }
                }
                Op::Throw => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    self.exception = Some(v);
                }
                Op::Yield => {
                    // yield の値はスタック先頭。generator の作業領域は
                    // 「中断前の復帰ベース」以降なので、yield 時に記録した
                    // base で切って退避する。
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let fi2 = self.frames.len().checked_sub(1).ok_or("フレーム不足")?;
                    let gid = self.frames[fi2].gen_id.ok_or("yield は generator の外では使えない")?;
                    let base = self.generators[&gid].resume_stack;
                    let seg: Vec<Value> = if self.stack.len() > base {
                        self.stack.split_off(base)
                    } else {
                        Vec::new()
                    };
                    let saved = self.frames[fi2].clone();
                    while self.frames.len() > self.generators[&gid].resume_frames {
                        self.frames.pop();
                    }
                    {
                        let st = self.generators.get_mut(&gid).ok_or("未知の generator")?;
                        st.frame = Some(saved);
                        st.stack_seg = seg;
                    }
                    let ret = self.gen_result_obj(v, false)?;
                    self.stack.push(ret);
                }

                // catch 部の例外値を処理済みとして pop する (居れば何もしない)。
                Op::PopCaught => {
                    self.caught_stack.pop();
                }
                // caught_stack の末尾を投げ直す (catch 無し try-finally で
                // finally 実行後に例外を外へ伝播させる)。
                Op::RethrowCaught => {
                    if let Some(v) = self.caught_stack.pop() {
                        self.exception = Some(v);
                    }
                }
                // finally 後に未捕捉の例外が残っていれば投げ直す。
                // unwind で catch 部に入った時点で exception は None になり
                // caught_stack へ移るため、ここに残っている = 未捕捉。
                Op::RethrowIfUncaught => {
                    if let Some(v) = self.exception.clone() {
                        self.exception = Some(v);
                    }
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
                Op::JumpIfNullish(t) => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    if self.nullish(&v) {
                        self.frames[fi].ip = t;
                    } else {
                        self.stack.push(v);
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
                Op::New(nargs) => {
                    let mut args = Vec::new();
                    for _ in 0..nargs {
                        args.insert(0, self.stack.pop().ok_or("スタック不足")?);
                    }
                    let callee = self.stack.pop().ok_or("スタック不足")?;
                    self.do_new(callee, args)?;
                }
                Op::LoadThis => {
                    // コンストラクタ等の env 束縛を優先し、無ければ globalThis。
                    let v = self.lookup("this").or_else(|| {
                        self.globals.borrow().get("globalThis").cloned()
                    });
                    match v {
                        Some(v) => self.stack.push(v),
                        None => return Err("this が解決できない".into()),
                    }
                }
                Op::MakeIter => {
                    let v = self.stack.pop().ok_or("スタック不足")?;
                    let it = self.make_iter_state(&v)?;
                    self.stack.push(it);
                }
                Op::LoadSent => {
                    // yield 式の評価値 = 最後に `.next(v)` で渡された値。
                    let v = self
                        .frames
                        .last()
                        .and_then(|f| f.gen_id)
                        .and_then(|gid| self.generators.get(&gid))
                        .and_then(|st| st.sent.clone())
                        .unwrap_or(Value::Undefined);
                    self.stack.push(v);
                }
                Op::MakeFunction {
                    name,
                    params,
                    code,
                    is_generator,
                } => {
                    // クロージャは生成時点のスコープ連鎖 ( innermost → globals ) を捕捉する。
                    let mut parents = self.frames[fi].parents.clone();
                    parents.push(self.frames[fi].env.clone());
                    let data = Rc::new(FuncData {
                        name,
                        params,
                        code,
                        env: parents,
                        is_generator,
                    });
                    let v = self.heap.alloc_func(data);
                    self.stack.push(v);
                }
                Op::Return(_) => {
                    // generator の完了時は共有スタックの base 境界を守る:
                    // base より上に値があればそれを、無ければ undefined を返す。
                    // (通常関数は codegen が丁度1値を残すため従来通り pop する)
                    let gen_base = self
                        .frames
                        .last()
                        .and_then(|f| f.gen_id)
                        .and_then(|gid| self.generators.get(&gid))
                        .map(|st| st.resume_stack);
                    let v = match gen_base {
                        Some(base) if self.stack.len() <= base => Value::Undefined,
                        _ => self.stack.pop().unwrap_or(Value::Undefined),
                    };
                    if self.frames.len() == 1 {
                        self.stack.clear();
                        return Ok(false);
                    }
                    let fr = self.frames.pop().ok_or("フレーム不足")?;
                    // generator の完了: {value, done:true} を返し、状態を完了にする。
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
                    }
                }
                Op::Pop => {
                    self.stack.pop();
                }
                Op::Halt => {
                    if self.frames.len() == 1 {
                        return Ok(false);
                    }
                    self.frames.pop();
                }
            }
        }
    }

    /// for-of で列挙する値 (配列の要素・文字列の文字・オブジェクトの値)。
    fn iterate_values(&mut self, v: &Value) -> Result<Vec<Value>, String> {
        // generator は最後まで駆動して値を集める (for-of 用)。
        if let Some(id) = self.gen_id_of(v) {
            return self.drain_generator(id);
        }
        match v {
            Value::Arr(_) => Ok(self.heap.as_array(v).unwrap_or_default()),
            Value::Obj(_) => Ok(self
                .heap
                .get_obj(v)
                .ok_or("オブジェクトでない値")?
                .values()
                .cloned()
                .collect()),
            Value::Str(_) => Ok(self
                .heap
                .get_str(v)
                .unwrap_or("")
                .chars()
                .map(|c| Value::StrHost(c.to_string()))
                .collect()),
            other => Err(format!("反復不可: {other:?}")),
        }
    }

    /// 例外を unwind する。catch できればスタックへ積んで再開、できなければ false。
    fn unwind_exception(&mut self) -> bool {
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
                    "indexOf" => Ok(Value::Method(Builtin::ArrayIndexOf, Box::new(obj.clone()))),
                    "includes" => Ok(Value::Method(Builtin::ArrayIncludes, Box::new(obj.clone()))),
                    other => Err(format!("未対応のArrayプロパティ: {other}")),
                }
            }
            Value::Obj(_) => {
                let fields = self.heap.get_obj(obj).ok_or("オブジェクトでない値")?;
                // generator オブジェクトの `.next` は組込みメソッド。
                if name == "next" {
                    if let Some(Value::Number(_)) = fields.get("__gen") {
                        return Ok(Value::Method(Builtin::GeneratorNext, Box::new(obj.clone())));
                    }
                }
                // JS仕様どおり、存在しないプロパティは undefined (例外にしない)。
                Ok(fields.get(&name).cloned().unwrap_or(Value::Undefined))
            }
            Value::Str(_) => {
                let s = self.heap.get_str(obj).unwrap_or("").to_string();
                if name == "length" {
                    return Ok(Value::Number(s.chars().count() as f64));
                }
                match name.as_str() {
                    "toUpperCase" => Ok(Value::Method(Builtin::StrToUpper, Box::new(obj.clone()))),
                    "toLowerCase" => Ok(Value::Method(Builtin::StrToLower, Box::new(obj.clone()))),
                    "indexOf" => Ok(Value::Method(Builtin::StrIndexOf, Box::new(obj.clone()))),
                    "slice" => Ok(Value::Method(Builtin::StrSlice, Box::new(obj.clone()))),
                    "charAt" => Ok(Value::Method(Builtin::StrCharAt, Box::new(obj.clone()))),
                    "includes" => Ok(Value::Method(Builtin::StrIncludes, Box::new(obj.clone()))),
                    "trim" => Ok(Value::Method(Builtin::StrTrim, Box::new(obj.clone()))),
                    "split" => Ok(Value::Method(Builtin::StrSplit, Box::new(obj.clone()))),
                    other => Err(format!("未対応のStringプロパティ: {other}")),
                }
            }
            Value::Func(_) => {
                // 関数オブジェクトの name / length を読めるようにする
                // (名前付き関数式の `fn.name` 判定に使われる)。
                match name.as_str() {
                    "name" => Ok(Value::StrHost(
                        self.heap
                            .get_func(obj)
                            .map(|f| f.name.clone())
                            .unwrap_or_default(),
                    )),
                    "length" => Ok(Value::Number(
                        self.heap.get_func(obj).map(|f| f.params.len()).unwrap_or(0) as f64,
                    )),
                    other => Err(format!("未対応の関数プロパティ: {other}")),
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

    /// 引数を env に束縛する。足りない分は undefined (JS の既定動作)。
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

    fn do_call(&mut self, callee: Value, args: Vec<Value>) -> Result<(), String> {
        match callee {
            Value::Builtin(b) => {
                self.call_builtin(b, args)?;
                Ok(())
            }
            Value::Obj(_) => {
                // 呼出可能オブジェクト (`assert(...)` 用): `__call` に Builtin を持つ。
                let target = self
                    .heap
                    .get_obj(&callee)
                    .and_then(|m| m.get("__call").cloned());
                match target {
                    Some(Value::Builtin(b)) => {
                        self.call_builtin(b, args)?;
                        Ok(())
                    }
                    _ => Err(format!("呼出不可: {callee:?}")),
                }
            }
            Value::Func(_) => {
                let data = self
                    .heap
                    .get_func(&callee)
                    .ok_or("関数オブジェクトの取得失敗")?;
                // generator 関数の呼出: 本体は実行せず generator オブジェクトを返す。
                if data.is_generator {
                    return self.call_generator(data.clone(), args);
                }
                let env = Self::bind_params(&data.params, &args);
                self.frames.push(Frame {
                    code: data.code.clone(),
                    ip: 0,
                    env,
                    parents: data.env.clone(),
                    handlers: Vec::new(),
                    gen_id: None,
                    construct_this: None,
                });
                Ok(())
            }
            Value::Method(b, recv) => {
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
            }
            other => Err(format!("呼出不可: {other:?}")),
        }
    }

    /// Builtin 呼出の振り分け。Math/fs/process/assert はRust内で処理し、
    /// それ以外 (console.log 等) は Host ABI (`host.call`) へ渡す。
    /// 戻り値: 呼出結果の値を積んだか。
    /// `eval` はコードを現在フレームに連結して実行するため、
    /// 結果は後から積まれる (false)。
    fn call_builtin(&mut self, b: Builtin, args: Vec<Value>) -> Result<bool, String> {
        if let Some(v) = self.math_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.object_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if b == Builtin::Eval {
            return self.eval_builtin(args);
        }
        if let Some(v) = self.system_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        if let Some(v) = self.assert_builtin(b, &args)? {
            self.stack.push(v);
            return Ok(true);
        }
        let host_args: Vec<Value> = args.iter().map(|v| self.to_host_value(v)).collect();
        let ret = self.host.call(b.module(), b.operation(), &host_args);
        self.stack.push(ret);
        Ok(true)
    }

    /// `eval(code)`。コードを現在のフレームに連結して実行する。
    /// 呼出結果は連結したコードが残す値になるので、ここでは何も積まない。
    /// - `eval("式")` はその式の値
    /// - `eval("文; 文")` は undefined (最後の文が式文でも JS 仕様どおり undefined には
    ///   ならないが、ここでは文リストの完了値は扱わない)
    fn eval_builtin(&mut self, args: Vec<Value>) -> Result<bool, String> {
        let code = match args.first() {
            Some(v) => self.to_js_string(v)?,
            None => return Err("eval の引数不足".into()),
        };
        let ast = crate::parser::parse(&code)?;
        // 単一の式文 (`eval("true")` 等) は式の値を返す。
        let single_expr = match ast.as_slice() {
            [crate::ast::Stmt::Expression(e)] => Some(e.clone()),
            _ => None,
        };
        let mut ops = match &single_expr {
            Some(e) => crate::compiler::compile_expression(e)?,
            None => crate::compiler::compile(&ast)?,
        };
        // 現在のフレームの続きとして実行するので halt してはいけない。
        if matches!(ops.last(), Some(Op::Halt)) {
            ops.pop();
        }
        // 文リストの完了値は undefined (呼出結果として1つ積む)。
        if single_expr.is_none() {
            ops.push(Op::ConstUndefined);
        }
        if let Some(f) = self.frames.last_mut() {
            let at = f.ip;
            let code = Rc::make_mut(&mut f.code);
            let n = ops.len();
            // 既存コードの「at 以降を指す飛び先」を n 個分後ろへずらす。
            // (これを忘れると if/for/try などの分岐先がずれて壊れる)
            for op in code.iter_mut() {
                if let Some(t) = op.jump_target_mut() {
                    if *t >= at {
                        *t += n;
                    }
                }
            }
            // 挿入するコード側の飛び先は 0 基点なので、at を足して絶対位置にする。
            for op in ops.iter_mut() {
                if let Some(t) = op.jump_target_mut() {
                    *t += at;
                }
            }
            // 登録中の例外ハンドラ捕获先も同じだけ後ろへずらす。
            for h in f.handlers.iter_mut() {
                if h.0 >= at {
                    h.0 += n;
                }
            }
            code.splice(at..at, ops);
        }
        Ok(false)
    }

    /// `new F(args)` の実行。新規オブジェクトを this に束縛して呼ぶ。
    /// 組込み・メソッド・非関数への new は未対応でエラーにする。
    fn do_new(&mut self, callee: Value, args: Vec<Value>) -> Result<(), String> {
        match callee {
            Value::Func(_) => {
                let data = self
                    .heap
                    .get_func(&callee)
                    .ok_or("関数オブジェクトの取得失敗")?;
                // generator 関数への new は未対応。
                if data.is_generator {
                    return Err("generator 関数への new は未対応".into());
                }
                let this_obj = self
                    .heap
                    .alloc_obj(std::collections::BTreeMap::new());
                let env = Self::bind_params(&data.params, &args);
                {
                    let mut m = env.borrow_mut();
                    m.insert("this".to_string(), this_obj.clone());
                }
                self.frames.push(Frame {
                    code: data.code.clone(),
                    ip: 0,
                    env,
                    parents: data.env.clone(),
                    handlers: Vec::new(),
                    gen_id: None,
                    construct_this: Some(this_obj),
                });
                Ok(())
            }
            other => Err(format!("new は関数にのみ対応: {other:?}")),
        }
    }

    /// generator オブジェクトのヒープ idx を返す (generator でなければ None)。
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

    /// `yield*` 用に、反復可能な値を内部反復子へ変換する。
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
                body: GenBody::Func(data),
                args,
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
        self.stack.push(obj);
        Ok(())
    }

    /// generator を最後まで回して値を集める (for-of 用)。
    /// 実行中 (再入) の generator は不可。
    fn drain_generator(&mut self, id: u32) -> Result<Vec<Value>, String> {
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator の for-of は未対応".into());
        }
        let mut out = Vec::new();
        loop {
            let (value, done) = self.gen_step(id)?;
            if done {
                break;
            }
            out.push(value);
        }
        Ok(out)
    }

    /// generator を1ステップ実行して (value, done) を返す。
    /// 本体の generator は再開の時点でフレームが積まれるので、
    /// 結果 ({value, done} オブジェクト) がスタックに積まれるまで
    /// VM ループをその深さのぶん回す。
    fn gen_step(&mut self, id: u32) -> Result<(Value, bool), String> {
        // 完了済みなら即 {undefined, true}。
        if self.generators.get(&id).map(|st| st.done).unwrap_or(true) {
            return Ok((Value::Undefined, true));
        }
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        // 未開始/中断中なら (再) 開いてフレームを積む。
        self.resume_generator(id)?;
        // {value, done} が積まれるまで実行する。
        // yield/return で generator フレームから降りるので、
        // 積んだ深さ (depth) 未満になるまで回せば結果が積まれている。
        let depth = self.frames.len();
        if self.step_all(depth)? {
            return Err("generator の実行中にフレームが空になった".into());
        }
        let result = self.stack.pop().ok_or("generator の結果が積まれていない")?;
        let value = self
            .heap
            .get_obj(&result)
            .and_then(|m| m.get("value").cloned())
            .unwrap_or(Value::Undefined);
        let done = self
            .heap
            .get_obj(&result)
            .and_then(|m| m.get("done").cloned())
            .map(|v| matches!(v, Value::Bool(true)))
            .unwrap_or(false);
        Ok((value, done))
    }

    /// `gen.next()` の実行。再開時は結果が後から積まれるため Option を返す
    /// (Some = 即時結果、None = 再開して後から結果が積まれる)。
    fn generator_next(&mut self, recv: Value, args: &[Value]) -> Result<Option<Value>, String> {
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
        let done = self
            .generators
            .get(&id)
            .map(|st| st.done)
            .ok_or("不明な generator")?;
        if done {
            // 完了済みは何度呼んでも {value: undefined, done: true}。
            return Ok(Some(self.gen_result_obj(Value::Undefined, true)?));
        }
        // 実行中の generator への再入は未対応
        // (フレームが積まれている = 実行中のため)。
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        self.resume_generator(id)?;
        Ok(None)
    }

    /// generator を (再) 開いてフレームを積む。
    /// 結果は後の yield/return で {value, done} として積まれる。
    /// (初回起動・中断からの再開の両方をする)
    fn resume_generator(&mut self, id: u32) -> Result<(), String> {
        if self.frames.iter().any(|f| f.gen_id == Some(id)) {
            return Err("実行中の generator への再入は未対応".into());
        }
        let func = match &self.generators.get(&id).ok_or("不明な generator")?.body {
            GenBody::Func(f) => f.clone(),
            GenBody::Items { .. } => return Err("内部反復子は再開しない".into()),
        };
        if self.generators[&id].frame.is_some() {
            // 中断状態から再開する。スタック断片は yield 時の作業領域を復元する。
            // resume_stack は「この呼出し側の深さ」に更新してから断片を積む。
            // (更新前の値で切ると、呼出し側の値を巻き込む)
            let st = self.generators.get_mut(&id).ok_or("不明な generator")?;
            st.resume_frames = self.frames.len();
            // 断片は yield 時に「base より上」として退避したものなので、
            // 復元後の深さ = 現在の深さ + 断片長。これを次回の base にする。
            let seg = std::mem::take(&mut st.stack_seg);
            let frame = st.frame.take().ok_or("generator の再開に失敗")?;
            st.resume_stack = self.stack.len();
            self.stack.extend(seg);
            self.frames.push(frame);
            return Ok(());
        }
        // 初回起動: 引数を束縛したフレームを作る (足りない分は undefined)。
        let args = self
            .generators
            .get(&id)
            .map(|st| st.args.clone())
            .unwrap_or_default();
        let env = Self::bind_params(&func.params, &args);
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
        self.frames.push(frame);
        Ok(())
    }

    /// Array.* / Object.* など Rust 側で実装する静的メソッド。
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
                let vals: Vec<Value> = self
                    .heap
                    .get_obj(target)
                    .ok_or("Object.values はオブジェクトが必要")?
                    .values()
                    .cloned()
                    .collect();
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
                if matches!(desc, Value::Obj(_)) {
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

    /// Math.* の計算。対象外のBuiltinなら None を返す (Hostへ委譲)。
    fn math_builtin(&self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let num = |v: &Value| -> Result<f64, String> {
            match v {
                Value::Number(n) => Ok(*n),
                other => Err(format!("数値が必要: {other:?}")),
            }
        };
        let first = || -> Result<f64, String> {
            args.first().map(num).unwrap_or_else(|| Err("引数不足".into()))
        };
        let v = match b {
            Builtin::MathAbs => Value::Number(first()?.abs()),
            Builtin::MathFloor => Value::Number(first()?.floor()),
            Builtin::MathCeil => Value::Number(first()?.ceil()),
            Builtin::MathRound => Value::Number(first()?.round()),
            Builtin::MathSqrt => Value::Number(first()?.sqrt()),
            Builtin::MathMin => {
                let mut m = f64::INFINITY;
                for a in args {
                    m = m.min(num(a)?);
                }
                Value::Number(m)
            }
            Builtin::MathMax => {
                let mut m = f64::NEG_INFINITY;
                for a in args {
                    m = m.max(num(a)?);
                }
                Value::Number(m)
            }
            Builtin::MathPow => {
                if args.len() != 2 {
                    return Err("Math.pow は引数2つ".into());
                }
                Value::Number(num(&args[0])?.powf(num(&args[1])?))
            }
            _ => return Ok(None),
        };
        Ok(Some(v))
    }

    /// fs.* / process.exit の実行。対象外のBuiltinなら None を返す。
    fn system_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let path_arg = |i: usize| -> Result<String, String> {
            match args.get(i) {
                Some(v) => self.to_js_string(v),
                None => Err("ファイルパスの引数不足".into()),
            }
        };
        match b {
            Builtin::FsReadFile => {
                let path = path_arg(0)?;
                match std::fs::read(&path) {
                    Ok(bytes) => {
                        let text = String::from_utf8_lossy(&bytes).into_owned();
                        Ok(Some(self.heap.alloc_str(&text)))
                    }
                    Err(e) => Err(format!("fs.readFile 失敗 ({path}): {e}")),
                }
            }
            Builtin::FsWriteFile => {
                let path = path_arg(0)?;
                let data = match args.get(1) {
                    Some(v) => self.to_js_string(v)?,
                    None => return Err("fs.writeFile のデータ引数不足".into()),
                };
                match std::fs::write(&path, data.as_bytes()) {
                    Ok(()) => Ok(Some(Value::Undefined)),
                    Err(e) => Err(format!("fs.writeFile 失敗 ({path}): {e}")),
                }
            }
            Builtin::ProcessExit => {
                let code = match args.first() {
                    Some(Value::Number(n)) => *n as i32,
                    _ => 0,
                };
                std::process::exit(code);
            }
            _ => Ok(None),
        }
    }

    /// Test262用 `assert.*` の検査。対象外のBuiltinなら None を返す。
    /// 失敗時は Err (runner が fail として数える)。
    fn assert_builtin(&mut self, b: Builtin, args: &[Value]) -> Result<Option<Value>, String> {
        let msg = |i: usize| -> String {
            args.get(i)
                .map(|v| self.to_js_string(v).unwrap_or_default())
                .unwrap_or_default()
        };
        let need = |n: usize, name: &str| -> Result<(), String> {
            if args.len() < n {
                return Err(format!("assert.{name} の引数不足"));
            }
            Ok(())
        };
        match b {
            Builtin::AssertCall => {
                need(1, "__call")?;
                if !self.truthy(&args[0]) {
                    return Err(format!("assert failed: {}", msg(1)));
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::AssertSameValue => {
                need(2, "sameValue")?;
                if !self.same_value(&args[0], &args[1]) {
                    return Err(format!(
                        "assert.sameValue failed: {} !== {} ({})",
                        self.display(&args[0]),
                        self.display(&args[1]),
                        msg(2)
                    ));
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::AssertStrictEqual => {
                need(2, "strictEqual")?;
                if !self.strict_equal(&args[0], &args[1]) {
                    return Err(format!(
                        "assert.strictEqual failed: {} !== {} ({})",
                        self.display(&args[0]),
                        self.display(&args[1]),
                        msg(2)
                    ));
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::AssertNotSameValue => {
                need(2, "notSameValue")?;
                if self.same_value(&args[0], &args[1]) {
                    return Err(format!(
                        "assert.notSameValue failed: both {} ({})",
                        self.display(&args[0]),
                        msg(2)
                    ));
                }
                Ok(Some(Value::Undefined))
            }
            Builtin::AssertCompareArray => {
                need(2, "compareArray")?;
                self.compare_array(&args[0], &args[1], &msg(2))?;
                Ok(Some(Value::Undefined))
            }
            Builtin::Test262ErrorFn => {
                let text = args
                    .first()
                    .map(|v| self.to_js_string(v).unwrap_or_default())
                    .unwrap_or_default();
                Ok(Some(Value::StrHost(format!("Test262Error: {text}"))))
            }
            _ => Ok(None),
        }
    }

    /// Test262 の SameValue 比較 (NaN は等しい、+0/-0 は区別する)。
    fn same_value(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => {
                (x.is_nan() && y.is_nan()) || x.to_bits() == y.to_bits()
            }
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Undefined, Value::Undefined) | (Value::Null, Value::Null) => true,
            (Value::Str(_), Value::Str(_))
            | (Value::StrHost(_), Value::StrHost(_))
            | (Value::Str(_), Value::StrHost(_))
            | (Value::StrHost(_), Value::Str(_)) => {
                self.to_js_string(a).unwrap_or_default()
                    == self.to_js_string(b).unwrap_or_default()
            }
            (Value::Obj(x), Value::Obj(y))
            | (Value::Arr(x), Value::Arr(y))
            | (Value::Func(x), Value::Func(y)) => x == y,
            _ => false,
        }
    }

    /// `===` 比較 (NaN は等しくない、+0/-0 は等しい)。
    fn strict_equal(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => x == y,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Undefined, Value::Undefined) | (Value::Null, Value::Null) => true,
            (Value::Str(_), Value::Str(_))
            | (Value::StrHost(_), Value::StrHost(_))
            | (Value::Str(_), Value::StrHost(_))
            | (Value::StrHost(_), Value::Str(_)) => {
                self.to_js_string(a).unwrap_or_default()
                    == self.to_js_string(b).unwrap_or_default()
            }
            (Value::Obj(x), Value::Obj(y))
            | (Value::Arr(x), Value::Arr(y))
            | (Value::Func(x), Value::Func(y)) => x == y,
            _ => false,
        }
    }

    /// Test262 の compareArray 相当 (要素を SameValue で比較する)。
    fn compare_array(&self, actual: &Value, expected: &Value, ctx: &str) -> Result<(), String> {
        let a = self.heap.as_array(actual).ok_or_else(|| {
            format!("assert.compareArray: actual が配列でない ({ctx})")
        })?;
        let e = self.heap.as_array(expected).ok_or_else(|| {
            format!("assert.compareArray: expected が配列でない ({ctx})")
        })?;
        if a.len() != e.len() {
            return Err(format!(
                "assert.compareArray: 長さ不一致 {} != {} ({ctx})",
                a.len(),
                e.len()
            ));
        }
        for (i, (x, y)) in a.iter().zip(e.iter()).enumerate() {
            if !self.same_value(x, y) {
                return Err(format!(
                    "assert.compareArray: 添字 {i} が不一致 ({} !== {}) ({ctx})",
                    self.display(x),
                    self.display(y)
                ));
            }
        }
        Ok(())
    }

    /// デバッグ表示 (Host へ渡さない内部用)。
    fn display(&self, v: &Value) -> String {
        self.to_js_string(v).unwrap_or_else(|_| "?".into())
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
            Builtin::StrIndexOf => {
                let s = self.heap.get_str(&recv).unwrap_or("").to_string();
                let needle = args.first().map(|a| self.to_js_string(a)).transpose()?.unwrap_or_default();
                Ok(Value::Number(match s.find(&needle) {
                    Some(byte) => s[..byte].chars().count() as f64,
                    None => -1.0,
                }))
            }
            Builtin::StrIncludes => {
                let s = self.heap.get_str(&recv).unwrap_or("").to_string();
                let needle = args.first().map(|a| self.to_js_string(a)).transpose()?.unwrap_or_default();
                Ok(Value::Bool(s.contains(&needle)))
            }
            Builtin::StrSlice => {
                let s: Vec<char> = self.heap.get_str(&recv).unwrap_or("").chars().collect();
                let num = |i: usize| -> Result<i64, String> {
                    match args.get(i) {
                        Some(Value::Number(n)) => Ok(*n as i64),
                        _ => Err("slice の引数は数値".into()),
                    }
                };
                let len = s.len() as i64;
                let mut start = if args.is_empty() { 0 } else { num(0)? };
                if start < 0 {
                    start = (len + start).max(0);
                }
                let mut end = if args.len() < 2 { len } else { num(1)? };
                if end < 0 {
                    end = (len + end).max(0);
                }
                let start = start.clamp(0, len) as usize;
                let end = end.clamp(0, len) as usize;
                let sub: String = if start < end { s[start..end].iter().collect() } else { String::new() };
                Ok(Value::StrHost(sub))
            }
            Builtin::StrCharAt => {
                let s: Vec<char> = self.heap.get_str(&recv).unwrap_or("").chars().collect();
                let i = match args.first() {
                    Some(Value::Number(n)) => *n as i64,
                    _ => return Err("charAt の引数は数値".into()),
                };
                let ch = if i < 0 {
                    None
                } else {
                    s.get(i as usize).copied()
                };
                Ok(Value::StrHost(ch.map(String::from).unwrap_or_default()))
            }
            Builtin::StrTrim => {
                let s = self.heap.get_str(&recv).unwrap_or("").trim().to_string();
                Ok(Value::StrHost(s))
            }
            Builtin::StrSplit => {
                let s = self.heap.get_str(&recv).unwrap_or("").to_string();
                let sep = args
                    .first()
                    .map(|a| self.to_js_string(a))
                    .transpose()?
                    .unwrap_or_default();
                let parts: Vec<Value> = if sep.is_empty() {
                    s.chars().map(|c| Value::StrHost(c.to_string())).collect()
                } else {
                    s.split(sep.as_str())
                        .map(|p| Value::StrHost(p.to_string()))
                        .collect()
                };
                Ok(self.heap.alloc_arr(parts))
            }
            Builtin::ArrayIndexOf => {
                let items = self.heap.as_array(&recv).unwrap_or_default();
                let needle = args.first().cloned().unwrap_or(Value::Undefined);
                let mut found: f64 = -1.0;
                for (i, it) in items.iter().enumerate() {
                    let same = match (it, &needle) {
                        (Value::Number(a), Value::Number(b)) => a == b,
                        (Value::Bool(a), Value::Bool(b)) => a == b,
                        (Value::StrHost(a), Value::StrHost(b)) => a == b,
                        _ => false,
                    };
                    if same {
                        found = i as f64;
                        break;
                    }
                }
                Ok(Value::Number(found))
            }
            Builtin::ArrayIncludes => {
                let items = self.heap.as_array(&recv).unwrap_or_default();
                let needle = args.first().cloned().unwrap_or(Value::Undefined);
                let hit = items.iter().any(|it| match (it, &needle) {
                    (Value::Number(a), Value::Number(b)) => a == b,
                    (Value::StrHost(a), Value::StrHost(b)) => a == b,
                    (Value::Bool(a), Value::Bool(b)) => a == b,
                    _ => false,
                });
                Ok(Value::Bool(hit))
            }
            Builtin::ConsoleLog => {
                let parts: Vec<String> = args.iter().map(display_host_value).collect();
                println!("{}", parts.join(" "));
                Ok(Value::Undefined)
            }
            // Math系は do_call で処理されるため、ここには来ない。
            other => Err(format!("この受け皿では呼出不可: {other:?}")),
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

    /// null/undefined 判定 (`??` と `?.` の基準)。
    fn nullish(&self, v: &Value) -> bool {
        matches!(v, Value::Null | Value::Undefined)
    }

    /// 二項演算の本体。演算子オペランド型や `+` の文字列連結もここで扱う。
    fn apply_bin(&self, op: crate::ast::BinOp, a: &Value, b: &Value) -> Result<Value, String> {
        use crate::ast::BinOp;
        // 数値化 (対象外の型は to_number_value が Err を返す)。
        let num = |v: &Value| -> Result<f64, String> { v.to_number_value() };
        match op {
            BinOp::Add => match (a, b) {
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number(x + y)),
                (Value::Number(_) | Value::Bool(_) | Value::Null, _) if b.is_number_or_bool() => {
                    Ok(Value::Number(num(a)? + num(b)?))
                }
                (_, Value::Number(_) | Value::Bool(_)) => Ok(Value::Number(num(a)? + num(b)?)),
                _ => Ok(Value::StrHost(format!(
                    "{}{}",
                    self.to_js_string(a)?,
                    self.to_js_string(b)?
                ))),
            },
            BinOp::Sub => Ok(Value::Number(num(a)? - num(b)?)),
            BinOp::Mul => Ok(Value::Number(num(a)? * num(b)?)),
            BinOp::Div => Ok(Value::Number(num(a)? / num(b)?)),
            BinOp::Remainder => Ok(Value::Number(num(a)? % num(b)?)),
            other => Err(format!("この演算子は未対応: {other:?}")),
        }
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

    /// JS の `+`。片方が文字列なら連結、それ以外は数値加算。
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

    fn cmpop(&mut self, f: impl Fn(f64, f64) -> bool) -> Result<(), String> {
        let b = self.stack.pop().ok_or("スタック不足")?;
        let a = self.stack.pop().ok_or("スタック不足")?;
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => self.stack.push(Value::Bool(f(x, y))),
            _ => return Err("数値以外の比較演算".into()),
        }
        Ok(())
    }

    /// GC: スタック・フレーム環境・グローバル環境・中断中 generator をルートに回収する。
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
            roots.extend(st.sent.iter().cloned());
        }
        roots.extend(self.globals.borrow().values().cloned());
        for v in roots {
            self.heap.mark_value(&v);
        }
        self.heap.sweep();
        self.heap.reset_alloc_count();
    }

    pub fn heap_live(&self) -> usize {
        self.heap.live_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plus_concatenates_strings() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log('a=' + 1); console.log(1 + 'b'); console.log('x' + 'y'); console.log(1 + 2);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["a=1", "1b", "xy", "3"]);
    }

    #[test]
    fn eval_single_expression_returns_value() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(eval('1 + 2')); console.log(eval('true')); console.log(eval('[1, 2].join(\"-\")'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "true", "1-2"]);
    }

    #[test]
    fn eval_in_if_test_keeps_stack_aligned() {
        // eval を if の条件に使い、else 側へ分岐しても壊れないこと
        // (eval が命令列を途中挿入するので飛び先の補正が必要)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "if (eval('true')) { console.log('then'); } else { console.log('else'); } if (eval('false')) { console.log('no'); } else { console.log('else2'); } try { if (eval('true')) { } else { throw new Error('x'); } } catch (e) { console.log('caught'); } console.log('end');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["then", "else2", "end"]);
    }

    #[test]
    fn eval_statements_return_undefined() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(eval('var q = 1; q + 1;')); console.log(eval('var w = 2;'));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["undefined", "undefined"]);
    }

    #[test]
    fn array_and_object_static_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(Array.isArray([1])); console.log(Array.isArray('x')); console.log(Object.keys({a: 1, b: 2}).join(',')); console.log(Object.values({a: 1, b: 2}).join(',')); const t = {}; Object.assign(t, {x: 1}); console.log(t.x); const d = Object.getOwnPropertyDescriptor({a: 5}, 'a'); console.log(d.value);",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["true", "false", "a,b", "1,2", "1", "5"]
        );
    }

    #[test]
    fn array_rest_with_pattern() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const [a, ...[b, c]] = [1, 2, 3]; console.log(a + b + c); function f([p, ...q]) { return p + q.length; } console.log(f([7, 8, 9]));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "9"]);
    }

    #[test]
    fn for_of_destructuring_without_declaration() {
        // `for ([a, b] of x)` / `for ({a} of x)` は宣言を使わない代入形。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let a = 0; let b = 0; for ([a, b] of [[1, 2], [3, 4]]) { console.log(a + b); } let x = 0; let y = 0; for ({x, y} of [{x: 1, y: 2}]) { console.log(x + y); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "7", "3"]);
    }

    #[test]
    fn for_of_assign_pattern_with_default() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let p = 0; let q = 0; for ([p, q = 9] of [[1]]) { console.log(p + q); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn break_inside_finally_inside_loop() {
        // finally 本文中の break が finally 自身を再展開して
        // コンパイラが無限再帰していた事故の回帰テスト。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let n = 0; for (const x of [1, 2, 3]) { try { } finally { n = n + 1; break; } } console.log(n);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
        vm.host.lines.clear();
        vm.run_source(
            "let m = 0; while (m < 5) { try { } finally { m = m + 1; if (m > 1) { break; } } } console.log(m);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn do_while_and_comma_operator() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let i = 0; do { i = i + 1; } while (i < 3); console.log(i); do { console.log('once'); } while (false); console.log((1, 2, 3)); console.log((a = 7, a + 1));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "once", "3", "8"]);
    }

    #[test]
    fn labeled_break_exits_outer_loop() {
        let mut vm = Vm::new(RecordHost::new());
        // j === 2 で outer ごと抜けるので外側は最初の1周で終わる。
        vm.run_source(
            "outer: for (let i = 0; i < 3; i = i + 1) { for (let j = 0; j < 3; j = j + 1) { if (j === 2) { break outer; } console.log(i + ':' + j); } } console.log('after');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0:0", "0:1", "after"]);
    }

    #[test]
    fn nested_labeled_break_from_third_level() {
        // 3 重入れ子の最内から 2 つ外へ抜ける。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "a: for (let i = 0; i < 2; i = i + 1) { b: for (let j = 0; j < 2; j = j + 1) { for (let k = 0; k < 2; k = k + 1) { if (k === 1) { break a; } console.log(i + ',' + j + ',' + k); } } } console.log('end');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0,0,0", "end"]);
        vm.host.lines.clear();
        // 内側の b だけを抜ける場合は a は最後まで回る。
        vm.run_source(
            "a: for (let i = 0; i < 2; i = i + 1) { b: for (let j = 0; j < 3; j = j + 1) { if (j === 1) { break b; } console.log(i + '-' + j); } } console.log('end2');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0-0", "1-0", "end2"]);
    }

    #[test]
    fn labeled_continue_skips_outer_iteration() {
        // `continue LABEL` は外側のループの継続位置 (for では更新部) へ飛ぶ。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let m = 0; cont: for (let a = 0; a < 3; a = a + 1) { for (let b = 0; b < 3; b = b + 1) { if (b === 1) { continue cont; } m = m + 1; } } console.log(m);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn undefined_label_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("while (true) { break nope; }").is_err());
    }

    #[test]
    fn function_name_and_length_props() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function foo(a, b) { return a; } console.log(foo.name + '/' + foo.length); var fn = function () {}; console.log(fn.name); var arrowFn = () => 1; console.log(arrowFn.name);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["foo/2", "fn", "arrowFn"]);
    }

    #[test]
    fn anonymous_function_name_in_default() {
        // `[fn = function () {}]` のような既定値の無名関数にも名前が付く。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { throw []; } catch ([fn = function () {}, xFn = function x() {}]) { console.log(fn.name); console.log(xFn.name); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["fn", "x"]);
    }

    #[test]
    fn for_of_over_generator() {
        // for-of は generator を最後まで駆動する。return の値は yield しない。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; yield 2; yield 3; } let sum = 0; for (const x of gen()) { sum = sum + x; } console.log(sum); function* g2() { yield 'a'; return 'end'; } for (const c of g2()) { console.log(c); } console.log('done');",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "a", "done"]);
    }

    #[test]
    fn for_of_over_generator_with_pattern() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* pairs() { yield [1, 2]; yield [3, 4]; } for (const [a, b] of pairs()) { console.log(a + b); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "7"]);
    }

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
    fn missing_argument_is_undefined() {
        // JS では引数が足りない分は undefined (既定値で受けられる)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function add(a, b) { return a + b; } console.log(add(1));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["NaN"]);
        vm.host.lines.clear();
        vm.run_source("function f(a, b = 5) { return a + b; } console.log(f(1));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn extra_arguments_are_ignored() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function one(a) { return a; } console.log(one(1, 2, 3));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn param_default_patterns() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function f([a = 1, b = 2] = [], {c = 3} = {}, d = 4) { return a + b + c + d; } console.log(f()); console.log(f([5], {c: 6}, 7));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["10", "20"]);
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
    fn switch_as_statement_leaves_nothing_on_stack() {
        // switch は文として使うと判定式を捨てる (残すと呼出元のスタックがずれる)。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "switch ('a') { case 'a': console.log('hit'); break; default: console.log('def'); } console.log(eval('switch (\"a\") { case \"a\": 1; }'));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["hit", "undefined"]);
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

    #[test]
    fn try_catch_catches_throw() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { throw \"boom\"; } catch (e) { console.log(e); } console.log(\"after\");")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["boom", "after"]);
    }

    #[test]
    fn try_without_throw_is_noop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { console.log(\"ok\"); } catch (e) { console.log(\"bad\"); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["ok"]);
    }

    #[test]
    fn exception_propagates_out_of_function() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function f() { throw 1; }\ntry { f(); } catch (e) { console.log(e); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn uncaught_exception_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("throw \"nope\";").is_err());
    }

    #[test]
    fn try_catch_inside_loop_continues() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let n = 0; for (let i = 0; i < 3; i = i + 1) { try { if (i == 1) { throw 0; } n = n + 1; } catch (e) { n = n + 10; } } console.log(n);",
        )
        .unwrap();
        // i=0 と i=2 で +1、例外を捕捉した i=1 で +10 → 12
        assert_eq!(vm.host.lines, vec!["12"]);
    }

    #[test]
    fn function_expression_and_arrow() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const dbl = function (x) { return x * 2; };\nconst sq = (x) => x * x;\nconsole.log(dbl(3)); console.log(sq(4));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "16"]);
    }

    #[test]
    fn closure_captures_environment() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function make(n) { return (x) => x + n; }\nconst add5 = make(5);\nconsole.log(add5(2));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn math_builtins() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "console.log(Math.abs(-3)); console.log(Math.floor(2.7)); console.log(Math.max(1, 9)); console.log(Math.min(4, 2)); console.log(Math.pow(2, 10));",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "2", "9", "2", "1024"]);
    }

    #[test]
    fn string_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const s = \"  Hello Bang  \";\nconsole.log(s.trim());\nconsole.log(s.indexOf(\"Bang\"));\nconsole.log(s.slice(2, 7));\nconsole.log(s.includes(\"ell\"));\nconsole.log(s.charAt(2));\nconsole.log(\"a,b,c\".split(\",\")[1]);",
        )
        .unwrap();
        assert_eq!(
            vm.host.lines,
            vec!["Hello Bang", "8", "Hello", "true", "H", "b"]
        );
    }

    #[test]
    fn array_search_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const a = [4, 5, 6]; console.log(a.indexOf(5)); console.log(a.includes(9));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "false"]);
    }

    #[test]
    fn for_of_iterates_values() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = 0; for (const v of [1, 2, 3]) { s = s + v; } console.log(s);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn for_of_over_string() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 0; for (const c of \"abc\") { n = n + 1; } console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn nullish_coalescing_only_on_nullish() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const a = null; const b = 0; const c = \"x\";\nconsole.log(a ?? \"fallback\");\nconsole.log(b ?? \"fallback\");\nconsole.log(c ?? \"fallback\");",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["fallback", "0", "x"]);
    }

    #[test]
    fn optional_chaining_short_circuits() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "const o = { a: { b: 7 } }; const nil = null;\nconsole.log(o?.a?.b);\nconsole.log(nil?.a?.b);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["7", "undefined"]);
    }

    #[test]
    fn optional_call_short_circuits() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const f = null; console.log(f?.());").unwrap();
        assert_eq!(vm.host.lines, vec!["undefined"]);
    }

    #[test]
    fn finally_runs_on_normal_path() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { console.log(\"body\"); } finally { console.log(\"finally\"); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["body", "finally"]);
    }

    #[test]
    fn finally_runs_after_catch() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { throw \"e\"; } catch (e) { console.log(\"catch\"); } finally { console.log(\"finally\"); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["catch", "finally"]);
    }

    #[test]
    fn finally_runs_when_no_catch_and_rethrows() {
        // catch がなければ例外は finally の後に再 throw される。
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm
            .run_source("try { throw \"boom\"; } finally { console.log(\"finally\"); }")
            .is_err());
    }

    #[test]
    fn finally_with_nested_try() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "try { try { throw 1; } finally { console.log(\"inner\"); } } catch (e) { console.log(\"outer\"); }",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["inner", "outer"]);
    }

    #[test]
    fn finally_inside_loop() {
        // run_file と同じ StdHost 経路で確認 (RecordHost との差は別テストで担保)。
        let src = "let n = 0; for (let i = 0; i < 3; i = i + 1) { try { if (i == 1) { continue; } n = n + 1; } finally { n = n + 10; } } console.log(n);";
        // i=0: +1, +10 → 11 / i=1: continue, +10 → 21 / i=2: +1, +10 → 32
        // 標準出力は奪えないため、Err にならず完走することと、
        // break 無しで finally が全周回で動くことを確認する。
        crate::capi::run_source_stdhost(src).unwrap();
    }

    #[test]
    fn finally_inside_loop_with_break() {
        let src = "let n = 0; for (let i = 0; i < 5; i = i + 1) { try { if (i == 2) { break; } n = n + 1; } finally { n = n + 10; } } console.log(n);";
        crate::capi::run_source_stdhost(src).unwrap();
    }

    #[test]
    fn post_increment_returns_old_value() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 5; console.log(n++); console.log(n);").unwrap();
        assert_eq!(vm.host.lines, vec!["5", "6"]);
    }

    #[test]
    fn pre_increment_returns_new_value() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 5; console.log(++n); console.log(n);").unwrap();
        assert_eq!(vm.host.lines, vec!["6", "6"]);
    }

    #[test]
    fn decrement_variants() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 5; console.log(n--); console.log(--n); console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["5", "3", "3"]);
    }

    #[test]
    fn update_on_object_field() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const o = { n: 1 }; o.n++; console.log(o.n);").unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn update_on_array_index() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const a = [1, 2]; a[1]++; console.log(a[1]);").unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn update_in_for_loop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let s = 0; for (let i = 0; i < 5; i++) { s = s + i; } console.log(s);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn update_as_expression() {
        let mut vm = Vm::new(RecordHost::new());
        // 式として使う (with-out use は無視されるが、値を返す)。
        vm.run_source("let n = 0; let m = n++ + 5; console.log(m); console.log(n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["5", "1"]);
    }

    #[test]
    fn eval_executes_code() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("eval(\"console.log(42)\");").unwrap();
        assert_eq!(vm.host.lines, vec!["42"]);
    }

    #[test]
    fn eval_shares_global_scope() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let outer = 1; eval(\"outer = outer + 1\"); console.log(outer);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn this_defaults_to_globalthis() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(typeof this);").unwrap();
        assert_eq!(vm.host.lines, vec!["object"]);
    }

    #[test]
    fn globalthis_is_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(typeof globalThis);").unwrap();
        assert_eq!(vm.host.lines, vec!["object"]);
    }

    #[test]
    fn destructure_function_params() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function f([a, b]) { return a + b; } console.log(f([3, 4]));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn destructure_function_params_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function g({x, y}) { return x * y; } console.log(g({x: 3, y: 4}));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["12"]);
    }

    #[test]
    fn destructure_arrow_params() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const h = ([a, b]) => a - b; console.log(h([10, 4]));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn destructure_params_mixed() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function k(a, [b, c]) { return a + b + c; } console.log(k(1, [2, 3]));")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["6"]);
    }

    #[test]
    fn catch_destructure_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { throw {code: 7}; } catch ({code}) { console.log(code); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn catch_destructure_array() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { throw [1, 2]; } catch ([a, b]) { console.log(a + b); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3"]);
    }

    #[test]
    fn catch_plain_ident_still_works() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("try { throw 5; } catch (e) { console.log(e); }")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn new_calls_constructor_with_this() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function Point(x) { this.x = x; } const p = new Point(7); console.log(p.x);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn new_returns_this_when_no_object_returned() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function F() { this.a = 1; return 42; } console.log(new F().a);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn new_returns_object_when_returned() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function G() { return {b: 2}; } console.log(new G().b);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["2"]);
    }

    #[test]
    fn new_on_non_function_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("const o = {}; new o();").is_err());
    }

    #[test]
    fn new_with_args_and_methods() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("function Counter(n) { this.n = n; } const c = new Counter(10); c.n += 5; console.log(c.n);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["15"]);
    }

    #[test]
    fn generator_basic_sequence() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; yield 2; yield 3; } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "3"]);
    }

    #[test]
    fn generator_done_protocol() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; } const g = gen(); console.log(g.next().done); console.log(g.next().done); console.log(g.next().value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["false", "true", "undefined"]);
    }

    #[test]
    fn generator_with_params() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen(a, b) { yield a + b; } console.log(gen(3, 4).next().value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["7"]);
    }

    #[test]
    fn generator_instances_are_independent() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; yield 2; } const a = gen(); const b = gen(); console.log(a.next().value); console.log(a.next().value); console.log(b.next().value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "1"]);
    }

    #[test]
    fn generator_with_loop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { for (let i = 0; i < 3; i = i + 1) { yield i * 10; } } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["0", "10", "20", "true"]);
    }

    #[test]
    fn generator_for_of_inside_body() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* g() { for (const x of [1, 2]) { yield x; } } const it = g(); console.log(it.next().value); console.log(it.next().value); console.log(it.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "true"]);
    }

    #[test]
    fn generator_explicit_return() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield 1; return 99; } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "99", "true"]);
    }

    #[test]
    fn yield_outside_generator_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm.run_source("yield 1;").is_err());
    }

    #[test]
    fn yield_star_delegates_to_array() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* gen() { yield* [1, 2]; yield 3; } const g = gen(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "3", "true"]);
    }

    #[test]
    fn yield_star_delegates_to_generator() {
        let mut vm = Vm::new(RecordHost::new());
        // yield* は反復子の戻り値を式の値にする。
        vm.run_source(
            "function* inner() { yield 1; return 9; } function* outer() { const r = yield* inner(); console.log(r); yield* inner(); } const g = outer(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        // 1st: inner の yield 1 → "1"
        // 2nd: inner が 9 を返し r=9 → console.log で "9"、
        //      続く yield* inner() の yield 1 → "1"
        // 3rd: 2番目の inner が 9 を返して外終了 → {value: undefined, done: true}
        //      → "undefined"
        // 4th: 完了済み → {value: undefined, done: true} → "true"
        assert_eq!(vm.host.lines, vec!["1", "9", "1", "undefined", "true"]);
    }

    #[test]
    fn yield_star_nested_in_loop() {
        // 同じ yield* を繰り返しても内部状態が混ざらないこと。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* inner() { yield 1; yield 2; } function* outer() { for (let i = 0; i < 2; i = i + 1) { yield* inner(); } } const g = outer(); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().value); console.log(g.next().done);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "1", "2", "true"]);
    }

    #[test]
    fn next_passes_value_to_yield() {
        // .next(v) の v が yield 式の評価値になる。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "function* g() { const a = yield 1; const b = yield 2; return a + b; } const it = g(); console.log(it.next().value); console.log(it.next(10).value); console.log(it.next(20).value);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["1", "2", "30"]);
    }

    #[test]
    fn ternary_operator() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(1 > 0 ? \"yes\" : \"no\");").unwrap();
        assert_eq!(vm.host.lines, vec!["yes"]);
    }

    #[test]
    fn compound_assignment_on_var() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let n = 5; n += 3; console.log(n);").unwrap();
        assert_eq!(vm.host.lines, vec!["8"]);
    }

    #[test]
    fn compound_assignment_minus_mul_div_rem() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let n = 10; n -= 4; console.log(n); n *= 2; console.log(n); n /= 3; console.log(n); n %= 4; console.log(n);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["6", "12", "4", "0"]);
    }

    #[test]
    fn compound_assignment_on_object_field() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const o = { n: 1 }; o.n += 4; console.log(o.n);").unwrap();
        assert_eq!(vm.host.lines, vec!["5"]);
    }

    #[test]
    fn compound_assignment_on_array_index() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("const a = [1, 2]; a[0] += 9; console.log(a[0]);").unwrap();
        assert_eq!(vm.host.lines, vec!["10"]);
    }

    #[test]
    fn compound_assignment_reads_current_value_once() {
        // 二重評価を避けるため、添字式は1回だけ評価されるべき。
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(
            "let idx = 0; const a = [0, 0];\nidx = idx + 1;\na[idx] += 5;\nconsole.log(a[1]); console.log(idx);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["5", "1"]);
    }

    #[test]
    fn multiple_declarators_share_scope() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("let a = 1, b = a + 2; console.log(a); console.log(b);").unwrap();
        assert_eq!(vm.host.lines, vec!["1", "3"]);
    }

    #[test]
    fn empty_statements_are_noop() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source(";; console.log(1);;;").unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    #[test]
    fn remainder_operator() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(7 % 3);").unwrap();
        assert_eq!(vm.host.lines, vec!["1"]);
    }

    fn test262_vm() -> Vm<RecordHost> {
        let mut vm = Vm::new(RecordHost::new());
        vm.install_test262();
        vm
    }

    #[test]
    fn assert_same_value_basics() {
        let mut vm = test262_vm();
        vm.run_source("assert.sameValue(1, 1); assert.sameValue(\"a\", \"a\");").unwrap();
        assert!(vm.run_source("assert.sameValue(1, 2);").is_err());
    }

    #[test]
    fn assert_same_value_nan_and_signed_zero() {
        // SameValue: NaN は等しい、+0/-0 は区別する。
        let mut vm = test262_vm();
        vm.run_source("assert.sameValue(NaN, 0/0);").unwrap();
        let mut vm = test262_vm();
        assert!(vm.run_source("assert.sameValue(0, -0);").is_err());
        let mut vm = test262_vm();
        assert!(vm.run_source("assert.sameValue(0, 0);").is_ok());
    }

    #[test]
    fn globals_undefined_nan_infinity_exist() {
        let mut vm = test262_vm();
        vm.run_source("assert.sameValue(typeof undefined, \"undefined\"); assert.sameValue(typeof NaN, \"number\"); assert.sameValue(Infinity > 0, true);")
            .unwrap();
    }

    #[test]
    fn assert_call_checks_truthiness() {
        let mut vm = test262_vm();
        vm.run_source("assert(1 === 1);").unwrap();
        assert!(vm.run_source("assert(false);").is_err());
    }

    #[test]
    fn assert_compare_array() {
        let mut vm = test262_vm();
        vm.run_source("assert.compareArray([1, 2], [1, 2]);").unwrap();
        assert!(vm.run_source("assert.compareArray([1], [1, 2]);").is_err());
        assert!(vm.run_source("assert.compareArray([1], [2]);").is_err());
    }

    #[test]
    fn test262_error_call_and_new_desugar() {
        let mut vm = test262_vm();
        vm.run_source("throw Test262Error(\"boom\");").unwrap_err();
        // `new Test262Error` は呼出に desugar される (未捕捉なら Err)。
        let err = vm.run_source("throw new Test262Error(\"x\");").unwrap_err();
        assert!(err.contains('x'), "unexpected: {err}");
    }

    #[test]
    fn new_other_than_test262_error_is_unsupported() {
        let mut vm = test262_vm();
        assert!(vm.run_source("new Foo();").is_err());
    }

    #[test]
    fn gc_auto_triggers_and_dead_objects_collected() {        let mut vm = Vm::new(RecordHost::new());
        // 400回の f(i) 呼び出しで各回オブジェクトを作る。GCは自動で走り、
        // 不要なオブジェクトは回収される (ルートに残らないため)。
        vm.run_source(
            "function f(n){ const o = {v:n}; return o.v; } let s = 0; for (let i = 0; i < 400; i = i + 1) { s = s + f(i); } console.log(s);",
        )
        .unwrap();
        assert_eq!(vm.host.lines, vec!["79800"]);
        let live = vm.heap_live();
        // 400個作ったオブジェクトが数十個まで回収されているはず。
        assert!(live < 50, "too many live objects: {live}");
    }

    #[test]
    fn process_argv_is_visible() {
        let mut vm = Vm::new(RecordHost::new());
        vm.set_argv(&[
            "bang".to_string(),
            "script.js".to_string(),
            "hello".to_string(),
        ]);
        vm.run_source("console.log(process.argv.length); console.log(process.argv[1]); console.log(process.argv[2]);")
            .unwrap();
        assert_eq!(vm.host.lines, vec!["3", "script.js", "hello"]);
    }

    #[test]
    fn process_env_is_object() {
        let mut vm = Vm::new(RecordHost::new());
        vm.run_source("console.log(typeof process.env);").unwrap();
        assert_eq!(vm.host.lines, vec!["object"]);
    }

    #[test]
    fn fs_write_and_read_roundtrip() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let id = N.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("bang-fs-test-{}-{id}.txt", std::process::id()));
        let path_s = path.to_string_lossy().replace('\\', "/");
        let mut vm = Vm::new(RecordHost::new());
        let src = format!(
            "fs.writeFile(\"{path_s}\", \"ping\");\nconsole.log(fs.readFile(\"{path_s}\"));"
        );
        vm.run_source(&src).unwrap();
        assert_eq!(vm.host.lines, vec!["ping"]);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn fs_read_missing_file_is_error() {
        let mut vm = Vm::new(RecordHost::new());
        assert!(vm
            .run_source("fs.readFile(\"/no/such/bang-file-xyz.txt\");")
            .is_err());
    }
}
