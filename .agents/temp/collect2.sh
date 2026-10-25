#!/bin/bash
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
DIRS="test/language/statements/block test/language/statements/break test/language/statements/continue test/language/statements/if test/language/statements/switch test/language/statements/while test/language/statements/try test/language/statements/for-of test/language/expressions/assignment"
for d in $DIRS; do
  for f in "$HOME/test262/$d"/*.js "$HOME/test262/$d"/*/*.js; do
    [ -e "$f" ] || continue
    grep -ohE '\b(Array|Object|Symbol|String|Number|Boolean|JSON)\.[a-zA-Z]+' "$f" 2>/projects/software/null
  done
done | sort | uniq -c | sort -rn | head -22
