# -*- coding: utf-8 -*-
"""失敗バケットごとにテスト名を出す (読み取り専用)。

使い方: py -3 agents/temp/bucket_names.py <log> <substring> [enc]
既定 enc=utf-8。UTF-16 のファイルは enc=utf-16 を渡す。
"""
import io
import re
import sys

path = sys.argv[1]
needle = sys.argv[2]
enc = sys.argv[3] if len(sys.argv) > 3 else "utf-8"

text = io.open(path, encoding=enc, errors="replace").read()
n = 0
for ln in text.split("\n"):
    m = re.match(r"^- FAIL(?:\(negative expected\))? (\S+): (.*)$", ln)
    if not m:
        continue
    if needle in m.group(2):
        print(m.group(1), "||", m.group(2)[:110])
        n += 1
        if n >= 25:
            break
print("(shown %d)" % n)
