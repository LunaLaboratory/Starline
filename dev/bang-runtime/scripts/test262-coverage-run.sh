#!/usr/bin/env bash
# Run one frozen-manifest coverage-wave category from an explicit path list.
# No runtime semantics changes.  The policy mirrors test262-common.sh:
# generated prelude via run_file --test262, unsupported includes and
# module/async flags skip, and any error satisfies a negative test.
#
# Usage (the whole command must be serialized with es2022_verify_slot.sh):
#   T262_NO_BUILD=1 T262_RUN=/path/to/run_file TEST262_DIR=/mnt/d/test262 \
#   T262_COVERAGE_DIR=/path/to/coverage-wave1 \
#   bash test262-coverage-run.sh 10-harness
#
# Existing raw rows are resumed, never duplicated.  Baseline paths cannot be
# selected because the planner's remaining-paths lists exclude them.
set -u

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
. "$HERE/test262-common.sh"

category="${1:-}"
if [ -z "$category" ] || ! printf '%s' "$category" | grep -qE '^[0-9]{2}-[a-z0-9-]+$'; then
  echo "usage: $0 <NN-category>" >&2
  exit 2
fi
if [ "${T262_NO_BUILD:-0}" != "1" ]; then
  echo "T262_NO_BUILD=1 is required; build separately through the cargo slot" >&2
  exit 2
fi
if [ ! -x "$T262_RUN" ]; then
  echo "run_file not executable: $T262_RUN" >&2
  exit 2
fi
: "${TEST262_DIR:?set TEST262_DIR to the frozen Test262 checkout}"
: "${T262_COVERAGE_DIR:?set T262_COVERAGE_DIR to coverage-wave1}"

paths_file="$T262_COVERAGE_DIR/categories/$category.txt"
raw_dir="$T262_COVERAGE_DIR/raw"
raw="$raw_dir/$category.tsv"
if [ ! -f "$paths_file" ]; then
  echo "category path list not found: $paths_file" >&2
  exit 2
fi
mkdir -p "$raw_dir"

