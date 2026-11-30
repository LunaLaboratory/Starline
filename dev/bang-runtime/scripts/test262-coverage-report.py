#!/usr/bin/env python3
"""Validate and aggregate raw ES2022 coverage-wave TSV results.

Coverage means that a category runner visited a manifest path and recorded
pass/fail/skip.  It does not mean that the engine passed the test.  Baseline
and wave status counts remain separate because they are not a same-binary or
merged-branch comparison.
"""
from __future__ import annotations

import argparse
import collections
import csv
import datetime as dt
import hashlib
import json
import os
import subprocess
from pathlib import Path


def jst_now() -> str:
    return dt.datetime.now(dt.timezone(dt.timedelta(hours=9))).strftime(
        "%Y/%m/%d/(utc+9)/%H/%M/%S"
    )


def load_lines(path: Path) -> list[str]:
    return [line for line in path.read_text(encoding="utf-8").splitlines() if line]


def write_lines(path: Path, lines: list[str]) -> None:
    path.write_text("".join(f"{line}\n" for line in lines), encoding="utf-8", newline="\n")


def write_tsv(path: Path, header: tuple[str, ...], rows: list[tuple[object, ...]]) -> None:
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n", quoting=csv.QUOTE_NONE)
        writer.writerow(header)
        writer.writerows(rows)


def native_path(path: Path) -> Path:
    """Allow the documented /mnt/<drive> path when run from Windows Python."""
    if os.name == "nt":
        text = str(path).replace("\\", "/")
        if len(text) >= 6 and text.startswith("/mnt/"):
            return Path(f"{text[5].upper()}:/{text[6:]}")
    return path


