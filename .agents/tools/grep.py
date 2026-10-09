"""grep: リポジトリ内テキスト検索 (rg不要の純Python版).

  tools grep PATTERN [PATH] [--include GLOB] [--max N]

- .git / node_modules を除外。バイナリは先頭で除外。
- 出力: path:line:preview (最大N件、既定100)。
"""
import fnmatch
import os
import re
import sys

SKIP_DIRS = {".git", "node_modules", ".obsidian-mcp", "__pycache__", "target"}


def out(s: str) -> None:
    sys.stdout.buffer.write((s + "\n").encode("utf-8", "backslashreplace"))


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print("usage: tools grep PATTERN [PATH] [--include GLOB] [--max N]", file=sys.stderr)
        return 2
    pat, root, inc, maxn = argv[1], ".", None, 100
    rest = argv[2:]
    i = 0
    while i < len(rest):
        if rest[i] == "--include":
            inc = rest[i + 1]
            i += 2
        elif rest[i] == "--max":
            maxn = int(rest[i + 1])
            i += 2
        else:
            root = rest[i]
            i += 1
    rx = re.compile(pat)
    shown = 0
    if os.path.isfile(root):
        files = [root]
    else:
        files = []
        for dp, dn, fn in os.walk(root):
            dn[:] = [d for d in dn if d not in SKIP_DIRS]
            for f in fn:
                p = os.path.join(dp, f)
                if inc and not fnmatch.fnmatch(f, inc):
                    continue
                files.append(p)
    for p in sorted(files):
        try:
            with open(p, "rb") as f:
                raw = f.read()
            if b"\0" in raw[:8192]:
                continue
            text = raw.decode("utf-8", "replace")
        except OSError:
            continue
        for n, line in enumerate(text.splitlines(), 1):
            if rx.search(line):
                out(f"{p}:{n}:{line.strip()[:200]}")
                shown += 1
                if shown >= maxn:
                    return 0
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
