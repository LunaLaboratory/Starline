import io

# ===== gc.rs: Builtin::GeneratorNext =====
p = "projects/software/bang-runtime/crates/bang-engine/src/gc.rs"
s = io.open(p, encoding="utf-8").read()
old = """    FsReadFile,
    FsWriteFile,
    ProcessExit,
    Eval,
"""
assert s.count(old) == 1, ("gc enum", s.count(old))
s = s.replace(
    old,
    old + "    /// generator の `.next()`。\n    GeneratorNext,\n",
    1,
)
old = '            Builtin::ProcessExit => "process",\n'
assert s.count(old) == 1, ("gc module", s.count(old))
s = s.replace(old, old + '            Builtin::GeneratorNext => "generator",\n', 1)
old = '            Builtin::ProcessExit => "exit",\n'
assert s.count(old) == 1, ("gc op", s.count(old))
s = s.replace(old, old + '            Builtin::GeneratorNext => "next",\n', 1)
io.open(p, "w", encoding="utf-8").write(s)
print("gc GeneratorNext added")

# ===== vm.rs =====
p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) Frame: Clone + gen_id
old = """struct Frame {
    code: Rc<Vec<Op>>,
    ip: usize,
    /// このフレームのローカル環境。
    env: Env,"""
new = """#[derive(Clone)]
struct Frame {
    code: Rc<Vec<Op>>,
    ip: usize,
    /// このフレームのローカル環境。
    env: Env,"""
assert s.count(old) == 1, ("frame derive", s.count(old))
s = s.replace(old, new, 1)

old = """    /// `new` 呼出時の this オブジェクト。Return 時に返す値を決めるのに使う。
    construct_this: Option<Value>,
}"""
new = """    /// `new` 呼出時の this オブジェクト。Return 時に返す値を決めるのに使う。
    construct_this: Option<Value>,
    /// generator 実行中の場合の generator id。Yield/Return の振舞いに使う。
    gen_id: Option<u32>,
}

/// generator の中断状態。`.next()` で再開する。
#[derive(Clone)]
struct GeneratorState {
    /// generator 関数のデータ (初回起動時の引数束縛に使う)。
    func: Rc<FuncData>,
    /// 初回起動前の引数。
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
}"""
assert s.count(old) == 1, ("frame field", s.count(old))
s = s.replace(old, new, 1)

# 2) Vm fields + init + Frame 構築3箇所
old = """    caught_stack: Vec<Value>,
    host: H,
}"""
new = """    caught_stack: Vec<Value>,
    /// generator の中断状態 (generator オブジェクトのヒープ idx → 状態)。
    generators: HashMap<u32, GeneratorState>,
    next_gen_id: u32,
    host: H,
}"""
assert s.count(old) == 1, ("vm fields", s.count(old))
s = s.replace(old, new, 1)

old = """            exception: None,
            caught_stack: Vec::new(),
            host,
        };"""
new = """            exception: None,
            caught_stack: Vec::new(),
            generators: HashMap::new(),
            next_gen_id: 0,
            host,
        };"""
assert s.count(old) == 1, ("vm init", s.count(old))
s = s.replace(old, new, 1)

n = s.count("                    handlers: Vec::new(),\n")
assert n == 3, ("frame ctors", n)
s = s.replace(
    "                    handlers: Vec::new(),\n",
    "                    handlers: Vec::new(),\n                    gen_id: None,\n",
)

old_run = """            parents: vec![self.globals.clone()],
            handlers: Vec::new(),
        });"""
assert s.count(old_run) == 1, ("run frame", s.count(old_run))
s = s.replace(
    old_run,
    """            parents: vec![self.globals.clone()],
            handlers: Vec::new(),
            gen_id: None,
        });""",
    1,
)

io.open(p, "w", encoding="utf-8").write(s)
print("vm structs done")
