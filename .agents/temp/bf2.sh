#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/bf.js <<'EOF'
for (const x of [1, 2, 3]) {
  try {
    break;
  } finally {
  }
}
console.log('done');
EOF
echo "--- break in try-finally inside for-of ---"
cargo run --quiet --example run_file -- /tmp/gt/bf.js 2>&1 | head -4
cat > /tmp/gt/bf2.js <<'EOF'
for (const x of [1, 2, 3]) {
  try {
    break;
  } finally {
    console.log('fin');
  }
}
console.log('done');
EOF
echo "--- with finally body ---"
cargo run --quiet --example run_file -- /tmp/gt/bf2.js 2>&1 | head -6
cat > /tmp/gt/bf3.js <<'EOF'
for (var i = 0; i < 3; i = i + 1) {
  try {
    break;
  } finally {
    console.log('fin');
  }
}
console.log('done');
EOF
echo "--- for loop version ---"
cargo run --quiet --example run_file -- /tmp/gt/bf3.js 2>&1 | head -6
