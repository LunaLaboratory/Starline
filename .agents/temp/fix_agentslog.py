import io

p = "agents/docs/agents-log.md"
s = io.open(p, encoding="utf-8").read()
# 1) リテラルの %% を % に戻す (私が追記した行のみ)
old = "(%%yd<seq>$it / %%yd<seq>$res)"
new = "(%yd<seq>$it / %yd<seq>$res)"
assert s.count(old) == 1, s.count(old)
s = s.replace(old, new, 1)
# 2) 見出し時刻は agents-log 規約どおり UTC 表記にする
old_h = "## 2026/10/15/(utc+9)/05/26/45 [yoin](v5)"
new_h = "## 2026/10/14/(utc)/20/26/45 [yoin](v5)"
assert s.count(old_h) == 1, s.count(old_h)
s = s.replace(old_h, new_h, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("agents-log fixed")
