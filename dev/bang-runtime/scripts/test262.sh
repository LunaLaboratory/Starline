#!/bin/bash
# Test262 の段階導入ランナー。
#
# 前提:
#   - test262 のチェックアウトがローカルにあること (既定: ~/test262)
#   - git clone --depth 1 https://github.com/tc39/test262.git ~/test262
#
# 方針:
#   - frontmatter (/*--- ... ---*/) を正規に解析する。
#   - harness は assert.js / sta.js のみ対応。Rust側の組込み (`run_file --test262` の
#     assert/Test262Error) で代替し、harness ソースは前置しない。
#     それ以外の harness (compareArray.js 等) が必要なテストは skip。
#   - `assert.throws` を使うテストは skip (関数実行が必要なため未対応)。
#   - flags に module/async を含むテストは skip。
#   - negative テストは phase にかかわらず「エラーなら pass」(近似)。
#
# 使い方:
#   TEST262_DIR=~/test262 bash projects/software/bang-runtime/scripts/test262.sh
#   TEST262_DIR=~/test262 TEST262_DIRS=test/language/expressions bash .../test262.sh
set -u
source ~/.cargo/env
root="$(cd "$(dirname "$0")/.." && pwd)"
TEST262_DIR="${TEST262_DIR:-$HOME/test262}"
TEST262_DIRS="${TEST262_DIRS:-test/language/statements/block test/language/statements/break test/language/statements/continue test/language/statements/if test/language/statements/switch test/language/statements/while test/language/statements/try test/language/statements/for-of test/language/expressions/assignment}"

cd "$root/crates/bang-engine"
cargo build --example run_file 2>&1 | tail -1
run="$(pwd)/target/debug/examples/run_file"

if [ ! -d "$TEST262_DIR" ]; then
  echo "test262 のチェックアウトが見つかりません: $TEST262_DIR"
  echo "  git clone --depth 1 https://github.com/tc39/test262.git $TEST262_DIR"
  exit 3
fi

report="$root/test262-log.md"
{
  echo "# Test262 実行ログ"
  echo
  echo "- 実行日時: $(date '+%Y/%m/%d/%H:%M')"
  echo "- 対象ディレクトリ: $TEST262_DIRS"
  echo "- 判定: negative はエラー期待 (phase近似)、それ以外は exit 0 期待"
  echo "- harness: assert.js/sta.js のみ Rust組込みで代替、その他は skip"
  echo "- skip: assert.throws 使用・module/async フラグ"
  echo
  echo "| 結果 | 件数 |"
  echo "|------|------|"
} > "$report"

# frontmatter (/*--- ... ---*/) の YAML 本体だけを取り出す。
frontmatter() {
  awk '/\/\*---/{flag=1;next}/---\*\//{flag=0}flag' "$1"
}

pass=0; fail=0; skip=0; skip_throws=0; skip_harness=0; skip_flag=0; n=0
for dir in $TEST262_DIRS; do
  # ディレクトリを再帰的に走査する (test262 はサブディレクトリ単位に organised)。
  while IFS= read -r f; do
    [ -e "$f" ] || continue
    n=$((n+1))
    if [ $((n % 200)) -eq 0 ]; then echo "progress: $n files (pass=$pass fail=$fail skip=$skip)" >&2; fi
    name="${f#$TEST262_DIR/}"
    front=$(frontmatter "$f")
    # includes: assert.js/sta.js 以外が必要なら skip。
    includes=$(echo "$front" | tr '\n' ' ' | sed -n 's/.*includes:[[:space:]]*\[\(.*\)\].*/\1/p')
    need_skip=0
    # shellcheck disable=SC2086
    for inc in $(echo "$includes" | tr ',' ' '); do
      case "$inc" in
        assert.js|sta.js|"") ;;
        *) need_skip=1; skip_harness=$((skip_harness+1)); break ;;
      esac
    done
    if [ "$need_skip" -eq 1 ]; then skip=$((skip+1)); continue; fi
    # assert.throws は関数実行が必要なため skip。
    if grep -q 'assert\.throws' "$f"; then skip=$((skip+1)); skip_throws=$((skip_throws+1)); continue; fi
    # module/async は未対応のため skip。
    if echo "$front" | grep -qE 'flags:.*(module|async)'; then skip=$((skip+1)); skip_flag=$((skip_flag+1)); continue; fi
    # 1テスト10秒で打切り (無限ループ系のハング防止。timeout時はrc=124でfail扱い)。
    out=$(timeout 10 "$run" --test262 "$f" 2>&1); rc=$?
    if echo "$front" | grep -qE '^negative:'; then
      if [ $rc -ne 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "- FAIL(negative expected) $name" >> "$report"; fi
    else
      if [ $rc -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "- FAIL $name: $(echo "$out" | head -1)" >> "$report"; fi
    fi
  done < <(find "$TEST262_DIR/$dir" -name '*.js' -type f 2>/projects/software/null)
done

{
  echo "| pass | $pass |"
  echo "| fail | $fail |"
  echo "| skip | $skip (throws=$skip_throws harness=$skip_harness flag=$skip_flag) |"
  echo
  echo "## 失敗詳細"
  echo
  echo "（上の失敗行を参照）"
} >> "$report"

echo "pass=$pass fail=$fail skip=$skip (throws=$skip_throws harness=$skip_harness flag=$skip_flag)"
echo "report: $report"
[ "$fail" -eq 0 ]
