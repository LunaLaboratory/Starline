#!/bin/bash
LOG=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/dev/bang-runtime/test262-log.md
T=$HOME/test262
for f in $(grep '^- FAIL' "$LOG" | grep -oE 'test/[^:]+\.js'); do
  if grep -qE '\bArray\.[a-zA-Z]+' "$T/$f" 2>/dev/null; then
    grep -ohE '\bArray\.[a-zA-Z]+' "$T/$f" 2>/dev/null
  fi
done | sort | uniq -c | sort -rn
echo "=== Object ==="
for f in $(grep '^- FAIL' "$LOG" | grep -oE 'test/[^:]+\.js'); do
  if grep -qE '\bObject\.[a-zA-Z]+' "$T/$f" 2>/dev/null; then
    grep -ohE '\bObject\.[a-zA-Z]+' "$T/$f" 2>/dev/null
  fi
done | sort | uniq -c | sort -rn | head -8
