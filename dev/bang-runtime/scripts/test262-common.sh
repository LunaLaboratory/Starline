#!/bin/bash
# Test262 共通ヘルパ (Starail / starail-engine)。
#
# 各ランナーはこのファイルを source して t262_run_category を呼ぶ。
#
# 環境変数:
#   TEST262_DIR     test262 チェックアウト (既定 $HOME/test262)
#   T262_TIMEOUT    1ファイルあたりのタイムアウト秒 (既定 10)
#   T262_NO_BUILD   1 なら cargo build をスキップ (既存バイナリを使用)
#   T262_ENGINE_DIR ビルド対象の starail-engine (既定 <script>/../crates/starail-engine)
#                   DrvFS (/mnt/d) 上では cargo が I/O error を起こすため、
#                   WSL ネイティブのコピーを指定するときに使う。
#   T262_REPORT_DIR レポート出力先 (既定 <script>/../reports)
#   T262_EXCLUDE     任意の ERE。TEST262_DIR からの相対パスに一致するテストを skip する
#                    (ES2023+ など、カテゴリ内で対象外のテストを除くために使用)
#
# 方針 (既存 test262.sh を踏襲):
#   - frontmatter (/*--- ... ---*/) を解析。
#   - harness は run_source_test262 の生成プリュードで代替する。対応範囲は
#     assert.js / sta.js / compareArray.js / propertyHelper.js /
#     detachArrayBuffer.js。それ以外の include が必要なテストは skip。
#   - assert.throws / compareArray / $262 は生成プリュードと Rust 組込みで
#     対応するため skip しない。
#   - flags に module / async を含むテストは skip。
#   - negative テストは phase にかかわらず「エラーなら pass」(近似)。
set -u

T262_SCRIPTS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
T262_ROOT="$(cd "$T262_SCRIPTS_DIR/.." && pwd)"
T262_ENGINE_DIR="${T262_ENGINE_DIR:-$T262_ROOT/crates/starail-engine}"
T262_RUN="${T262_RUN:-$T262_ENGINE_DIR/target/debug/examples/run_file}"
T262_REPORT_DIR="${T262_REPORT_DIR:-$T262_ROOT/reports}"

t262_report_path() {
  echo "$T262_REPORT_DIR/$1"
}

# WSL に system cc が無い場合でも cargo がビルドできるよう、
# zig cc ラッパーを一時 bin ディレクトリに置いて PATH の先頭に追加する。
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
  # Low-memory builds: one rustc job, no debug info, no incremental cache.
  # Overridable by the caller; applies to every cargo build invoked here.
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

