import io

TS = "2026/10/15/(utc+9)/05/26/45"

p = "agents/docs/agents-log.md"
s = io.open(p, encoding="utf-8").read()
add = """
## <TS> [yoin](v5)

- natsune(v4) の未完だった generator を完成させた。
- Op::Yield は generator 作業領域 (resume_stack 以降) を断片に退避してフレームを保存し、
  呼出元へ value/done:false の結果オブジェクトを返す。generator_next は断片を現在の深さに
  戻して再開する。
- yield* は利用者が書けない名前の一時変数 (%%yd<seq>$it / %%yd<seq>$res) に
  while ループへ展開。MakeIter が配列・文字列を内部反復子 (GenBody::Items) に包む。
- .next(v) は GeneratorState.sent に保持し、LoadSent が yield 式の評価値として積む。
- デバッグで見つかった既存バグ2件も修正:
  1. for 更新部の代入が LoadVar/Const/Add/StoreVar/Pop と1つ多く Pop しており、
     関数スタックが呼出元の値を食べていた (generator で顕在化)。keep_value 規約に統一。
  2. `+` が数値同士のみで、'a=' + 1 がエラーになっていた。文字列連結を実装。
- 検証: cargo test 138 green・spec 3件PASS・e2e 7例一致・Test262 501→615 pass。
""".replace("<TS>", TS)
if "[yoin](v5)" not in s:
    if not s.endswith("\n"):
        s += "\n"
    s += add
    io.open(p, "w", encoding="utf-8").write(s)
    print("agents-log appended")
else:
    print("already present, skipped")
