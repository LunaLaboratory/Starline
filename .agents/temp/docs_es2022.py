import io

p = "projects/software/bang-runtime/ES2022.md"
s = io.open(p, encoding="utf-8").read()
old = "- [~] Test262 段階導入 (ベースライン: 466 pass / 769 fail / 485 skip。"
assert s.count(old) == 1, s.count(old)
new = "- [~] Test262 段階導入 (ベースライン: 615 pass / 620 fail / 485 skip。"
s = s.replace(old, new, 1)

if "## Generator" not in s:
    anchor = "## 検証基盤"
    sec = """## Generator

- [x] `function*` 宣言 (`Stmt::Function { is_generator }` / `MakeFunction`)
- [x] `yield expr` (中断・断片退避・`.next()` 再開)
- [x] `yield` (値なし) と `yield` 式の値 = `.next(v)` の引数 (`LoadSent`)
- [x] `yield*` 委譲 (配列・文字列・generator。反復子の戻り値が `yield*` 式の値)
- [x] 結果オブジェクト `{value, done}` (完了後も何度でも `{value: undefined, done: true}`)
- [x] generator 内の `return` → `{value: <戻り値>, done: true}`
- [x] 中断中 generator の GC ルート (中断フレームの環境・スタック断片・`sent`)
- [x] generator 関数の呼出しは本体を実行せず generator オブジェクトを返す
- [x] `yield` の外 (非 generator) からの使用はエラー
- [ ] `generator.prototype.throw` / `return` メソッド
- [ ] `Symbol.iterator` / for-of のイテレータプロトコル一般
- [ ] 深い入れ子の `yield*` での双方向委譲 (`.next(v)` の伝搬)

"""
    assert s.count(anchor) == 1
    s = s.replace(anchor, sec + anchor, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("es2022 updated, fffd=", s.count(chr(0xfffd)))