t262_frontmatter() {
  awk '/\/\*---/{flag=1;next}/---\*\//{flag=0}flag' "$1"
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
  local detail
  detail="$(mktemp)"

  local pass=0 fail=0 skip=0 skip_throws=0 skip_harness=0 skip_flag=0 skip_exclude=0 n=0
  local dir f name front includes inc need_skip out rc
  for dir in $dirs; do
    # test262 はサブディレクトリ単位で organised なので再帰的に走査する。
    while IFS= read -r f; do
      [ -e "$f" ] || continue
      n=$((n+1))
      if [ $((n % 200)) -eq 0 ]; then
        echo "progress: $n files (pass=$pass fail=$fail skip=$skip)" >&2
      fi
      name="${f#$TEST262_DIR/}"

      # カテゴリ固有の除外 (例: ES2023+ の toSorted/toReversed/with)。
      if [ -n "${T262_EXCLUDE:-}" ] && echo "$name" | grep -qE "$T262_EXCLUDE"; then
        skip=$((skip+1)); skip_exclude=$((skip_exclude+1))
        continue
      fi

      front=$(t262_frontmatter "$f")

      # 生成プリュードが対応する include のみ実行。未知の include は skip。
      includes=$(echo "$front" | tr '\n' ' ' | sed -n 's/.*includes:[[:space:]]*\[\([^]]*\)\].*/\1/p')
      need_skip=0
      for inc in $(echo "$includes" | tr ',' ' ' | tr -d "'\""); do
        case "$inc" in
          assert.js|sta.js|compareArray.js|propertyHelper.js|detachArrayBuffer.js|isConstructor.js|"") ;;
          *) need_skip=1; skip_harness=$((skip_harness+1)); break ;;
        esac
      done
      if [ "$need_skip" -eq 1 ]; then skip=$((skip+1)); continue; fi

      # assert.throws は生成プリュードの try/catch 実装で対応するため実行する。

      # module / async は未対応のため skip。
      if echo "$front" | grep -qE 'flags:.*(module|async)'; then skip=$((skip+1)); skip_flag=$((skip_flag+1)); continue; fi

      out=$(timeout "$timeout_secs" "$T262_RUN" --test262 "$f" 2>&1); rc=$?
      if echo "$front" | grep -qE '^negative:'; then
        # Strict negative validation is opt-in: compare the observed phase and
        # error class from `--test262-negative` with the frontmatter expectation
        # instead of accepting any error as a pass. The default policy stays
        # unchanged so existing baselines remain comparable.
        exp_phase=$(echo "$front" | awk '/^negative:/{inneg=1;next} inneg && /^[[:space:]]+phase:/{print $2; exit}')
        exp_class=$(echo "$front" | awk '/^negative:/{inneg=1;next} inneg && /^[[:space:]]+type:/{print $2; exit}')
        if [ "${T262_STRICT_NEGATIVE:-0}" = "1" ] && [ -n "$exp_phase" ] && [ -n "$exp_class" ]; then
          meta=$(timeout "$timeout_secs" "$T262_RUN" --test262-negative "$f" 2>&1)
          obs_phase=$(echo "$meta" | sed -n 's/.*phase=\([a-z]*\).*/\1/p' | head -1)
          obs_class=$(echo "$meta" | sed -n 's/.*class=\([A-Za-z0-9]*\).*/\1/p' | head -1)
          if [ "$obs_phase" = "$exp_phase" ] && [ "$obs_class" = "$exp_class" ]; then
            pass=$((pass+1))
          else
            fail=$((fail+1))
            echo "- FAIL(negative phase/class) \`$name\`: expected $exp_phase/$exp_class, observed $obs_phase/$obs_class" >> "$detail"
          fi
        elif [ "$rc" -ne 0 ]; then
          pass=$((pass+1))
        else
          fail=$((fail+1))
          echo "- FAIL(negative expected) \`$name\`" >> "$detail"
        fi
      else
        if [ "$rc" -eq 0 ]; then
          pass=$((pass+1))
        else
          fail=$((fail+1))
          # Lone surrogates from UTF-16 tests can surface as U+FFFD in engine output;
          # render them as an explicit marker so the report stays clean UTF-8.
          echo "- FAIL \`$name\`: $(echo "$out" | head -1 | sed 's/\xEF\xBF\xBD/<U+FFFD>/g')" >> "$detail"
        fi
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
    echo "- policy: negative = error expected (phase approx); T262_STRICT_NEGATIVE=1 validates phase/error-class via --test262-negative; generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + \$262 + assert.throws); skip unsupported includes / module / async"
    echo
    echo "| result | count |"
    echo "|--------|-------|"
    echo "| pass | $pass |"
    echo "| fail | $fail |"
    echo "| skip | $skip (throws=$skip_throws harness=$skip_harness flag=$skip_flag exclude=$skip_exclude) |"
    echo
    echo "## failure detail"
    echo
    if [ -s "$detail" ]; then
      cat "$detail"
    else
      echo "(none)"
    fi
  } > "$report"
  rm -f "$detail"

  echo "[$category] pass=$pass fail=$fail skip=$skip (throws=$skip_throws harness=$skip_harness flag=$skip_flag exclude=$skip_exclude)"
  echo "report: $report"
  return 0
}
