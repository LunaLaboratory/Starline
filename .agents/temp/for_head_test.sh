#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/f1.js <<'EOF'
let a = 0;
let b = 0;
for ([a, b] of [[1, 2], [3, 4]]) { console.log(a + b); }
let x = 0;
let y = 0;
for ({x, y} of [{x: 1, y: 2}, {x: 3, y: 4}]) { console.log(x + y); }
for ([p, q = 9] of [[1]]) { console.log(p + q); }
let k = 0;
for ([k, ...rest] of [[5, 6, 7]]) { console.log(k + rest.length); }
for (let [i, j] of [[1, 2]]) { console.log(i + j); }
EOF
cargo run --quiet --example run_file -- /tmp/gt/f1.js 2>&1 | head -8
echo "--- test262 dstr tests ---"
n=0; ok=0
for d in for-of for-in try/dstr; do
  for f in "$HOME/test262/test/language/statements/$d"/*.js; do
    [ -e "$f" ] || continue
    n=$((n+1))
    if ./target/debug/examples/run_file --test262 "$f" >/projects/software/null 2>&1; then ok=$((ok+1)); fi
  done
done
echo "statement tests: $ok / $n"
