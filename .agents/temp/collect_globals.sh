#!/bin/bash
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
n=0
for f in $(grep -oE 'test/[^:]+\.js' ../test262-log.md | head -400); do :; done
echo "--- Array 使用箇所の収集 ---"
for f in "$HOME"/test262/test/language/statements/for-of/*.js "$HOME"/test262/test/language/expressions/assignment/*.js "$HOME"/test262/test/language/statements/block/*.js; do
  if grep -qE 'Array\.(isArray|from|of)|Object\.(keys|values|entries|assign|freeze|getOwnPropertyNames|create|getPrototypeOf|defineProperty)|Symbol\.(iterator)' "$f" 2>/projects/software/null; then
    grep -ohE 'Array\.[a-zA-Z]+|Object\.[a-zA-Z]+|Symbol\.[a-zA-Z]+' "$f" 2>/projects/software/null
  fi
done | sort | uniq -c | sort -rn | head -20
