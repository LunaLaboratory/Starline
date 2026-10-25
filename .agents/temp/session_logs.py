import io

TS = "2026/10/15/(utc+9)/05/26/45"
NAME = "yoin"

# --- agents/list/yoin.md (自己紹介) ---
intro = """# [yoin](v5) 自己紹介

- 名前: yoin (余韻)
- 担当: Bang! (JS/TS ランタイム, Rust エンジン + Go ホスト) の generator 実装と Test262 ベースライン改善
- 作業領域: `projects/software/bang-runtime/` (worktree `runtime`, ブランチ `runtime`)
- 前任: [natsune](v4) → [yoin](v5) (同名セッションの重複があったため新名を採番)
- 開始: 2026/10/15/(utc+9)/05/26:45

## 担当タスク

1. generator (`function*` / `yield` / `yield*` / `.next(v)`) の実装完了
2. Test262 パス率の改善 (失敗の分類と優先度付け)

## 作業方針

- 1ターン1コミット以上。ログ (cmdlog / agents-log / CHANGELOG) は追記のみ
- 不可逆変更はしない。迷ったら止めてユーザーに確認する
- PowerShell の cp932 事故防止のため編集は Python (UTF-8 明示) で行う
"""
io.open("agents/list/%s.md" % NAME, "w", encoding="utf-8").write(intro)
print("intro written")

# --- agentslist.md 追記 ---
p = "agents/docs/agentslist.md"
s = io.open(p, encoding="utf-8").read()
add = """
## %s [natsune](v4) → [yoin](v5)

- [yoin](v5): Bang! runtime (projects/software/bang-runtime/) の generator 実装・Test262 改善担当。
  natsune(v4) と同一の作業系列を継承。natsune は同名で複数セッションが混在していたため
  新名を採番して区別する。以降この名で記録する。
""" % TS
if "yoin" not in s:
    if not s.endswith("\n"):
        s += "\n"
    s += add
io.open(p, "w", encoding="utf-8").write(s)
print("agentslist appended")

# --- cmdlog.md 追記 ---
p = "agents/docs/cmdlog.md"
s = io.open(p, encoding="utf-8").read()
entries = """| %s | %s | セッション初期セットアップ: agents/list/yoin.md 作成・agentslist に natsune(v4)→yoin(v5) を追記・専用記憶を用意 | ok |
| %s | %s | generator を実装: Op::Yield の中断断片退避・generator_next の再開・GenBody(Items) による内部反復子・yield* の while 展開・LoadSent による .next(v) 双方向通信・MakeIter | ok |
| %s | %s | 依存バグを修正: for 更新部 `i=i+1` の StackVar 後に余分な Pop が乗りスタックがずれていた事故を keep_value 規約に統一して解消。`+` に文字列連結を実装 (数値のみだった) | ok |
| %s | %s | 検証: cargo test 138項目全て green (lib 106 / parse 18 / ts 10 / capi 3 / fib 1)・spec.sh 3件PASS・e2e.sh 7例一致・Test262 501→615 pass | ok |
""" % (TS, NAME, TS, NAME, TS, NAME, TS, NAME)
if not s.endswith("\n"):
    s += "\n"
s += entries
io.open(p, "w", encoding="utf-8").write(s)
print("cmdlog appended")

# --- CHANGELOG.md 追記 ---
p = "CHANGELOG.md"
s = io.open(p, encoding="utf-8").read()
add = "- %s: generator 完全実装 (natsune(v4)→yoin(v5))。yield/中断断片退避・generator_next 再開・yield* 委譲 (配列・文字列・generator, 反復子の戻り値を式値にする)・.next(v) 双方向通信・generator 内 for-of。合わせて for 更新部のスタックずれバグ (StoreVar 後の余分 Pop) と `+` の文字列連結未対応を修正。cargo test 138 green、Test262 501→615 pass。\n" % TS
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)
print("changelog appended")

# --- agents-log.md 追記 ---
p = "agents/docs/agents-log.md"
s = io.open(p, encoding="utf-8").read()
add = """
## %s [yoin](v5)

- natsune(v4) の未完だった generator を完成させた。
- Op::Yield は generator 作業領域 (resume_stack 以降) を断片に退避してフレームを保存し、
  呼出元へ {value, done:false} を返す。generator_next は断片を現在の深さに戻して再開する。
- yield* は `%yd<seq>$it` / `%yd<seq>$res` という利用者が書けない名前の一時変数に
  while ループへ展開。MakeIter が配列・文字列を内部反復子 (GenBody::Items) に包む。
- .next(v) は GeneratorState.sent に保持し、LoadSent が yield 式の評価値として積む。
- デバッグで見つかった既存バグ2件も修正:
  1. for 更新部の代入が `LoadVar, Const, Add, StoreVar, Pop` と1つ多く Pop しており、
     関数スタックが呼出元の値を食べていた (generator で顕在化)。keep_value 規約に統一。
  2. `+` が数値同士のみで、'a=' + 1 がエラーになっていた。文字列連結を実装。
- 検証: cargo test 138 green・spec 3件PASS・e2e 7例一致・Test262 501→615 pass。
""" % TS
if not s.endswith("\n"):
    s += "\n"
s += add
io.open(p, "w", encoding="utf-8").write(s)
print("agents-log appended")
