#!/bin/bash
cat "$HOME/test262/test/language/statements/for-of/break-from-finally.js" | tail -25
echo "=== repro with the real shape ==="
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/bf4.js <<'EOF'
var i = 0;
for (var x of [1, 2, 3]) {
  try {
    i = i + 1;
    break;
  } finally {
    i = i + 1;
  }
}
console.log(i);
EOF
cargo run --quiet --example run_file -- /tmp/gt/bf4.js 2>&1 | head -4
echo "=== with nested function returning ==="
cat > /tmp/gt/bf5.js <<'EOF'
function f() {
  for (var x of [1, 2, 3]) {
    try {
      return x;
    } finally {
    }
  }
}
console.log(f());
EOF
cargo run --quiet --example run_file -- /tmp/gt/bf5.js 2>&1 | head -4
