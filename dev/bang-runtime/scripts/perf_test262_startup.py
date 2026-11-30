#!/usr/bin/env python3
"""Measure Test262 binary startup and the existing shell runner overhead.

Invoke this script through agents/temp/es2022_verify_slot.sh. It does not build
Cargo targets; pass an already-built run_file with --run.
"""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import statistics
import subprocess
import time


def timed(command: list[str], *, env: dict[str, str] | None = None) -> float:
    start = time.perf_counter()
    result = subprocess.run(
        command,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        timeout=60,
        check=False,
    )
    elapsed = (time.perf_counter() - start) * 1000.0
    if result.returncode != 0:
        raise RuntimeError(
            f"command failed ({result.returncode}): {command}\n"
            + result.stderr.decode("utf-8", "replace")
        )
    return elapsed


def summarize(name: str, samples: list[float], warmup: int) -> dict[str, object]:
    return {
        "case": name,
        "samples": len(samples),
        "warmup": warmup,
        "median_ms": round(statistics.median(samples), 3),
        "mean_ms": round(statistics.fmean(samples), 3),
        "stdev_ms": round(statistics.pstdev(samples), 3),
        "min_ms": round(min(samples), 3),
        "max_ms": round(max(samples), 3),
        "samples_ms": [round(value, 3) for value in samples],
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", type=Path, default=Path(__file__).resolve().parents[3])
    parser.add_argument(
        "--run",
        type=Path,
        default=Path("/mnt/e/starail-target-es2022-performance/debug/examples/run_file"),
    )
    parser.add_argument("--mode", choices=("binary", "runner", "all"), default="all")
    parser.add_argument("--samples", type=int, default=31)
    parser.add_argument("--warmup", type=int, default=5)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if args.samples <= 0 or args.warmup <= 0:
        parser.error("samples and warmup must be positive")

    repo = args.repo.resolve()
    runtime = repo / "dev/bang-runtime"
    startup_case = runtime / "benchmarks/cases/test262_startup.js"
    records: list[dict[str, object]] = []

    if args.mode in ("binary", "all"):
        command = [str(args.run.resolve()), "--test262", str(startup_case)]
        for _ in range(args.warmup):
            timed(command)
        samples = [timed(command) for _ in range(args.samples)]
        records.append(summarize("test262_binary_startup", samples, args.warmup))

    if args.mode in ("runner", "all"):
        report_dir = repo / "agents/temp/amane-perf/test262-runner-startup"
        report_dir.mkdir(parents=True, exist_ok=True)
        env = os.environ.copy()
        env.update(
            {
                "TEST262_DIR": str(runtime / "benchmarks/test262-mini"),
                "TEST262_DIRS": "test",
                "T262_NO_BUILD": "1",
                "T262_ENGINE_DIR": str(runtime / "crates/starail-engine"),
                "T262_RUN": str(args.run.resolve()),
                "T262_REPORT_DIR": str(report_dir),
            }
        )
        command = ["bash", str(runtime / "scripts/test262.sh")]
        for _ in range(args.warmup):
            timed(command, env=env)
        samples = [timed(command, env=env) for _ in range(args.samples)]
        records.append(summarize("test262_runner_startup", samples, args.warmup))

    text = "".join(json.dumps(record, sort_keys=True) + "\n" for record in records)
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(text, encoding="utf-8")
    else:
        print(text, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
