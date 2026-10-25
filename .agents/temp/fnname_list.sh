#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
for f in "$HOME"/test262/test/language/statements/try/dstr/*fn-name*.js; do
  printf '%-42s ' "$(basename "$f")"
  ./target/debug/examples/run_file --test262 "$f" 2>&1 | head -1 | cut -c1-50
done
