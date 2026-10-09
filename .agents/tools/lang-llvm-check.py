#!/usr/bin/env python3
"""LangのLLVM IR検証+オブジェクト化 (llvmlite使用)。

使い方 (repo rootから):
  python3 .agents/tools/lang-llvm-check.py [outdir] [--triple <triple>]
  または: tools lang-llvm [outdir]

- examples/*.ll をparse+verifyする。
- outdir指定時はobjectを出す (既定x86-64 Linux。WSLのgccでlink可能)。
- `--triple aarch64-unknown-linux-gnu` でARM64向けを確認できる。
- 要llvmlite: pip install llvmlite
"""
import glob
import os
import sys

from llvmlite import binding as llvm

llvm.initialize_all_targets()
llvm.initialize_all_asmprinters()

ROOT = os.path.join("dev", "lang", "langc", "examples")
DEFAULT_TRIPLE = "x86_64-unknown-linux-gnu"


def main() -> int:
    args = sys.argv[1:]
    outdir = None
    triple = DEFAULT_TRIPLE
    i = 0
    while i < len(args):
        if args[i] == "--triple":
            i += 1
            triple = args[i]
        else:
            outdir = args[i]
        i += 1
    if outdir:
        os.makedirs(outdir, exist_ok=True)
    ok = True
    for f in sorted(glob.glob(os.path.join(ROOT, "*.ll"))):
        name = os.path.splitext(os.path.basename(f))[0]
        try:
            with open(f, encoding="utf-8") as fh:
                mod = llvm.parse_assembly(fh.read())
            mod.verify()
            print(f"{f} VERIFY OK")
            if outdir:
                mod.triple = triple
                tm = llvm.Target.from_triple(triple).create_target_machine()
                with open(os.path.join(outdir, name + ".o"), "wb") as fh:
                    fh.write(tm.emit_object(mod))
                print(f"{f} OBJECT OK ({triple})")
        except Exception as e:  # noqa: BLE001
            print(f"{f} FAILED: {e}")
            ok = False
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
