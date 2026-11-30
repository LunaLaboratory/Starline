#!/usr/bin/env python3
"""Plan the ES2022 Test262 coverage wave without executing the engine.

The integrated baseline is reconstructed from the 23 frozen report directory
lists and the Array category's explicit ES2023+ exclusion.  A path counts as
evaluated when the old category runner visited it, including policy skips.
The output lists are deterministic, sorted, disjoint, and manifest-only.
"""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import re
from pathlib import Path

EXPECTED_CORPUS = "2a1ade303f72d3de80565c921d685222405c32ce"
EXPECTED_POLICY = "starail-test262-prelude-v1"
EXPECTED_BASELINE = 17_577
EXPECTED_REMAINING = 29_886
ARRAY_EXCLUDE = re.compile(
    r"test/built-ins/Array/prototype/(toSorted|toReversed|toSpliced|with)/"
)
CATEGORY_GROUPS = (
    ("01-temporal", "test/built-ins/Temporal/"),
    ("02-typedarray-constructors", "test/built-ins/TypedArrayConstructors/"),
    ("03-builtins-remaining", "test/built-ins/"),
    ("04-language-expressions", "test/language/expressions/"),
    ("05-language-statements", "test/language/statements/"),
    ("06-language-other", "test/language/"),
    ("07-annexb", "test/annexB/"),
    ("08-intl402", "test/intl402/"),
    ("09-staging", "test/staging/"),
    ("10-harness", "test/harness/"),
)


def jst_now() -> str:
    return dt.datetime.now(dt.timezone(dt.timedelta(hours=9))).strftime(
        "%Y/%m/%d/(utc+9)/%H/%M/%S"
    )


def write_lines(path: Path, lines: list[str]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(f"{line}\n" for line in lines), encoding="utf-8", newline="\n")


def wave_category(path: str) -> str:
    for name, prefix in CATEGORY_GROUPS:
        if path.startswith(prefix):
            return name
    raise ValueError(f"no coverage-wave category for {path}")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--corpus", type=Path, required=True)
    parser.add_argument("--baseline-dir", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()

    manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
    if manifest.get("corpus_commit") != EXPECTED_CORPUS:
        raise SystemExit("frozen manifest corpus commit mismatch")
    if manifest.get("harness_policy") != EXPECTED_POLICY:
        raise SystemExit("frozen manifest harness policy mismatch")
    entries = manifest["entries"]
    manifest_paths = {entry["path"] for entry in entries}
    if len(manifest_paths) != len(entries) or len(entries) != 47_463:
        raise SystemExit("manifest must contain 47,463 unique paths")

    scope = json.loads((args.baseline_dir / "test262-scope-audit.json").read_text(encoding="utf-8"))
    if scope.get("corpus") != EXPECTED_CORPUS or scope.get("harness_policy") != EXPECTED_POLICY:
        raise SystemExit("baseline scope audit corpus/policy mismatch")
    scope_rows = {row["name"]: row for row in scope["rows"]}
    baseline_union: set[str] = set()
    rows: list[dict[str, object]] = []
    reports = sorted(args.baseline_dir.glob("*.md"))

    for report in reports:
        text = report.read_text(encoding="utf-8")
        title = re.search(r"^# Test262 Report: (.+)$", text, re.MULTILINE)
        dirs = re.search(r"^- dirs: (.+)$", text, re.MULTILINE)
        if title is None or dirs is None:
            continue
        name = title.group(1)
        found: set[str] = set()
        for directory in dirs.group(1).split():
            root = args.corpus / directory
            if not root.is_dir():
                # The baseline runner used `find ... 2>/dev/null`; preserve its
                # treatment of absent/empty category directories.
                continue
            found.update(
                path.relative_to(args.corpus).as_posix()
                for path in root.rglob("*.js")
                if path.is_file()
            )
        excluded = {
            path
            for path in found
            if name == "Array" and ARRAY_EXCLUDE.search(path) is not None
        }
        evaluated = (found - excluded) & manifest_paths
        baseline_union.update(evaluated)
        scope_name = "Number/Math" if name == "NumberMath" else name
        expected = scope_rows.get(scope_name)
        if expected is None:
            raise SystemExit(f"baseline report absent from scope audit: {name}")
        if len(found) != expected["raw_total"] or len(evaluated) != expected["in_total"]:
            raise SystemExit(
                f"baseline reconstruction mismatch for {name}: "
                f"raw={len(found)}/{expected['raw_total']} "
                f"in-scope={len(evaluated)}/{expected['in_total']}"
            )
        rows.append(
            {
                "name": name,
                "report": report.name,
                "dirs": dirs.group(1).split(),
                "raw_total": len(found),
                "explicit_exclusions": len(excluded),
                "evaluated_in_scope": len(evaluated),
            }
        )

    if len(rows) != 23:
        raise SystemExit(f"expected 23 baseline categories, reconstructed {len(rows)}")
    if len(baseline_union) != EXPECTED_BASELINE:
        raise SystemExit(f"expected {EXPECTED_BASELINE} baseline paths, got {len(baseline_union)}")
    remaining = manifest_paths - baseline_union
    if len(remaining) != EXPECTED_REMAINING:
        raise SystemExit(f"expected {EXPECTED_REMAINING} remaining paths, got {len(remaining)}")

    grouped: dict[str, list[str]] = {name: [] for name, _ in CATEGORY_GROUPS}
    for path in sorted(remaining):
        grouped[wave_category(path)].append(path)
    if sum(map(len, grouped.values())) != len(remaining):
        raise SystemExit("coverage-wave category partition is not exhaustive")

    args.output.mkdir(parents=True, exist_ok=True)
    write_lines(args.output / "baseline-evaluated-paths.txt", sorted(baseline_union))
    write_lines(args.output / "remaining-paths.txt", sorted(remaining))
    category_rows: list[dict[str, object]] = []
    for name, paths in grouped.items():
        write_lines(args.output / "categories" / f"{name}.txt", paths)
        category_rows.append({"name": name, "count": len(paths)})

    plan = {
        "generated": jst_now(),
        "manifest": str(args.manifest),
        "manifest_sha256": hashlib.sha256(args.manifest.read_bytes()).hexdigest(),
        "corpus": str(args.corpus),
        "corpus_commit": EXPECTED_CORPUS,
        "harness_policy": EXPECTED_POLICY,
        "negative_policy": "approximate: any nonzero exit is a pass",
        "manifest_total": len(manifest_paths),
        "baseline_category_count": len(rows),
        "baseline_evaluated": len(baseline_union),
        "remaining_before_wave": len(remaining),
        "baseline_categories": rows,
        "wave_categories": category_rows,
        "partition_note": "first matching prefix wins; every remaining path occurs exactly once",
    }
    (args.output / "coverage-plan.json").write_text(
        json.dumps(plan, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n"
    )
    print(
        json.dumps(
            {
                "manifest_total": len(manifest_paths),
                "baseline_evaluated": len(baseline_union),
                "remaining": len(remaining),
                "categories": category_rows,
            },
            ensure_ascii=False,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
