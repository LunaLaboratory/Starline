#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/gof.js <<'EOF'
function* gen() { yield 1; yield 2; yield 3; }
let sum = 0;
for (const x of gen()) { sum = sum + x; }
console.log(sum);
function* g2() { yield 'a'; return 'end'; }
for (const c of g2()) { console.log(c); }
console.log('done');
EOF
cargo run --quiet --example run_file -- /tmp/gt/gof.js 2>&1 | head -6
echo "--- test262 generator/for-of ---"
n=0; ok=0
for f in "$HOME"/test262/test/language/statements/for-of/*.js; do
  n=$((n+1))
  if ./target/debug/examples/run_file --test262 "$f" >/projects/software/null 2>&1; then ok=$((ok+1)); fi
done
echo "for-of tests: $ok / $n"
