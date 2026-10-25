# -*- coding: utf-8 -*-
"""commit 対象ファイルの文字化け検査 (読み取り専用・再生成可能)。"""
import sys

files = [
    ".agents/memory/yoin.md",
    "CHANGELOG.md",
    "MEMORY.md",
    "agents/docs/agents-log.md",
    "agents/docs/cmdlog.md",
    "projects/software/bang-runtime/ES2022.md",
    "projects/software/bang-runtime/SPEC.md",
    "projects/software/bang-runtime/test262-log.md",
    "projects/software/bang-runtime/crates/bang-engine/src/ast.rs",
    "projects/software/bang-runtime/crates/bang-engine/src/compiler.rs",
    "projects/software/bang-runtime/crates/bang-engine/src/gc.rs",
    "projects/software/bang-runtime/crates/bang-engine/src/parser.rs",
    "projects/software/bang-runtime/crates/bang-engine/src/vm.rs",
]

bad_any = False
for f in files:
    with open(f, "rb") as fh:
        b = fh.read()
    bom = b[:3] == b"\xef\xbb\xbf"
    try:
        s = b.decode("utf-8")
    except Exception as e:  # noqa: BLE001
        print("FAIL(not utf-8)", f, e)
        bad_any = True
        continue
    n = s.count("\ufffd")
    flagged = n > 0 or bom
    bad_any = bad_any or flagged
    print(("BAD " if flagged else "ok  "), f, "bom" if bom else "nobom", "FFFD=%d" % n)

print("RESULT:", "PROBLEM" if bad_any else "ALL CLEAN")
sys.exit(1 if bad_any else 0)
