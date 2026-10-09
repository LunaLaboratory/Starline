"""commit: git commitの案内付き実行.

  tools commit -m MSG -- <paths...> [--dry-run]

- pathsの指定は必須 (add -A禁止)。
- 実行前に status と diff --stat を表示する。
- --dry-run ではcommitせず表示のみ (動作確認用)。
"""
import subprocess
import sys


def run(*args: str) -> int:
    return subprocess.call(["git", *args])


def main(argv: list[str]) -> int:
    if "-m" not in argv or "--" not in argv:
        print("usage: tools commit -m MSG -- <paths...> [--dry-run]", file=sys.stderr)
        return 2
    msg = argv[argv.index("-m") + 1]
    paths = argv[argv.index("--") + 1:]
    paths = [p for p in paths if p != "--dry-run"]
    dry = "--dry-run" in argv
    if not paths:
        print("paths required", file=sys.stderr)
        return 2
    print("== status ==")
    run("status", "--short", "--", *paths)
    print("== diff stat ==")
    run("diff", "--stat", "--", *paths)
    if dry:
        print("(dry-run: not committing)")
        return 0
    run("add", "--", *paths)
    print("== staged ==")
    run("diff", "--cached", "--stat", "--", *paths)
    rc = run("commit", "-m", msg, "--", *paths)
    print("== log ==")
    run("log", "--oneline", "-2")
    return rc


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
