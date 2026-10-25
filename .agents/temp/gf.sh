#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
echo "--- run the crashing test directly ---"
./target/debug/examples/run_file --test262 "$HOME/test262/test/language/statements/for-of/break-from-finally.js" 2>&1 | tail -3
echo "rc=$?"
echo "--- simplified: generator for-of ---"
mkdir -p /tmp/gt
cat > /tmp/gt/gf.js <<'EOF'
function* values() { yield 1; }
var it = values();
for (var x of it) {
  console.log(x);
}
console.log('end');
EOF
cargo run --quiet --example run_file -- /tmp/gt/gf.js 2>&1 | tail -3
