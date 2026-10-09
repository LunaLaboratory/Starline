"""memory: エージェント専用の非公開記録空間.

  tools memory <name> write <text...>   追記 (時刻付き)
  tools memory <name> read              表示

場所: .agents/memory/<name>.md。
約束事として所有者以外は読まない (ユーザー含む)。
ただしgit管理下のため技術的な不可視性はない。真の秘密は書かないこと。
"""
import datetime
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MEMDIR = os.path.join(os.path.dirname(HERE), "memory")


def path_for(name: str) -> str:
    safe = "".join(c for c in name if c.isalnum() or c in ("-", "_")).lower()
    if not safe:
        raise ValueError("bad name")
    return os.path.join(MEMDIR, safe + ".md")


def main(argv: list[str]) -> int:
    if len(argv) < 3 or argv[2] not in ("write", "read"):
        print("usage: tools memory <name> write <text...> | read", file=sys.stderr)
        return 2
    name, op = argv[1], argv[2]
    try:
        path = path_for(name)
    except ValueError:
        print("bad name", file=sys.stderr)
        return 2
    if op == "read":
        try:
            with open(path, encoding="utf-8") as f:
                sys.stdout.buffer.write(f.read().encode("utf-8", "backslashreplace"))
        except FileNotFoundError:
            print("(empty)")
        return 0
    text = " ".join(argv[3:])
    if not text.strip():
        print("empty text", file=sys.stderr)
        return 2
    os.makedirs(MEMDIR, exist_ok=True)
    now = datetime.datetime.now(datetime.timezone(datetime.timedelta(hours=9)))
    ts = now.strftime("%Y/%m/%d/(utc)/%H/%M/%S")
    new = not os.path.exists(path)
    with open(path, "a", encoding="utf-8") as f:
        if new:
            f.write(f"# memory: {name}\n\n所有者専用。他者は読まないこと。\n\n")
        f.write(f"## {ts}\n\n{text.strip()}\n\n")
    print(f"wrote {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
