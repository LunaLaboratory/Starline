import io

p = "projects/software/bang-runtime/SPEC.md"
s = io.open(p, encoding="utf-8").read()

sec = """## 12.5 Generator (`function*` / `yield` / `yield*`)

### 表現

- AST: `Stmt::Function { is_generator: bool }`、`Expr::Function { is_generator }`、
  `Expr::Yield { value: Option<Box<Expr>>, delegate: bool }`
- バイトコード: `MakeFunction { is_generator }` / `Op::Yield` / `Op::LoadSent` / `Op::MakeIter`
- `Frame.gen_id: Option<u32>` で、「このフレームは generator 本体」を示す
- `GeneratorState { body: GenBody, args, frame, stack_seg, resume_frames, resume_stack,
  done, sent }` を `Vm.generators: HashMap<u32, GeneratorState>` で保持する。
  `GenBody` は `Func(Rc<FuncData>)` (generator 関数) と
  `Items { items, next }` (`yield*` が配列・文字列を委譲するときの内部反復子)

### 呼出と再開

- generator 関数を呼んでも本体は動かない。`call_generator` が generator オブジェクト
  (heap obj, フィールド `__gen` = 状態 id) を返す。
- generator オブジェクトの `.next()` は `Builtin::GeneratorNext` として実装。
  `generator_next` は `Option<Value>` を返し、
  - `Some(result)` = {value, done} を即座に積む (内部反復子・完了済み)
  - `None` = フレームを積んで再開するので、結果は後で積まれる
- 初回起動: 引数を束縛したフレームを積み、`resume_frames = frames.len()` /
  `resume_stack = stack.len()` を記録する (これが generator 作業領域の base)
- 再開: 保存してあったフレームと `stack_seg` を元の深さに戻して積む。
  `resume_stack` は毎回「今の呼出し側の深さ」に更新する (呼出し側の値を巻き込まないため)

### `Op::Yield`

1. yield の値を pop する
2. `resume_stack` 以降 (generator 作業領域) を `stack_seg` に退避する
3. 現在フレームを clone して保存 (ip は yield 命令の次を指している)
4. `resume_frames` までフレームを pop し、呼出し側の継続へ戻る
5. `{value, done:false}` を呼出し側のスタック位置 (base) に積む

### `.next(v)` と `yield` 式の値

- `generator_next` は引数 `v` を `GeneratorState.sent` に保存する
- `Op::LoadSent` が `sent` を積む。`yield expr` は `expr; Yield; LoadSent` に
  コンパイルされるので、`const a = yield 1;` の `a` には `next(v)` の `v` が入る
- (未渡し・初回は `undefined`)

### `yield*`

- `compile_yield_star` が while ループに展開する。一時変数名は
  `%yd<seq>$it` / `%yd<seq>$res` (利用者が書けない `%` 接頭辞 + 単調増加連番)。
  `YIELD_SEQ` は AtomicUsize なので eval の再入でも衝突しない
  ```text
  %it = it;                        // MakeIter で配列/文字列は内部反復子に包む
  while (true) {
    %res = %it.next();
    if (%res.done) break;
    yield %res.value;              // 渡された値は捨てる (一方向委譲)
  }
  -> %res.value                    // yield* 式の値は反復子の戻り値
  ```
- 内部反_iterator (`GenBody::Items`) は `next` を進めるだけでフレームを持たないので
  即座に結果を返せる

### 完了

- `Op::Return` は `gen_id` があるフレームでは、`resume_stack` より上に値が無ければ
  `undefined` を戻り値にする (通常関数は codegen がちょうど1値を残すので pop する)
- generator 完了時に `{value: <戻り値>, done: true}` を積み、`done = true` にする
- 完了後の `next()` は何度でも `{value: undefined, done: true}`

### GC

- 中断中 generator は `frame.env` / `frame.parents` / `stack_seg` / `args` / `sent` を
  ルートとしてマークする (`Vm::gc`)

### 既知の制限

- for-of で generator を反復するとエラー (`iterate_values` が generator を拒否する)
- `generator.prototype.throw` / `return` は未実装
- `yield*` は一方向 (委譲先へ送った値は捨てる)
- generator 実行中に同じ generator を再呼出しするとエラー (再入不可)

"""

anchor = "## 12. Test262"
assert s.count(anchor) == 1, s.count(anchor)
s = s.replace(anchor, sec + anchor, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("spec updated, fffd=", s.count(chr(0xfffd)))
