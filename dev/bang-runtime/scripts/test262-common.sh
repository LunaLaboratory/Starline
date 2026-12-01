#!/bin/bash
# Test262 common runner (Starail / starail-engine).
#
# Each category script sources this file and calls t262_run_category.
#
# Environment:
#   TEST262_DIR        checkout (default $HOME/test262)
#   T262_TIMEOUT       seconds per file (default 10)
#   T262_NO_BUILD      1 reuses T262_RUN
#   T262_ENGINE_DIR    crate directory (default <script>/../crates/starail-engine)
#   T262_RUN           run_file binary
#   T262_REPORT_DIR    report directory
#   T262_EXCLUDE       ERE matched against corpus-relative paths
#   T262_HARNESS_POLICY  starail-test262-prelude-v2-candidate (default) or
#                        starail-test262-prelude-v1 for explicit frozen replay
#
# Policy:
#   - LF, CRLF and CR-only frontmatter are normalized before parsing.
#   - Inline and multiline includes/flags lists are parsed as YAML subsets.
#   - *_FIXTURE.js files are support files, not standalone tests.
#   - v2 embeds pinned upstream helpers; unsupported includes remain skips.
#   - module/async flags remain skips in this script runner. The module-aware
#     runner handles module tests separately.
#   - negative tests always validate phase/error-class exactly via
#     `run_file --test262-negative`; there is no "any error" approximate pass.
set -u

T262_SCRIPTS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T262_ROOT="$(cd "$T262_SCRIPTS_DIR/.." && pwd)"
T262_ENGINE_DIR="${T262_ENGINE_DIR:-$T262_ROOT/crates/starail-engine}"
T262_RUN="${T262_RUN:-$T262_ENGINE_DIR/target/debug/examples/run_file}"
T262_REPORT_DIR="${T262_REPORT_DIR:-$T262_ROOT/reports}"
T262_HARNESS_POLICY="${T262_HARNESS_POLICY:-starail-test262-prelude-v2-candidate}"

case "$T262_HARNESS_POLICY" in
  starail-test262-prelude-v1|starail-test262-prelude-v2-candidate) ;;
  *) echo "unsupported T262_HARNESS_POLICY: $T262_HARNESS_POLICY" >&2; return 2 2>/dev/null || exit 2 ;;
esac

t262_report_path() {
  echo "$T262_REPORT_DIR/$1"
}

t262_setup_cc() {
  local bindir="${TMPDIR:-/tmp}/starail-t262-bin"
  mkdir -p "$bindir"
  cp "$T262_SCRIPTS_DIR/cc-wrapper.sh" "$bindir/cc"
  chmod +x "$bindir/cc"
  export PATH="$bindir:$PATH"
}

t262_setup_cargo() {
  if [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
  else
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
}

t262_build() {
  t262_setup_cc
  t262_setup_cargo
  export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
  export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
  export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
  if [ "${T262_NO_BUILD:-0}" = "1" ] && [ -x "$T262_RUN" ]; then
    return 0
  fi
  echo "building starail-engine run_file ..." >&2
  ( cd "$T262_ENGINE_DIR" && cargo build --example run_file 2>&1 | tail -5 ) || return 2
  [ -x "$T262_RUN" ] || { echo "run_file not found: $T262_RUN" >&2; return 2; }
}

# Normalize bare CR as well as CRLF. The old awk regex saw a CR-only file as one
# record and silently lost its frontmatter.
t262_frontmatter() {
  tr '\r' '\n' < "$1" | awk '/\/\*---/{flag=1;next}/---\*\//{flag=0}flag'
}

# Emit one token per line for an inline or indented YAML list.
t262_list_values() {
  local key="$1"
  awk -v key="$key" '
    function clean(s) {
      gsub(/^[ \t]+|[ \t]+$/, "", s)
      gsub(/^[\047\042]|[\047\042]$/, "", s)
      return s
    }
    function emit(s, a, n, i, v) {
      gsub(/[][]/, ",", s)
      n = split(s, a, /[, \t]+/)
      for (i = 1; i <= n; i++) {
        v = clean(a[i])
        if (v != "") print v
      }
    }
    /^[A-Za-z][A-Za-z0-9_-]*:/ {
      active = ($0 ~ ("^" key ":"))
      if (active) {
        sub("^" key ":[ \t]*", "")
        emit($0)
      }
      next
    }
    active && /^[ \t]+-[ \t]+/ {
      sub(/^[ \t]+-[ \t]+/, "")
      print clean($0)
    }
  '
}

# Support files are never standalone tests. Kept as a helper so both runners
# share one definition and the policy can be regression-tested in isolation.
t262_is_fixture() {
  case "$1" in
    *_FIXTURE.js) return 0 ;;
    *) return 1 ;;
  esac
}

t262_has_flag() {
  local front="$1" wanted="$2" flag
  while IFS= read -r flag; do
    [ "$flag" = "$wanted" ] && return 0
  done < <(printf '%s\n' "$front" | t262_list_values flags)
  return 1
}

