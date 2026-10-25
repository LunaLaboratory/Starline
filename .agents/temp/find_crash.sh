#!/bin/bash
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
for d in for-of for-in try/dstr; do
  for f in "$HOME/test262/test/language/statements/$d"/*.js "$HOME/test262/test/language/statements/$d"/*/*.js; do
    [ -e "$f" ] || continue
    out=$(./target/debug/examples/run_file --test262 "$f" 2>&1)
    rc=$?
    if [ $rc -ge 128 ]; then
      echo "CRASH rc=$rc $f"
      echo "$out" | tail -2 | cut -c1-100
    fi
  done
done
