# -*- coding: utf-8 -*-
"""test262-log.md の FAIL 行をバケット集計する (読み取り専用・再生成可能)。"""
import re
import sys
from collections import Counter

path = sys.argv[1]
with open(path, encoding="utf-8") as f:
    lines = f.readlines()

buckets = Counter()
for ln in lines:
    if "FAIL" not in ln[:8]:
        continue
    msg = ln.split("bang error:", 1)[1].strip() if "bang error:" in ln else "(no bang error)"
    msg = re.sub(r"^[^:]+: ", "", msg)
    msg = re.sub(r"\d+", "N", msg)
    msg = re.sub(r"'[^']*'", "'X'", msg)
    key = msg[:70]
    buckets[key] += 1

total = sum(buckets.values())
out = [f"total fails: {total}"]
for k, v in buckets.most_common():
    out.append(f"{v:5d}  {k}")
with open(path + ".buckets.txt", "w", encoding="utf-8") as f:
    f.write("\n".join(out) + "\n")
print("written")
