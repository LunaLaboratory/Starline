"""read: ファイル/ディレクトリの表示 (行番号付き).

  tools read PATH [OFFSET] [LIMIT]

- ディレクトリは一覧、ファイルは OFFSET(1始まり)から LIMIT行 (既定200)。
- 出力はUTF-8バイトで書く (cp932コンソール対策)。
"""
import os
import sys

LIMIT_DEFAULT = 200


def out(s: str) -> None:
    sys.stdout.buffer.write((s + "\n").encode("utf-8", "backslashreplace"))


def arg_int(args: list[str], idx: int, default: int) -> int:
    if len(args) <= idx:
        return default
    raw = args[idx]
    if not raw.lstrip("-").isdigit():
        print(f"not a number: {raw}", file=sys.stderr)
        raise SystemExit(2)
    return int(raw)


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print("usage: tools read PATH [OFFSET] [LIMIT]", file=sys.stderr)
        return 2
    path = argv[1]
    off = max(1, arg_int(argv, 2, 1))
    lim = max(0, arg_int(argv, 3, LIMIT_DEFAULT))
    if os.path.isdir(path):
        for e in sorted(os.listdir(path)):
            out(e)
        return 0
    try:
        with open(path, encoding="utf-8") as f:
            lines = f.read().splitlines()
    except (OSError, UnicodeDecodeError) as e:
        sys.stdout.buffer.write(f"read error: {e}\n".encode("utf-8", "backslashreplace"))
        return 1
    for n, line in enumerate(lines[off - 1:off - 1 + lim], off):
        out(f"{n}: {line}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
