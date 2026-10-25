#!/bin/bash
# Test262 の段階導入ランナー。
#
# 前提:
#   - test262 のチェックアウトがローカルにあること (既定: ~/test262)
#   - git clone --depth 1 https://github.com/tc39/test262.git ~/test262
#   - 現在は harness (assert.js など) 非対応のテストのみを対象にしている。
#
# 使い方:
#   TEST262_DIR=~/test262 bash projects/software/runtime/scripts/test262.sh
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
  echo "- 判定: parse-only は成功/エラー判定、negative はエラー判定を期待"
  echo
  echo "| 結果 | 件数 |"
  echo "|------|------|"
} > "$report"

pass=0; fail=0; skip=0
for dir in $TEST262_DIRS; do
  # ディレクトリを再帰的に走査する (test262 はサブディレクトリ単位に organised)。
  while IFS= read -r f; do
    [ -e "$f" ] || continue
    name="${f#$TEST262_DIR/}"
    front=$(sed -n '1,/---/p' "$f")
    # harness が必要なテストは现阶段スキップ。
    if echo "$front" | grep -qE '^includes:'; then
      skip=$((skip+1)); continue
    fi
    out=$("$run" "$f" 2>&1); rc=$?
    if echo "$front" | grep -qE '^negative:'; then
      if [ $rc -ne 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "- FAIL(negative expected) $name" >> "$report"; fi
    elif echo "$front" | grep -qE 'parse-only'; then
      if [ $rc -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "- FAIL(parse-only expected) $name: $(echo "$out" | head -1)" >> "$report"; fi
    else
      if [ $rc -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "- FAIL $name: $(echo "$out" | head -1)" >> "$report"; fi
    fi
  done < <(find "$TEST262_DIR/$dir" -name '*.js' -type f 2>/projects/software/null)
done

{
  echo "| pass | $pass |"
  echo "| fail | $fail |"
  echo "| skip | $skip |"
  echo
  echo "## 失敗詳細"
  echo
  echo "（上の失敗行を参照）"
} >> "$report"

echo "pass=$pass fail=$fail skip=$skip"
echo "report: $report"
[ "$fail" -eq 0 ]
