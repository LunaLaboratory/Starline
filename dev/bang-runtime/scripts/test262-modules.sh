#!/bin/bash
# Test262 category runner: Modules (Starail / starail-engine).
#
# Unlike the shared category runner, this one evaluates module-code tests as
# modules and registers sibling fixture files so relative specifiers
# (`./helper_FIXTURE.js`) resolve.  It also splits failures into runner
# artifacts (missing harness builtin / unresolved virtual specifier) and
# genuine engine failures so report deltas are actionable.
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
    *)
      echo "engine:other" ;;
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
  local detail_engine detail_artifact detail_negative
  detail_engine="$(mktemp)"
  detail_artifact="$(mktemp)"
  detail_negative="$(mktemp)"

  local pass=0 fail=0 skip=0 skip_harness=0 skip_flag=0 n=0
  local fail_engine=0 fail_artifact=0 fail_negative=0 module_mode=0
  local dir f name front includes inc need_skip out rc cls is_module
  for dir in $dirs; do
    # test262 is organised per subdirectory; walk recursively.
    while IFS= read -r f; do
      [ -e "$f" ] || continue
      n=$((n+1))
      if [ $((n % 200)) -eq 0 ]; then
        echo "progress: $n files (pass=$pass fail=$fail skip=$skip)" >&2
      fi
      name="${f#$TEST262_DIR/}"
      front=$(t262_frontmatter "$f")

      # Unknown harness includes are a runner limitation, not an engine failure.
      includes=$(printf '%s\n' "$front" | tr '\n' ' ' | sed -n 's/.*includes:[[:space:]]*\[\(.*\)\].*/\1/p')
      need_skip=0
      for inc in $(printf '%s\n' "$includes" | tr ',' ' ' | tr -d "'\""); do
        case "$inc" in
          assert.js|sta.js|compareArray.js|propertyHelper.js|detachArrayBuffer.js|"") ;;
          *) need_skip=1; skip_harness=$((skip_harness+1)); break ;;
        esac
      done
      if [ "$need_skip" -eq 1 ]; then skip=$((skip+1)); continue; fi

      # The generated prelude has no async harness; skip async-flagged tests.
      if printf '%s\n' "$front" | grep -qE 'flags:.*async'; then
        skip=$((skip+1)); skip_flag=$((skip_flag+1)); continue;
      fi

      # Module flag OR module syntax => evaluate as a module with fixture
      # resolution.  Plain script fixtures keep the ordinary Test262 path.
      is_module=0
      if printf '%s\n' "$front" | grep -qE 'flags:.*module'; then is_module=1; fi
      if grep -qE '(^|[^[:alnum:]_$])(import|export)([[:space:]]|[{(*])' "$f"; then is_module=1; fi
      if [ "$is_module" -eq 1 ]; then
        module_mode=$((module_mode+1))
        out=$(timeout "$timeout_secs" "$T262_RUN" --test262-module "$f" 2>&1); rc=$?
      else
        out=$(timeout "$timeout_secs" "$T262_RUN" --test262 "$f" 2>&1); rc=$?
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
    echo "- module-mode files: $module_mode"
    echo "- policy: negative = error expected (phase approx); generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + \$262 + assert.throws + \$DONOTEVALUATE); module-code files evaluated as modules with sibling fixture registration; skip unsupported includes / async"
    echo
    echo "| result | count |"
    echo "|--------|-------|"
    echo "| pass | $pass |"
    echo "| fail | $fail |"
    echo "| fail / engine | $fail_engine |"
    echo "| fail / runner artifact | $fail_artifact |"
    echo "| fail / negative-expected-but-passed | $fail_negative |"
    echo "| skip | $skip (harness=$skip_harness async-flag=$skip_flag) |"
    echo
    echo "Runner artifacts are harness/fixture limitations of this runner, not ES module engine regressions. Engine failures are grouped below so the namespace / live-binding / early-error delta is visible."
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
  rm -f "$detail_engine" "$detail_artifact" "$detail_negative"

  echo "[$category] pass=$pass fail=$fail (engine=$fail_engine artifact=$fail_artifact negative=$fail_negative) skip=$skip module_mode=$module_mode"
  echo "report: $report"
  return 0
}

t262_run_modules_category "Modules" \
  "$(t262_report_path test262-modules.md)" \
  test/language/module-code
