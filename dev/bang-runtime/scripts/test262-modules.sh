#!/bin/bash
# Test262 module-code runner. Module files are evaluated as modules and sibling
# fixtures are registered by the engine entry point. Failures are separated into
# engine failures and runner artifacts; *_FIXTURE.js is never a standalone test.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
. "$HERE/test262-common.sh"

t262_classify_failure() {
  local first
  first="$(printf '%s\n' "$1" | head -1)"
  case "$first" in
    *"Module not found: <module source>"*|*"Module not found: <do not resolve>"*)
      echo "artifact:virtual-specifier" ;;
    *"Module not found:"*)
      echo "artifact:fixture-resolution" ;;
    *"Function is not defined"*|*"assert is not defined"*|*"Test262Error is not defined"*|*"\$262 is not defined"*|*"undefined is not a function"*)
      echo "artifact:host-builtin" ;;
    *"does not provide an export named"*|*"does not provide a default export"*)
      echo "engine:export-resolution" ;;
    *"before initialization"*)
      echo "engine:tdz" ;;
    *"Cannot use \`await\` as an identifier"*)
      echo "engine:parse-await" ;;
    *"Cannot assign to this expression"*|*"Unexpected token"*|*"SyntaxError"*|*"parse error"*)
      echo "engine:parse" ;;
    *) echo "engine:other" ;;
  esac
}

