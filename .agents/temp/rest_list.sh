#!/bin/bash
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
for f in "$HOME"/test262/test/language/statements/try/dstr/ary-ptrn-rest-*.js; do
  b=$(basename "$f")
  printf '%-40s ' "$b"
  ./target/debug/examples/run_file --test262 "$f" 2>&1 | head -1 | cut -c1-55
done
