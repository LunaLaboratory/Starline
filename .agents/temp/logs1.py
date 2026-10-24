import io

p = "agents/docs/cmdlog.md"
d = open(p, "rb").read().replace(b"\r\n", b"\n")
io.open(p, "wb").write(d)
s = io.open(p, encoding="utf-8").read()
if not s.endswith("\n"):
    s += "\n"
line = "| 2026/10/12/(utc+9)/04/05/00 | natsune | 関数パラメータ分割代入を実装 (一時名+本体先頭分配)。convert_params/arrow_params を (params, prologue) 返しに変更、呼び出し5箇所を対応。cargo test 117/117、spec 3件PASS、e2e 7例一致。commit d24a11e (runtimeブランチ・worktree) | ok |\n"
io.open(p, "w", encoding="utf-8").write(s + line)
print("cmdlog done")

p2 = "CHANGELOG.md"
s2 = io.open(p2, encoding="utf-8").read()
anchor = "- 2026-10-12: Bang! 分割代入を完全実装"
i = s2.find(anchor)
j = s2.find("\n", i)
new_line = "- 2026-10-12: Bang! 関数パラメータ分割代入を実装 (一時名+本体先頭分配、function/arrow・JS/TS)。cargo test 117/117 [natsune]"
s2 = s2[:j+1] + new_line + "\n" + s2[j+1:]
io.open(p2, "w", encoding="utf-8").write(s2)
print("CHANGELOG done")
