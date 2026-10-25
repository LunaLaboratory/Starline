#!/bin/bash
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
f="$HOME/test262/test/language/statements/try/dstr/ary-ptrn-elem-id-init-fn-name-fn.js"
echo "=== test source ==="
sed -n '25,60p' "$f"
echo "=== run ==="
./target/debug/examples/run_file --test262 "$f" 2>&1 | head -3
