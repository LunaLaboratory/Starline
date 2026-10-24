# -*- coding: utf-8 -*-
"""parser.rs から TS 重複コンバータ群を削除する (一回限りの外科手術)。
開始アンカー行から終了アンカー行の直前までを削除する。"""
import io
import sys

path = sys.argv[1]
start_marker = sys.argv[2]
end_marker = sys.argv[3]

with io.open(path, encoding="utf-8", newline="") as f:
    lines = f.readlines()

si = ei = None
for i, ln in enumerate(lines):
    if si is None and start_marker in ln:
        si = i
    if si is not None and end_marker in ln:
        ei = i
        break
if si is None or ei is None:
    raise SystemExit("markers not found")
del lines[si:ei]
with io.open(path, "w", encoding="utf-8", newline="") as f:
    f.writelines(lines)
print("deleted lines", si + 1, "to", ei)
