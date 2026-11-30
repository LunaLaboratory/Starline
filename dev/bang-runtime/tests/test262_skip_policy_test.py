#!/usr/bin/env python3
"""Regression checks for frozen-v1 and v2-candidate Test262 manifest artifacts.

Run from dev/bang-runtime with: python tests/test262_skip_policy_test.py
No engine, cargo build or corpus access is required.
"""
import hashlib
import json
import os
import sys

V1_PATH = "test262-es2022-manifest.json"
V2_PATH = "test262-es2022-manifest-v2-candidate.json"
V1_HASH = "F2CF3112654E1953761C5E33667BD612D10BBB4F324683F5D39F8E7935269E9E"
V1_POLICY = "starail-test262-prelude-v1"
V2_POLICY = "starail-test262-prelude-v2-candidate"
V2_DISABLED = {"decimalToHexString.js", "nativeFunctionMatcher.js"}


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest().upper()


def load(path):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def check(name, cond, detail=""):
    print(("ok - " if cond else "NOT OK - ") + name + (" " + detail if detail else ""))
    return 0 if cond else 1


failed = 0
v1 = load(V1_PATH)
failed += check("frozen v1 hash unchanged", sha256(V1_PATH) == V1_HASH)
failed += check("frozen v1 schema", v1["schema_version"] == 1)
failed += check("frozen v1 policy", v1["harness_policy"] == V1_POLICY)
failed += check("frozen v1 corpus commit",
                v1["corpus_commit"] == "2a1ade303f72d3de80565c921d685222405c32ce")
failed += check("frozen v1 has no excluded_fixtures field",
                "excluded_fixtures" not in v1)
failed += check("frozen v1 entry count", len(v1["entries"]) == 47463)

v1_skips = len(v1["skip_reasons"])
v1_runnable = len(v1["entries"]) - v1_skips

if not os.path.isfile(V2_PATH):
    failed += check("v2 candidate manifest generated", False, V2_PATH)
else:
    v2 = load(V2_PATH)
    failed += check("v2 schema", v2["schema_version"] == 2)
    failed += check("v2 policy", v2["harness_policy"] == V2_POLICY)
    failed += check("v2 corpus commit matches v1",
                    v2["corpus_commit"] == v1["corpus_commit"])
    failed += check("v2 records excluded_fixtures",
                    "excluded_fixtures" in v2)
    failed += check("v2 excludes all fixture entries",
                    all(not e["path"].endswith("_FIXTURE.js") for e in v2["entries"]))
    failed += check("v2 excluded_fixtures matches v1 fixture count",
                    v2.get("excluded_fixtures") == 294)
    v2_skips = len(v2["skip_reasons"])
    v2_runnable = len(v2["entries"]) - v2_skips
    failed += check("v2 skips do not increase",
                    v2_skips <= v1_skips, "%d -> %d" % (v1_skips, v2_skips))
    failed += check("v2 runnable does not decrease",
                    v2_runnable >= v1_runnable,
                    "%d -> %d" % (v1_runnable, v2_runnable))
    # Disabled blockers must still be skipped, not silently executed.
    reasons = [s["reason"] for s in v2["skip_reasons"]]
    for inc in sorted(V2_DISABLED):
        failed += check("v2 still skips unsupported %s" % inc,
                        any(inc in r for r in reasons))

if failed:
    print("FAILED: %d check(s)" % failed)
    sys.exit(1)
print("all manifest policy regression checks passed")
