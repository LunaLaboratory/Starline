import io

# SPEC.md: for-of over generator を実装済みに
p = "projects/software/bang-runtime/SPEC.md"
s = io.open(p, encoding="utf-8").read()
old = "- for-of で generator を反復するとエラー (`iterate_values` が generator を拒否する)"
new = """- for-of で generator を反復できる (配列・文字列と同じ先行評価なので
  無限 generator は停止しない)。`iterate_values` → `drain_generator` →
  `gen_step` (`step_all` で yield/return まで実行) の順に駆動する
- `Symbol.iterator` を持つ独自オブジェクトの for-of は未対応。反復先は
  配列・文字列・オブジェクト (値の列挙)・generator のみ。`Function.prototype.call`
  も無いので、ユーザ定義 iterator は呼べない"""
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("spec ok")

# ES2022.md: generator 節のチェック更新
p = "projects/software/bang-runtime/ES2022.md"
s = io.open(p, encoding="utf-8").read()
old = "- [ ] `Symbol.iterator` / for-of のイテレータプロトコル一般"
new = """- [x] for-of で generator を反復 (`step_all` + `gen_step` で駆動)
- [ ] `Symbol.iterator` を持つ独自オブジェクトの for-of (イテレータプロトコル一般)"""
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
old2 = "- [~] Test262 段階導入 (ベースライン: 615 pass / 620 fail / 485 skip。"
assert s.count(old2) == 1, s.count(old2)
s = s.replace(old2, "- [~] Test262 段階導入 (ベースライン: 834 pass / 401 fail / 485 skip。", 1)
io.open(p, "w", encoding="utf-8").write(s)
print("es2022 ok")
