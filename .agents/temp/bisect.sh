#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
echo "--- v1: generator + try/finally with break ---"
cat > /tmp/gt/b1.js <<'EOF'
function* values() { yield 1; }
var iterator = values();
var i = 0;
for (var x of iterator) {
  try {
  } finally {
    i = i + 1;
    break;
  }
}
console.log(i);
EOF
cargo run --quiet --example run_file -- /tmp/gt/b1.js 2>&1 | tail -2
echo "--- v2: same but no generator ---"
cat > /tmp/gt/b2.js <<'EOF'
var i = 0;
for (var x of [1]) {
  try {
  } finally {
    i = i + 1;
    break;
  }
}
console.log(i);
EOF
cargo run --quiet --example run_file -- /tmp/gt/b2.js 2>&1 | tail -2
echo "--- v3: generator without try/finally ---"
cat > /tmp/gt/b3.js <<'EOF'
function* values() { yield 1; }
var iterator = values();
for (var x of iterator) {
  console.log(x);
}
console.log('end');
EOF
cargo run --quiet --example run_file -- /tmp/gt/b3.js 2>&1 | tail -2
