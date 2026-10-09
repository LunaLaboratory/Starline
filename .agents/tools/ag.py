"""ag: toolsコマンド群のディスパッチャ.

長い `python agents/tools/xxx.py ...` を短縮する。
  python .agents/tools/ag.py <name> [args...]
  python .agents/tools/ag.py --list

対応表は registry.json (name -> repo相対のscript path)。
登録は各ツールの所有者が追記する。
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))


def load_registry() -> dict:
    with open(os.path.join(HERE, "registry.json"), encoding="utf-8") as f:
        return json.load(f)


def main(argv: list[str]) -> int:
    reg = load_registry()
    if len(argv) < 2 or argv[1] in ("--list", "-l"):
        for name in sorted(reg):
            print(f"{name}: {reg[name]}")
        return 0
    name, rest = argv[1], argv[2:]
    if name not in reg:
        print(f"unknown tool: {name} (use --list)", file=sys.stderr)
        return 2
    script = os.path.join(ROOT, reg[name])
    return subprocess.call([sys.executable, script, *rest])


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