t262_run_modules_category() {
  local category="$1"; shift
  local report="$1"; shift
  local dirs="$*"

  : "${TEST262_DIR:=$HOME/test262}"
  if [ ! -d "$TEST262_DIR" ]; then
    echo "test262 checkout not found: $TEST262_DIR" >&2
    return 3
  fi
  t262_build || return 2

  local timeout_secs="${T262_TIMEOUT:-10}"
  mkdir -p "$(dirname "$report")"
  local detail_engine detail_artifact detail_negative skip_reasons
  detail_engine="$(mktemp)"
  detail_artifact="$(mktemp)"
  detail_negative="$(mktemp)"
  skip_reasons="$(mktemp)"

  local pass=0 fail=0 skip=0 skip_harness=0 skip_flag=0 n=0 fixtures_excluded=0
  local fail_engine=0 fail_artifact=0 fail_negative=0 module_mode=0
  local dir f name front includes inc need_skip out rc cls is_module run_flag module_run_flag
  run_flag="$(t262_run_flag)"
  module_run_flag="$(t262_module_run_flag)"
  for dir in $dirs; do
    while IFS= read -r f; do
      [ -e "$f" ] || continue
      if t262_is_fixture "$f"; then
        fixtures_excluded=$((fixtures_excluded+1)); continue
      fi
      n=$((n+1))
      if [ $((n % 200)) -eq 0 ]; then
        echo "progress: $n files (pass=$pass fail=$fail skip=$skip)" >&2
      fi
      name="${f#$TEST262_DIR/}"
      front="$(t262_frontmatter "$f")"

      includes="$(printf '%s\n' "$front" | t262_list_values includes)"
      need_skip=0
      while IFS= read -r inc; do
        [ -n "$inc" ] || continue
        if ! t262_include_supported "$inc"; then
          need_skip=1
          skip_harness=$((skip_harness+1))
          printf '%s\n' "harness:unsupported-include:$inc" >> "$skip_reasons"
          break
        fi
      done <<< "$includes"
      if [ "$need_skip" -eq 1 ]; then skip=$((skip+1)); continue; fi

      if t262_has_flag "$front" async; then
        skip=$((skip+1)); skip_flag=$((skip_flag+1))
        printf '%s\n' 'flag:async' >> "$skip_reasons"
        continue
      fi

      # Module flag OR module syntax => evaluate as a module with fixture
      # resolution. Plain script fixtures keep the ordinary Test262 path.
      is_module=0
      if t262_has_flag "$front" module; then is_module=1; fi
      if grep -qE '(^|[^[:alnum:]_$])(import|export)([[:space:]]|[{(*])' "$f"; then is_module=1; fi
      if [ "$is_module" -eq 1 ]; then
        module_mode=$((module_mode+1))
        out=$(timeout "$timeout_secs" "$T262_RUN" "$module_run_flag" "$f" 2>&1); rc=$?
      else
        out=$(timeout "$timeout_secs" "$T262_RUN" "$run_flag" "$f" 2>&1); rc=$?
      fi

      if printf '%s\n' "$front" | grep -qE '^negative:'; then
        if [ "$rc" -ne 0 ]; then
          pass=$((pass+1))
        else
          fail=$((fail+1)); fail_negative=$((fail_negative+1))
          echo "- FAIL(negative expected) \`$name\`" >> "$detail_negative"
        fi
      elif [ "$rc" -eq 0 ]; then
        pass=$((pass+1))
      else
        fail=$((fail+1))
        cls=$(t262_classify_failure "$out")
        case "$cls" in
          artifact:*)
            fail_artifact=$((fail_artifact+1))
            echo "- FAIL [$cls] \`$name\`: $(printf '%s\n' "$out" | head -1 | sed 's/\xEF\xBF\xBD/<U+FFFD>/g')" >> "$detail_artifact" ;;
          *)
            fail_engine=$((fail_engine+1))
            echo "- FAIL [$cls] \`$name\`: $(printf '%s\n' "$out" | head -1 | sed 's/\xEF\xBF\xBD/<U+FFFD>/g')" >> "$detail_engine" ;;
        esac
      fi
    done < <(find "$TEST262_DIR/$dir" -name '*.js' -type f 2>/dev/null)
  done

  {
    echo "# Test262 Report: $category"
    echo
    echo "- date: $(date '+%Y/%m/%d/%H:%M')"
    echo "- engine: starail-engine (\`$T262_RUN\`)"
    echo "- test262: \`$TEST262_DIR\`"
    echo "- dirs: $dirs"
    echo "- timeout per file: ${timeout_secs}s"
    echo "- harness policy: \`$T262_HARNESS_POLICY\`"
    echo "- module-mode files: $module_mode"
    echo "- policy: normalized frontmatter; inline/multiline lists; fixtures excluded; generated prelude; module-aware execution with sibling fixture registration; skip unsupported includes / async; negative = error expected (phase approx)"
    echo
    echo "| result | count |"
    echo "|--------|-------|"
    echo "| pass | $pass |"
    echo "| fail | $fail |"
    echo "| fail / engine | $fail_engine |"
    echo "| fail / runner artifact | $fail_artifact |"
    echo "| fail / negative-expected-but-passed | $fail_negative |"
    echo "| skip | $skip (harness=$skip_harness async-flag=$skip_flag) |"
    echo "| fixtures excluded | $fixtures_excluded |"
    echo "| tests discovered | $n |"
    echo
    echo "## skip reasons"
    echo
    if [ -s "$skip_reasons" ]; then
      sort "$skip_reasons" | uniq -c | sort -nr | awk '{printf "- [%s] %s\n", $2, $1}'
    else
      echo "(none)"
    fi
    echo
    echo "Runner artifacts are harness/fixture limitations of this runner, not ES module engine regressions."
    echo
    echo "## engine failures"
    echo
    if [ -s "$detail_engine" ]; then cat "$detail_engine"; else echo "(none)"; fi
    echo
    echo "## runner artifacts"
    echo
    if [ -s "$detail_artifact" ]; then cat "$detail_artifact"; else echo "(none)"; fi
    echo
    echo "## negative failures"
    echo
    if [ -s "$detail_negative" ]; then cat "$detail_negative"; else echo "(none)"; fi
  } > "$report"
  rm -f "$detail_engine" "$detail_artifact" "$detail_negative" "$skip_reasons"

  echo "[$category] pass=$pass fail=$fail (engine=$fail_engine artifact=$fail_artifact negative=$fail_negative) skip=$skip fixtures=$fixtures_excluded module_mode=$module_mode"
  echo "report: $report"
  return 0
}

t262_run_modules_category "Modules" \
  "$(t262_report_path test262-modules.md)" \
  test/language/module-code
