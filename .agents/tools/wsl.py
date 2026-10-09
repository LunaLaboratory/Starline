"""wsl: WSL Ubuntu-24.04でのコマンド実行.

  tools wsl -- <cmd...>

- 既定ディストロは Ubuntu-24.04。
"""
import subprocess
import sys


def main(argv: list[str]) -> int:
    if "--" not in argv:
        print("usage: tools wsl -- <cmd...>", file=sys.stderr)
        return 2
    cmd = argv[argv.index("--") + 1:]
    if not cmd:
        print("empty command", file=sys.stderr)
        return 2
    return subprocess.call(["wsl", "-d", "Ubuntu-24.04", "--", *cmd])


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
