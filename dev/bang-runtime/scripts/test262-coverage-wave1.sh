#!/usr/bin/env bash
# Sequentially execute every coverage-wave category.  Each category acquires
# the shared Test262/Cargo slot separately, so Cargo can run between categories
# but can never overlap a Test262 command.  Raw TSV rows make resume safe.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
: "${TEST262_DIR:?set TEST262_DIR to the frozen Test262 checkout}"
: "${T262_COVERAGE_DIR:?set T262_COVERAGE_DIR to coverage-wave1}"
: "${T262_RUN:?set T262_RUN to the prebuilt run_file binary}"
: "${T262_VERIFY_SLOT:?set T262_VERIFY_SLOT to es2022_verify_slot.sh}"
export T262_NO_BUILD=1
export T262_TIMEOUT="${T262_TIMEOUT:-10}"

if [ ! -x "$T262_RUN" ]; then
  echo "run_file not executable: $T262_RUN" >&2
  exit 2
fi
shopt -s nullglob
lists=("$T262_COVERAGE_DIR"/categories/[0-9][0-9]-*.txt)
if [ "${#lists[@]}" -eq 0 ]; then
  echo "no coverage-wave category lists in $T262_COVERAGE_DIR" >&2
  exit 2
fi

for list in "${lists[@]}"; do
  category="$(basename "$list" .txt)"
  echo "=== coverage-wave category: $category ==="
  bash "$T262_VERIFY_SLOT" bash "$HERE/test262-coverage-run.sh" "$category"
done

echo "coverage-wave categories complete; aggregate with test262-coverage-report.py"
