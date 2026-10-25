#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/fn2.js <<'EOF'
const arrow = (x) => x;
console.log('before');
console.log(arrow.length);
console.log('after');
EOF
cargo run --quiet --example run_file -- /tmp/gt/fn2.js 2>&1 | head -5
echo "rc=$?"
cat > /tmp/gt/fn3.js <<'EOF'
const arrow = (x) => x;
console.log(arrow.length);
EOF
cargo run --quiet --example run_file -- /tmp/gt/fn3.js 2>&1 | head -3
echo "--- arrow call works? ---"
cat > /tmp/gt/fn4.js <<'EOF'
const arrow = (x) => x;
console.log(arrow(5));
console.log(arrow.length);
EOF
cargo run --quiet --example run_file -- /tmp/gt/fn4.js 2>&1 | head -4
