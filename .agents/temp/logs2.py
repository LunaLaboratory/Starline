import io

TS = "2026/10/15/(utc+9)/07/40:00"
NAME = "yoin"

# cmdlog 追記
p = "agents/docs/cmdlog.md"
s = io.open(p, encoding="utf-8").read()
entries = """| %s | %s | 引数既定値を実装: oxc は FormalParameter.initializer に既定値を置くため convert_param_items で BindPattern::Default に織り込み、convert_bind_pattern でも AssignmentPattern に対応。bind_params で引数不足を undefined 埋め (JS 準拠)。Test262 615→648 | ok |
| %s | %s | eval のスタックずれを修正: 組込み eval が結果のつもりで undefined を積み、その後ろに eval コードを連結していたため2値残っていた。compile_expression で式文は式の値に、文リストは undefined にするよう変更。さらにスプライス時に飛び先 (Jump/PushHandler) をずらす処理を追加 (if/for/try の分岐先が壊れていた) | ok |
| %s | %s | switch 文が判定式をスタックに残すバグを修正 (case本文への入口で Pop)。配列 rest にパターンを許す (ArrayRestPat 追加)。Array/Object/Symbol グローバルを追加 (isArray・keys/values/entries/assign/freeze・defineProperty/getOwnPropertyDescriptor)。Test262 648→701 | ok |
| %s | %s | 検証: cargo test 146 green・spec 3件PASS・e2e 7例一致・Test262 701 pass | ok |
""" % (TS, NAME, TS, NAME, TS, NAME, TS, NAME)
if not s.endswith("\n"):
    s += "\n"
s += entries
io.open(p, "w", encoding="utf-8").write(s)
print("cmdlog appended")

# CHANGELOG
p = "CHANGELOG.md"
s = io.open(p, encoding="utf-8").read()
add = "- %s: [yoin](v5) Bang! の言語機能を拡張 (Test262 501→701 pass)。引数既定値 (仮引数・分割代入・既定値付きパターン)・引数不足時の undefined 埋め・eval の正しい結果返却 (式文は式の値)・eval スプライス時の飛び先補正・switch 文の判定式スタック残り修正・配列 rest のパターン対応・Array.isArray/Object.keys,values,entries,assign,freeze,defineProperty,getOwnPropertyDescriptor/Symbol well-known。cargo test 146 green。\n" % TS
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)
print("changelog appended")

# agents-log
p = "agents/docs/agents-log.md"
s = io.open(p, encoding="utf-8").read()
add = """
## 2026/10/14/(utc)/22/40/00 [yoin](v5) Test262 改善 (501→701)

- 失敗分類の上位を順に潰した。主な収穫:
  1. 引数既定値 (105件): oxc は FormalParameter.initializer に既定値を置く。
     convert_param_items で BindPattern::Default に織り込み、既存の
     JumpIfNullish コードgen を再利用。ついでに引数不足を undefined 埋めに
     (従来は厳密な引数数不一致エラーだった)。
  2. eval (25件): 組込み eval が undefined を積んだあとに eval コードを連結して
     いて2値残っていた。式文は compile_expression で式の値、文リストは
     undefined にするよう変更。さらに、スプライスした位置以降の飛び先
     (Jump 系・PushHandler) をずらさないと if/for/try の分岐先が壊れることに
     気づいた (Op::jump_target_mut を追加)。
  3. switch (stack 漏れ): case本文への入口で判定式を Pop していなかった。
  4. 配列 rest のパターン (`[a, ...[b, c]] = x`) 対応 (ArrayRestPat)。
  5. Array/Object/Symbol グローバル追加。
- 検証: cargo test 146 green・spec 3件PASS・e2e 7例一致・Test262 701 pass。
""".replace("<TS>", TS)
if "[yoin](v5) Test262" not in s:
    if not s.endswith("\n"):
        s += "\n"
    s += add
io.open(p, "w", encoding="utf-8").write(s)
print("agents-log appended")

# MEMORY
p = "MEMORY.md"
s = io.open(p, encoding="utf-8").read()
add = "- 2026/10/15: [yoin](v5) Bang! Test262 501→701 pass。引数既定値・eval 修正 (スプライス時の飛び先補正が要点)・switch スタック残り修正・配列 rest パターン・Array/Object/Symbol グローバル。tests 146 green。\n"
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)
print("memory appended")
