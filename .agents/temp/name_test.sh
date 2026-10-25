#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/nm.js <<'EOF'
var fn = function () {};
console.log(fn.name);
var g = function () {};
console.log(g.length);
function named() {}
console.log(named.name);
var arrowFn = () => 1;
console.log(arrowFn.name);
EOF
cargo run --quiet --example run_file -- /tmp/gt/nm.js 2>&1 | head -5
echo "--- dstr fn-name tests ---"
n=0; ok=0
for f in "$HOME"/test262/test/language/statements/try/dstr/*fn-name*.js; do
  n=$((n+1))
  if ./target/debug/examples/run_file --test262 "$f" >/projects/software/null 2>&1; then ok=$((ok+1)); fi
done
echo "fn-name tests: $ok / $n"