def git_head(repo: Path) -> str:
    result = subprocess.run(
        ["git", "-C", str(repo), "rev-parse", "HEAD"],
        check=True,
        capture_output=True,
        text=True,
    )
    return result.stdout.strip()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--plan", type=Path, required=True)
    parser.add_argument("--scope-audit", type=Path, required=True)
    parser.add_argument("--raw-dir", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--binary", type=Path, required=True)
    args = parser.parse_args()

    plan = json.loads(args.plan.read_text(encoding="utf-8"))
    scope = json.loads(args.scope_audit.read_text(encoding="utf-8"))
    baseline_paths = load_lines(args.output / "baseline-evaluated-paths.txt")
    remaining_paths = load_lines(args.output / "remaining-paths.txt")
    baseline_set = set(baseline_paths)
    remaining_set = set(remaining_paths)
    if len(baseline_set) != len(baseline_paths) or len(baseline_set) != 17_577:
        raise SystemExit("baseline evaluated-path manifest is not unique/17,577")
    if len(remaining_set) != len(remaining_paths) or len(remaining_set) != 29_886:
        raise SystemExit("remaining-path manifest is not unique/29,886")
    if baseline_set & remaining_set:
        raise SystemExit("baseline and remaining path manifests overlap")

    expected_by_category = {
        row["name"]: load_lines(args.output / "categories" / f"{row['name']}.txt")
        for row in plan["wave_categories"]
    }
    expected_set = {path for paths in expected_by_category.values() for path in paths}
    if expected_set != remaining_set or sum(map(len, expected_by_category.values())) != 29_886:
        raise SystemExit("wave category lists do not exactly partition remaining paths")

    results: list[dict[str, str]] = []
    seen: set[str] = set()
    raw_files = sorted(args.raw_dir.glob("[0-9][0-9]-*.tsv"))
    expected_names = set(expected_by_category)
    actual_names = {path.stem for path in raw_files}
    if actual_names != expected_names:
        raise SystemExit(
            f"raw category mismatch: missing={sorted(expected_names - actual_names)} "
            f"extra={sorted(actual_names - expected_names)}"
        )
    for raw in raw_files:
        category = raw.stem
        with raw.open(encoding="utf-8", newline="") as stream:
            reader = csv.DictReader(stream, delimiter="\t", quoting=csv.QUOTE_NONE)
            if reader.fieldnames != ["category", "path", "status", "reason", "rc", "detail"]:
                raise SystemExit(f"unexpected raw header: {raw}")
            for line_number, row in enumerate(reader, start=2):
                path = row["path"]
                if row["category"] != category or path not in expected_by_category[category]:
                    raise SystemExit(f"raw row outside category plan: {raw}:{line_number}")
                if path in seen:
                    raise SystemExit(f"duplicate raw path: {path}")
                if row["status"] not in {"pass", "fail", "skip"}:
                    raise SystemExit(f"invalid status: {raw}:{line_number}")
                if not row["reason"]:
                    raise SystemExit(f"empty reason: {raw}:{line_number}")
                if row["status"] == "skip" and row["rc"]:
                    raise SystemExit(f"skip row has rc: {raw}:{line_number}")
                if None in row or any(value is None for value in row.values()):
                    raise SystemExit(f"malformed raw row: {raw}:{line_number}")
                seen.add(path)
                results.append(row)
    if seen != remaining_set:
        raise SystemExit(f"raw results incomplete: missing={len(remaining_set - seen)}")

    results.sort(key=lambda row: row["path"])
    status_counts = collections.Counter(row["status"] for row in results)
    if sum(status_counts.values()) != 29_886:
        raise SystemExit("wave status total mismatch")
    by_category: dict[str, dict[str, object]] = {}
    for category, paths in expected_by_category.items():
        rows = [row for row in results if row["category"] == category]
        counts = collections.Counter(row["status"] for row in rows)
        reasons = collections.Counter(row["reason"] for row in rows if row["status"] == "skip")
        by_category[category] = {
            "planned": len(paths),
            "raw": len(rows),
            "pass": counts["pass"],
            "fail": counts["fail"],
            "skip": counts["skip"],
            "skip_reasons": dict(sorted(reasons.items())),
        }
        if len(rows) != len(paths):
            raise SystemExit(f"category row count mismatch: {category}")

    skip_counts = collections.Counter(row["reason"] for row in results if row["status"] == "skip")
    fail_counts = collections.Counter(row["reason"] for row in results if row["status"] == "fail")
    negative_approx_passes = sum(row["reason"] == "negative:any-error" for row in results)
    timeouts = sum(row["rc"] == "124" for row in results)
    baseline_union = scope["union"]
    if baseline_union["total"] != len(baseline_set):
        raise SystemExit("scope audit baseline total mismatch")
    if baseline_union["pass"] + baseline_union["fail"] + baseline_union["skip"] != len(baseline_set):
        raise SystemExit("scope audit baseline status total mismatch")

    union_set = baseline_set | seen
    manifest_total = int(plan["manifest_total"])
    uncovered = manifest_total - len(union_set)
    if uncovered != 0:
        raise SystemExit(f"coverage-wave did not cover all remaining paths: {uncovered}")
    wave_hash = hashlib.sha256(
        "".join(f"{path}\n" for path in sorted(seen)).encode("utf-8")
    ).hexdigest()
    union_hash = hashlib.sha256(
        "".join(f"{path}\n" for path in sorted(union_set)).encode("utf-8")
    ).hexdigest()
    binary_hash = hashlib.sha256(native_path(args.binary).read_bytes()).hexdigest()

    top_rows: list[tuple[object, ...]] = []
    for top in ("built-ins", "language", "annexB", "intl402", "staging", "harness"):
        prefix = f"test/{top}/"
        base_count = sum(path.startswith(prefix) for path in baseline_set)
        wave_count = sum(path.startswith(prefix) for path in seen)
        top_rows.append((top, base_count, wave_count, base_count + wave_count))

    write_lines(args.output / "wave-evaluated-paths.txt", sorted(seen))
    write_lines(args.output / "union-evaluated-paths.txt", sorted(union_set))
    write_lines(args.output / "remaining-uncovered-paths.txt", [])
    for status in ("pass", "fail", "skip"):
        write_lines(
            args.output / f"wave-{status}-paths.txt",
            [row["path"] for row in results if row["status"] == status],
        )
    write_tsv(
        args.output / "skip-reasons.tsv",
        ("reason", "count"),
        sorted(skip_counts.items()),
    )
    write_tsv(
        args.output / "failure-reasons.tsv",
        ("reason", "count"),
        sorted(fail_counts.items()),
    )

    summary = {
        "generated": jst_now(),
        "head": git_head(args.repo),
        "baseline_report_head": scope["head"],
        "binary": str(args.binary),
        "binary_sha256": binary_hash,
        "corpus": plan["corpus"],
        "corpus_commit": plan["corpus_commit"],
        "manifest_sha256": plan["manifest_sha256"],
        "harness_policy": plan["harness_policy"],
        "negative_policy": plan["negative_policy"],
        "timeout_seconds": 10,
        "manifest_total": manifest_total,
        "baseline_evaluated": len(baseline_set),
        "baseline_raw_status": {
            "pass": baseline_union["pass"],
            "fail": baseline_union["fail"],
            "skip": baseline_union["skip"],
        },
        "baseline_coverage_percent": round(len(baseline_set) * 100 / manifest_total, 4),
        "baseline_fixture_failures": baseline_union["fixture_failures"],
        "baseline_runner_artifacts": sum(row["runner_artifacts"] for row in scope["rows"]),
        "baseline_negative_unvalidated_passes": sum(
            row["negative_unvalidated_pass"] for row in scope["rows"]
        ),
        "baseline_negative_failed": baseline_union["negative_failed"],
        "wave_evaluated": len(seen),
        "wave_raw_status": {
            "pass": status_counts["pass"],
            "fail": status_counts["fail"],
            "skip": status_counts["skip"],
        },
        "wave_skip_reasons": dict(sorted(skip_counts.items())),
        "wave_failure_reasons": dict(sorted(fail_counts.items())),
        "wave_negative_approximate_passes": negative_approx_passes,
        "wave_timeouts": timeouts,
        "union_evaluated": len(union_set),
        "union_coverage_percent": round(len(union_set) * 100 / manifest_total, 4),
        "remaining_uncovered": uncovered,
        "wave_paths_sha256": wave_hash,
        "union_paths_sha256": union_hash,
        "categories": by_category,
        "comparison_caveat": (
            "Coverage union is an inventory across the published integrated baseline "
            "and this branch-local wave. It is not a merged-branch result or a "
            "same-binary pass/fail delta."
        ),
        "es2022_claimed": False,
        "blockers": [
            "Approximate negative policy: any nonzero exit passes a negative test.",
            "Unsupported includes and module/async flags remain policy skips.",
            "Raw failures and skips remain; evaluated coverage is not conformance.",
            "Branch-local wave has not been merged into integration-round2.",
        ],
    }
    (args.output / "coverage-summary.json").write_text(
        json.dumps(summary, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
        newline="\n",
    )

    lines = [
        "# ES2022 Test262 coverage wave1",
        "",
        f"- generated: {summary['generated']}",
        f"- branch-local head: `{summary['head']}`",
        f"- published integrated baseline head: `{summary['baseline_report_head']}`",
        f"- run_file SHA-256: `{binary_hash}`",
        f"- corpus: `{plan['corpus']}` @ `{plan['corpus_commit']}`",
        f"- manifest SHA-256: `{plan['manifest_sha256']}`",
        f"- harness policy: `{plan['harness_policy']}`",
        "- negative policy: approximate (any nonzero exit passes; strict phase/class not validated)",
        "- timeout: 10 seconds per executed file",
        "",
        "> [!warning]",
        "> This is a coverage inventory, not an ES2022 conformance claim. The union",
        "> combines the published integrated baseline with this branch-local wave;",
        "> it is not a merged-branch result or a same-binary pass/fail delta.",
        "",
        "## ES2022 in-scope totals",
        "",
        "| metric | count |",
        "|---|---:|",
        f"| frozen manifest | {manifest_total} |",
        f"| integrated baseline evaluated (deduplicated) | {len(baseline_set)} |",
        f"| baseline coverage | {summary['baseline_coverage_percent']:.2f}% |",
        f"| wave1 evaluated (deduplicated, disjoint) | {len(seen)} |",
        f"| new union evaluated | {len(union_set)} |",
        f"| new union coverage | {summary['union_coverage_percent']:.2f}% |",
        f"| remaining uncovered | {uncovered} |",
        "",
        "## Raw status (kept separate)",
        "",
        "| run | pass | fail | skip | total |",
        "|---|---:|---:|---:|---:|",
        f"| integrated baseline | {baseline_union['pass']} | {baseline_union['fail']} | {baseline_union['skip']} | {len(baseline_set)} |",
        f"| branch-local wave1 | {status_counts['pass']} | {status_counts['fail']} | {status_counts['skip']} | {len(seen)} |",
        "",
        "## Wave1 categories",
        "",
        "| category | pass | fail | skip | total |",
        "|---|---:|---:|---:|---:|",
    ]
    for category, row in by_category.items():
        lines.append(
            f"| {category} | {row['pass']} | {row['fail']} | {row['skip']} | {row['raw']} |"
        )
    lines.extend(
        [
            "",
            "## Wave1 skip reasons",
            "",
            "| reason | count |",
            "|---|---:|",
        ]
    )
    lines.extend(f"| `{reason}` | {count} |" for reason, count in sorted(skip_counts.items()))
    lines.extend(
        [
            "",
            "## In-scope inventory by top-level directory",
            "",
            "| directory | baseline | wave1 | union |",
            "|---|---:|---:|---:|",
        ]
    )
    lines.extend(f"| {top} | {base} | {wave} | {union} |" for top, base, wave, union in top_rows)
    lines.extend(
        [
            "",
            "## Policy and blockers",
            "",
            f"- Negative approximate passes in wave1: {negative_approx_passes}.",
            f"- Executed-file timeouts in wave1 (including approximate negative passes): {timeouts}.",
            f"- Published baseline fixture failures: {summary['baseline_fixture_failures']}.",
            f"- Published baseline runner artifacts: {summary['baseline_runner_artifacts']}.",
            f"- Published baseline negative passes without strict validation: {summary['baseline_negative_unvalidated_passes']}.",
            "- Unsupported harness includes and module/async flags remain skips.",
            "- Raw failures/skips remain; 100% evaluated coverage does not mean 100% pass.",
            "- Strict negative phase/error-class validation remains unverified.",
            "- This branch-local wave is not merged into `integration-round2`.",
            "- **ES2022 is not claimed.**",
            "",
            "## Artifacts",
            "",
            "- `baseline-evaluated-paths.txt`: exact 17,577-path integrated baseline union.",
            "- `remaining-paths.txt`: exact 29,886-path pre-wave remainder.",
            "- `categories/*.txt`: deterministic, disjoint wave1 path lists.",
            "- `raw/*.tsv`: per-path raw pass/fail/skip, reason, exit code, first output line.",
            "- `wave-evaluated-paths.txt`: exact 29,886-path wave1 manifest.",
            "- `union-evaluated-paths.txt`: exact 47,463-path coverage union.",
            "- `remaining-uncovered-paths.txt`: empty after this wave.",
            "- `wave-{pass,fail,skip}-paths.txt`: status-specific path manifests.",
            "- `skip-reasons.tsv`, `failure-reasons.tsv`: machine-readable reason counts.",
            "- `coverage-summary.json`: validated totals, hashes, categories, and caveats.",
            "",
            "<!-- generated by amane-cov 2026/11/30 -->",
            "",
        ]
    )
    (args.output / "coverage-summary.md").write_text(
        "\n".join(lines), encoding="utf-8", newline="\n"
    )
    print(
        json.dumps(
            {
                "manifest_total": manifest_total,
                "baseline_evaluated": len(baseline_set),
                "wave_evaluated": len(seen),
                "wave_status": dict(status_counts),
                "union_evaluated": len(union_set),
                "union_coverage_percent": summary["union_coverage_percent"],
                "remaining_uncovered": uncovered,
            },
            ensure_ascii=False,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
