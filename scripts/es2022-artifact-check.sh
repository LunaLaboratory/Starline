#!/usr/bin/env bash
set -euo pipefail

# Artifact checks for Test262/regression reports.
# Checks: UTF-8 decodable, no BOM, non-empty, markdown heading, and for
# category reports the presence of pass/fail/skip totals.
# Usage: bash scripts/es2022-artifact-check.sh [report_dir ...]

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ "$#" -gt 0 ]; then
  DIRS=("$@")
else
  DIRS=("$ROOT/dev/bang-runtime/reports/reeval-integrated-20261130")
fi

py=${PYTHON:-python3}
command -v "$py" >/dev/null 2>&1 || py=python

"$py" - "${DIRS[@]}" <<'PY'
import json, os, sys
from pathlib import Path

dirs = [Path(d) for d in sys.argv[1:]]
errors = []
checked = 0

def err(p, msg):
    errors.append(f"{p}: {msg}")

for d in dirs:
    if not d.exists():
        err(d, "missing directory")
        continue
    for p in sorted(d.rglob('*')):
        if p.is_dir():
            continue
        rel = p.as_posix()
        data = p.read_bytes()
        checked += 1
        if not data:
            err(rel, "empty file")
            continue
        if data.startswith(b'\xef\xbb\xbf'):
            err(rel, "UTF-8 BOM present")
        try:
            text = data.decode('utf-8')
        except UnicodeDecodeError as e:
            err(rel, f"not UTF-8: {e}")
            continue
        if p.suffix.lower() == '.json':
            try:
                json.loads(text)
            except Exception as e:
                err(rel, f"invalid JSON: {e}")
            continue
        if p.suffix.lower() == '.md':
            if not any(line.startswith('# ') for line in text.splitlines()[:20]):
                err(rel, "missing markdown heading in first 20 lines")
            is_category = ('# Test262 Report:' in text) or ('| pass |' in text and '| fail |' in text and '| skip |' in text)
            if is_category:
                for field in ('| pass |', '| fail |', '| skip |'):
                    if field not in text:
                        err(rel, f"missing required total row {field}")
            # totals should be parseable integers when present
            for field in ('pass', 'fail', 'skip'):
                marker = f'| {field} |'
                for line in text.splitlines():
                    if line.strip().lower().startswith(marker):
                        parts = [x.strip() for x in line.strip().strip('|').split('|')]
                        if len(parts) >= 2:
                            val = parts[1].split()[0]
                            if not val.lstrip('-').isdigit():
                                err(rel, f"non-numeric {field} total: {line.strip()}")
                        break

if errors:
    print(f'ARTIFACT_CHECK: FAIL checked={checked} errors={len(errors)}')
    for e in errors:
        print(' -', e)
    sys.exit(1)
print(f'ARTIFACT_CHECK: OK checked={checked} errors=0')
PY
