import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) Op enum: LoadSent
old = """    /// `yield v`: generator を中断し、呼出元に値を返す (再開は `.next()`)。
    Yield,"""
new = """    /// `yield v`: generator を中断し、呼出元に値を返す (再開は `.next()`)。
    Yield,
    /// `yield` 式の評価値 (= 最後に `.next(v)` へ渡された値。未渡なら undefined)。
    LoadSent,"""
assert s.count(old) == 1, ("enum", s.count(old))
s = s.replace(old, new, 1)

# 2) GenBody enum + GeneratorState
old = """/// generator の中断状態。`.next()` で再開する。
#[derive(Clone)]
struct GeneratorState {
    /// generator 関数のデータ (初回起動時の引数束縛に使う)。
    func: Rc<FuncData>,
    /// 初回起動前の引数。
    args: Vec<Value>,"""
new = """/// generator の本体。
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
    args: Vec<Value>,"""
assert s.count(old) == 1, ("state", s.count(old))
s = s.replace(old, new, 1)

old = """    /// 完了済みか。
    done: bool,
}"""
new = """    /// 完了済みか。
    done: bool,
    /// 最後に `.next(v)` で渡された値 (yield 式の評価値)。
    sent: Option<Value>,
}"""
assert s.count(old) == 1, ("sent field", s.count(old))
s = s.replace(old, new, 1)

# 3) LoadSent 実行アーム (Yield アームの直後)
old = """                Op::MakeFunction {
                    name,
                    params,
                    code,
                    is_generator,
                } => {"""
new = """                Op::LoadSent => {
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
                } => {"""
assert s.count(old) == 1, ("loadsent arm", s.count(old))
s = s.replace(old, new, 1)

# 4) call_generator の構築
old = """            GeneratorState {
                func: data,
                args,
                frame: None,
                stack_seg: Vec::new(),
                resume_frames: 0,
                resume_stack: 0,
                done: false,
            },"""
new = """            GeneratorState {
                body: GenBody::Func(data),
                args,
                frame: None,
                stack_seg: Vec::new(),
                resume_frames: 0,
                resume_stack: 0,
                done: false,
                sent: None,
            },"""
assert s.count(old) == 1, ("call_generator", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("vm part1 ok")
