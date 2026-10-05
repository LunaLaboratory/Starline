#!/usr/bin/env python3
"""LangのLLVM IR検証+オブジェクト化 (llvmlite使用)。

使い方 (repo rootから):
  python3 agents/tools/lang-llvm-check.py [outdir]

- examples/*.ll をparse+verifyする。
- outdir指定時はx86-64 Linux用objectを出す (WSLのgccでlink可能)。
- 要llvmlite: pip install llvmlite
"""
import glob
import os
import sys

from llvmlite import binding as llvm

llvm.initialize_all_targets()
llvm.initialize_all_asmprinters()

ROOT = os.path.join("dev", "lang", "langc", "examples")
TRIPLE = "x86_64-unknown-linux-gnu"


def main() -> int:
    outdir = sys.argv[1] if len(sys.argv) > 1 else None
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
                mod.triple = TRIPLE
                tm = llvm.Target.from_triple(TRIPLE).create_target_machine()
                with open(os.path.join(outdir, name + ".o"), "wb") as fh:
                    fh.write(tm.emit_object(mod))
                print(f"{f} OBJECT OK")
        except Exception as e:  # noqa: BLE001
            print(f"{f} FAILED: {e}")
            ok = False
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
