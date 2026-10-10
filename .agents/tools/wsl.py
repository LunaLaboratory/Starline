"""wsl: WSLでのコマンド実行.

  tools wsl -- <cmd...>            (既定ディストロ)
  tools wsl -d <distro> -- <cmd...>

- 既定ディストロは Ubuntu-24.04。
- wsl が見つからない環境では明示エラー。
"""
import subprocess
import sys


def out(s: str) -> None:
    sys.stdout.buffer.write((s + "\n").encode("utf-8", "backslashreplace"))


def main(argv: list[str]) -> int:
    args = argv[1:]
    distro = "Ubuntu-24.04"
    if "-d" in args:
        i = args.index("-d")
        if len(args) <= i + 1:
            out("missing value for -d")
            return 2
        distro = args[i + 1]
        args = args[:i] + args[i + 2:]
    if "--" not in args:
        out("usage: tools wsl [-d DISTRO] -- <cmd...>")
        return 2
    cmd = args[args.index("--") + 1:]
    if not cmd:
        out("empty command")
        return 2
    try:
        return subprocess.call(["wsl", "-d", distro, "--", *cmd])
    except FileNotFoundError:
        out("wsl not found (WSLが未導入かPATHが通っていません)")
        return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