# Validate the complete selection before executing anything.  A missing file
# is a runner error, not a policy skip and not coverage credit.
planned_count=0
declare -A planned=()
while IFS= read -r path; do
  path="${path%$'\r'}"
  [ -n "$path" ] || continue
  case "$path" in
    test/*.js) ;;
    *) echo "invalid manifest path: $path" >&2; exit 2 ;;
  esac
  if [ -n "${planned[$path]+x}" ]; then
    echo "duplicate planned path: $path" >&2
    exit 2
  fi
  if [ ! -f "$TEST262_DIR/$path" ]; then
    echo "missing corpus file: $TEST262_DIR/$path" >&2
    exit 2
  fi
  planned["$path"]=1
  planned_count=$((planned_count + 1))
done < "$paths_file"

if [ ! -s "$raw" ]; then
  printf 'category\tpath\tstatus\treason\trc\tdetail\n' > "$raw"
fi
IFS= read -r raw_header < "$raw"
if [ "$raw_header" != $'category\tpath\tstatus\treason\trc\tdetail' ]; then
  echo "unexpected raw header: $raw" >&2
  exit 2
fi

# Resume only complete raw rows.  This makes a slot interruption safe without
# rerunning tests that already have a recorded result.
declare -A completed=()
while IFS=$'\t' read -r row_category path status reason rc detail; do
  [ "$row_category" = "category" ] && continue
  if [ -z "${path:-}" ] || [ -z "${planned[$path]+x}" ]; then
    echo "raw row outside category plan: ${path:-<empty>}" >&2
    exit 2
  fi
  case "$status" in
    pass|fail|skip) ;;
    *) echo "invalid raw status for $path: $status" >&2; exit 2 ;;
  esac
  if [ -n "${completed[$path]+x}" ]; then
    echo "duplicate raw path: $path" >&2
    exit 2
  fi
  completed["$path"]=1
done < "$raw"

timeout_secs="${T262_TIMEOUT:-10}"
pass=0 fail=0 skip=0 resumed=0 visited=0
declare -A skip_reasons=()

record_skip() {
  local path="$1" reason="$2"
  skip=$((skip + 1))
  skip_reasons["$reason"]=$(( ${skip_reasons[$reason]:-0} + 1 ))
  printf '%s\t%s\tskip\t%s\t\t\n' "$category" "$path" "$reason" >> "$raw"
}

while IFS= read -r path; do
  path="${path%$'\r'}"
  [ -n "$path" ] || continue
  if [ -n "${completed[$path]+x}" ]; then
    resumed=$((resumed + 1))
    continue
  fi
  visited=$((visited + 1))
  if [ $((visited % 200)) -eq 0 ]; then
    echo "[$category] progress: visited=$visited planned=$planned_count pass=$pass fail=$fail skip=$skip resumed=$resumed" >&2
  fi
  f="$TEST262_DIR/$path"
  front="$(t262_frontmatter "$f")"

  # Keep the shared runner's include parsing and supported set unchanged.
  includes="$(printf '%s\n' "$front" | tr '\n' ' ' | sed -n 's/.*includes:[[:space:]]*\[\([^]]*\)\].*/\1/p')"
  need_skip=0
  skip_reason=""
  for inc in $(printf '%s\n' "$includes" | tr ',' ' ' | tr -d "'\""); do
    case "$inc" in
      assert.js|sta.js|compareArray.js|propertyHelper.js|detachArrayBuffer.js|isConstructor.js|testTypedArray.js|temporalHelpers.js|fnGlobalObject.js|asyncHelpers.js|deepEqual.js|"") ;;
      *) need_skip=1; skip_reason="harness:unsupported-include:$inc"; break ;;
    esac
  done
  if [ "$need_skip" -eq 1 ]; then
    record_skip "$path" "$skip_reason"
    continue
  fi

  # Preserve the current module/async skip policy for non-module categories.
  flags=""
  if printf '%s\n' "$front" | grep -qE 'flags:.*module'; then flags="${flags}module;"; fi
  if printf '%s\n' "$front" | grep -qE 'flags:.*async'; then flags="${flags}async;"; fi
  if [ -n "$flags" ]; then
    record_skip "$path" "flag:${flags%;}"
    continue
  fi

  out="$(timeout "$timeout_secs" "$T262_RUN" --test262 "$f" 2>&1)"
  rc=$?
  detail="$(printf '%s\n' "$out" | head -1 | tr '\t\r' '  ' | sed 's/\xEF\xBF\xBD/<U+FFFD>/g')"
  if printf '%s\n' "$front" | grep -qE '^negative:'; then
    exp_phase=$(printf '%s\n' "$front" | awk '/^negative:/{inneg=1;next} inneg && /^[[:space:]]+phase:/{print $2; exit}')
    exp_class=$(printf '%s\n' "$front" | awk '/^negative:/{inneg=1;next} inneg && /^[[:space:]]+type:/{print $2; exit}')
    meta=$(timeout "$timeout_secs" "$T262_RUN" --test262-negative "$f" 2>&1)
    obs_phase=$(printf '%s\n' "$meta" | sed -n 's/.*phase=\([a-z]*\).*/\1/p' | head -1)
    obs_class=$(printf '%s\n' "$meta" | sed -n 's/.*class=\([A-Za-z0-9]*\).*/\1/p' | head -1)
    if [ -n "$exp_phase" ] && [ -n "$exp_class" ] && [ "$obs_phase" = "$exp_phase" ] && [ "$obs_class" = "$exp_class" ]; then
      status=pass; reason="negative:phase-class-match"
    else
      status=fail; reason="negative:phase-class-mismatch"
    fi
  elif [ "$rc" -eq 0 ]; then
    status=pass; reason=ok
  else
    status=fail
    if [ "$rc" -eq 124 ]; then reason=timeout; else reason="exit:$rc"; fi
  fi
  case "$status" in
    pass) pass=$((pass + 1)) ;;
    fail) fail=$((fail + 1)) ;;
  esac
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$category" "$path" "$status" "$reason" "$rc" "$detail" >> "$raw"
done < "$paths_file"

new_total=$((pass + fail + skip))
if [ $((new_total + resumed)) -ne "$planned_count" ]; then
  echo "[$category] incomplete: planned=$planned_count new=$new_total resumed=$resumed" >&2
  exit 3
fi
printf '[%s] planned=%s new=%s pass=%s fail=%s skip=%s resumed=%s\n' \
  "$category" "$planned_count" "$new_total" "$pass" "$fail" "$skip" "$resumed"
for reason in "${!skip_reasons[@]}"; do
  printf '[%s] skip %s=%s\n' "$category" "$reason" "${skip_reasons[$reason]}"
done
printf 'raw: %s\n' "$raw"
