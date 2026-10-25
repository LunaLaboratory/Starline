#!/bin/bash
LOG=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/test262-log.md
T=$HOME/test262
echo "=== プロパティアクセス不可: Func のサンプル ==="
for f in $(grep '^- FAIL' "$LOG" | grep 'プロパティアクセス不可: Func' | grep -oE 'test/[^:]+\.js' | head -5); do
  echo "--- $f"
  grep -ohE '\.[a-zA-Z]+' "$T/$f" 2>/projects/software/null | sort | uniq -c | sort -rn | head -4
done
echo "=== 配列 rest 残り ==="
for f in $(grep '^- FAIL' "$LOG" | grep '配列 rest' | grep -oE 'test/[^:]+\.js' | head -3); do
  echo "--- $f"
  grep -oE '\[[^]]*\.\.\.[^]]*\]' "$T/$f" 2>/projects/software/null | head -2
done
echo "=== rest の対象は配列が必要 ==="
for f in $(grep '^- FAIL' "$LOG" | grep 'rest の対象は配列が必要' | grep -oE 'test/[^:]+\.js' | head -3); do
  echo "--- $f"
  grep -n 'of\|in ' "$T/$f" 2>/projects/software/null | sed -n '25,40p' | head -4
done
echo "=== スタック不足 残り ==="
for f in $(grep '^- FAIL' "$LOG" | grep 'スタック不足' | grep -oE 'test/[^:]+\.js' | head -6); do echo "  $f"; done
