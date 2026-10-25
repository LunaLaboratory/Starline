#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/w1.js <<'EOF'
var i = 0;
while (i < 1) {
  try {
  } finally {
    break;
  }
}
console.log('done');
EOF
./target/debug/examples/run_file --dump-bc /tmp/gt/w1.js 2>&1 | head -2 | cut -c1-800
echo
echo "=== nested for-of version ==="
cat > /tmp/gt/w2.js <<'EOF'
for (var x of [1]) {
  try {
  } finally {
    break;
  }
}
console.log('done');
EOF
./target/debug/examples/run_file --dump-bc /tmp/gt/w2.js 2>&1 | head -2 | cut -c1-800