t262_include_supported() {
  local inc="$1"
  if [ "$T262_HARNESS_POLICY" = "starail-test262-prelude-v1" ]; then
    case "$inc" in
      assert.js|sta.js|compareArray.js|propertyHelper.js|detachArrayBuffer.js) return 0 ;;
      *) return 1 ;;
    esac
  fi
  case "$inc" in
    assert.js|sta.js|compareArray.js|propertyHelper.js|detachArrayBuffer.js|\
    isConstructor.js|fnGlobalObject.js|nans.js|compareIterator.js|\
    nativeErrors.js|testAtomics.js|proxyTrapsHelper.js|regExpUtils.js|\
    deepEqual.js|testTypedArray.js|byteConversionValues.js|\
    temporalHelpers.js|asyncHelpers.js) return 0 ;;
    *) return 1 ;;
  esac
}

t262_run_flag() {
  if [ "$T262_HARNESS_POLICY" = "starail-test262-prelude-v1" ]; then
    echo --test262-v1
  else
    echo --test262
  fi
}

t262_module_run_flag() {
  if [ "$T262_HARNESS_POLICY" = "starail-test262-prelude-v1" ]; then
    echo --test262-module-v1
  else
    echo --test262-module
  fi
}

# t262_run_category <category-name> <report-path> <dir>...
t262_run_category() {
  local category="$1"; shift
  local report="$1"; shift
  local dirs="$*"

  : "${TEST262_DIR:=$HOME/test262}"
  if [ ! -d "$TEST262_DIR" ]; then
    echo "test262 checkout not found: $TEST262_DIR" >&2
    echo "  git clone --depth 1 https://github.com/tc39/test262.git $TEST262_DIR" >&2
    return 3
  fi
  t262_build || return 2

  local timeout_secs="${T262_TIMEOUT:-10}"
  mkdir -p "$(dirname "$report")"
  local detail skip_reasons
  detail="$(mktemp)"
  skip_reasons="$(mktemp)"

  local pass=0 fail=0 skip=0 skip_throws=0 skip_harness=0 skip_flag=0 skip_exclude=0
  local fixtures_excluded=0 n=0
  local dir f name front includes inc need_skip out rc run_flag
  run_flag="$(t262_run_flag)"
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

      if [ -n "${T262_EXCLUDE:-}" ] && printf '%s\n' "$name" | grep -qE "$T262_EXCLUDE"; then
        skip=$((skip+1)); skip_exclude=$((skip_exclude+1))
        printf '%s\n' 'exclude:category' >> "$skip_reasons"
        continue
      fi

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
      if t262_has_flag "$front" module; then
        skip=$((skip+1)); skip_flag=$((skip_flag+1))
        printf '%s\n' 'flag:module' >> "$skip_reasons"
        continue
      fi

      out=$(timeout "$timeout_secs" "$T262_RUN" "$run_flag" "$f" 2>&1); rc=$?
      if printf '%s\n' "$front" | grep -qE '^negative:'; then
        exp_phase=$(printf '%s\n' "$front" | awk '/^negative:/{inneg=1;next} inneg && /^[[:space:]]+phase:/{print $2; exit}')
        exp_class=$(printf '%s\n' "$front" | awk '/^negative:/{inneg=1;next} inneg && /^[[:space:]]+type:/{print $2; exit}')
        meta=$(timeout "$timeout_secs" "$T262_RUN" --test262-negative "$f" 2>&1)
        obs_phase=$(printf '%s\n' "$meta" | sed -n 's/.*phase=\([a-z]*\).*/\1/p' | head -1)
        obs_class=$(printf '%s\n' "$meta" | sed -n 's/.*class=\([A-Za-z0-9]*\).*/\1/p' | head -1)
        # Strict: phase AND error class must match exactly.  There is no
        # approximate "any non-zero exit counts as pass" fallback, even when
        # the frontmatter omits phase/type.
        if [ -n "$exp_phase" ] && [ -n "$exp_class" ] && \
           [ "$obs_phase" = "$exp_phase" ] && [ "$obs_class" = "$exp_class" ]; then
          pass=$((pass+1))
        else
          fail=$((fail+1))
          echo "- FAIL(negative phase/class) \`$name\`: expected ${exp_phase:-<missing>}/${exp_class:-<missing>}, observed $obs_phase/$obs_class" >> "$detail"
        fi
      elif [ "$rc" -eq 0 ]; then
        pass=$((pass+1))
      else
        fail=$((fail+1))
        echo "- FAIL \`$name\`: $(printf '%s\n' "$out" | head -1 | sed 's/\xEF\xBF\xBD/<U+FFFD>/g')" >> "$detail"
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
    echo "- policy: normalized frontmatter; inline/multiline lists; fixtures excluded; generated prelude; skip unsupported includes / module / async; negative tests validate phase and error class via --test262-negative"
    echo
    echo "| result | count |"
    echo "|--------|-------|"
    echo "| pass | $pass |"
    echo "| fail | $fail |"
    echo "| skip | $skip (throws=$skip_throws harness=$skip_harness flag=$skip_flag exclude=$skip_exclude) |"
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
    echo "## failure detail"
    echo
    if [ -s "$detail" ]; then cat "$detail"; else echo "(none)"; fi
  } > "$report"
  rm -f "$detail" "$skip_reasons"

  echo "[$category] pass=$pass fail=$fail skip=$skip (throws=$skip_throws harness=$skip_harness flag=$skip_flag exclude=$skip_exclude) fixtures=$fixtures_excluded"
  echo "report: $report"
  return 0
}
