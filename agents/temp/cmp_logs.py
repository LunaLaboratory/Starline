# -*- coding: utf-8 -*-
"""直前コミットの test262 ログと現行ログを比較する (読み取り専用)。

PowerShell のリダイレクトは UTF-16 になるため、ここでは git の出力を
バイト列で受け取り UTF-8 として解釈する。
"""
import io
import re
import subprocess
import sys

ROOT = r"C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice-worktrees\runtime"
OLD_PATH = "projects/software/bang-runtime/test262-log.md"
NEW_PATH = ROOT + r"\dev\bang-runtime\test262-log.md"


def fails(text):
    out = set()
    for ln in text.split("\n"):
        m = re.match(r"^- FAIL(?:\(negative expected\))? (\S+):", ln)
        if m:
            out.add(m.group(1))
    return out


old = subprocess.run(
    ["git", "show", "HEAD:" + OLD_PATH],
    cwd=ROOT,
    capture_output=True,
).stdout.decode("utf-8", "replace")
new = io.open(NEW_PATH, encoding="utf-8", errors="replace").read()

of, nf = fails(old), fails(new)
print("old fails: %d   new fails: %d" % (len(of), len(nf)))
print()
print("=== 新たに失敗 (old pass -> new fail): %d ===" % len(nf - of))
for t in sorted(nf - of)[:40]:
    print("  ", t)
print()
print("=== 新たに通過 (old fail -> new pass): %d ===" % len(of - nf))
for t in sorted(of - nf)[:40]:
    print("  ", t)
