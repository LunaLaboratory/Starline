import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

def rep(old, new, tag):
    global s
    if new in s:
        print(tag, "already present")
        return
    assert s.count(old) == 1, (tag, s.count(old))
    s = s.replace(old, new, 1)
    print(tag, "done")

rep(
    """struct Frame {
    code: Rc<Vec<Op>>,
    ip: usize,
    /// このフレームのローカル環境。
    env: Env,""",
    """#[derive(Clone)]
struct Frame {
    code: Rc<Vec<Op>>,
    ip: usize,
    /// このフレームのローカル環境。
    env: Env,""",
    "frame derive",
)

rep(
    """    /// `new` 呼出時の this オブジェクト。Return 時に返す値を決めるのに使う。
    construct_this: Option<Value>,
}""",
    """    /// `new` 呼出時の this オブジェクト。Return 時に返す値を決めるのに使う。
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
}""",
    "frame field",
)

rep(
    """    caught_stack: Vec<Value>,
    host: H,
}""",
    """    caught_stack: Vec<Value>,
    /// generator の中断状態 (generator オブジェクトのヒープ idx → 状態)。
    generators: HashMap<u32, GeneratorState>,
    next_gen_id: u32,
    host: H,
}""",
    "vm fields",
)

rep(
    """            exception: None,
            caught_stack: Vec::new(),
            host,
        };""",
    """            exception: None,
            caught_stack: Vec::new(),
            generators: HashMap::new(),
            next_gen_id: 0,
            host,
        };""",
    "vm init",
)

old20 = "                    handlers: Vec::new(),\n"
n = s.count(old20)
print("20-space frame ctors:", n)
s = s.replace(
    old20,
    "                    handlers: Vec::new(),\n                    gen_id: None,\n",
)
print("20-space updated")

old12 = """            parents: vec![self.globals.clone()],
            handlers: Vec::new(),
        });"""
new12 = """            parents: vec![self.globals.clone()],
            handlers: Vec::new(),
            gen_id: None,
        });"""
if s.count(old12) == 1:
    s = s.replace(old12, new12, 1)
    print("run frame done")
else:
    print("run frame count:", s.count(old12))

io.open(p, "w", encoding="utf-8").write(s)
print("written")
