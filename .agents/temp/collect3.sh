#!/bin/bash
LOG=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/test262-log.md
T=$HOME/test262
for f in $(grep '^- FAIL' "$LOG" | grep -oE 'test/[^:]+\.js'); do
  if grep -qE '\bArray\.[a-zA-Z]+' "$T/$f" 2>/projects/software/null; then
    grep -ohE '\bArray\.[a-zA-Z]+' "$T/$f" 2>/projects/software/null
  fi
done | sort | uniq -c | sort -rn
echo "=== Object ==="
for f in $(grep '^- FAIL' "$LOG" | grep -oE 'test/[^:]+\.js'); do
  if grep -qE '\bObject\.[a-zA-Z]+' "$T/$f" 2>/projects/software/null; then
    grep -ohE '\bObject\.[a-zA-Z]+' "$T/$f" 2>/projects/software/null
  fi
done | sort | uniq -c | sort -rn | head -8
