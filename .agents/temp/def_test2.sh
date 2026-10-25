#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/d2.js <<'EOF'
function h([x = 5, y = 6] = []) { return x + y; }
console.log(h());
console.log(h([1]));
console.log(h([1, 2]));
EOF
echo "--- h([1]) ---"
cargo run --quiet --example run_file -- /tmp/gt/d2.js 2>&1 | head -6

cat > /tmp/gt/d3.js <<'EOF'
function k({p = 3, q = 4} = {}) { return p * q; }
console.log(k());
console.log(k({p: 2}));
EOF
echo "--- k ---"
cargo run --quiet --example run_file -- /tmp/gt/d3.js 2>&1 | head -4

cat > /tmp/gt/d4.js <<'EOF'
const arrow = (a = 7) => a * 2;
console.log(arrow());
console.log(arrow(1));
EOF
echo "--- arrow ---"
cargo run --quiet --example run_file -- /tmp/gt/d4.js 2>&1 | head -4

cat > /tmp/gt/d5.js <<'EOF'
const {m = 8, n = 9} = {m: 1};
console.log(m + n);
let [q = 2, r = 3] = [];
console.log(q + r);
EOF
echo "--- destructure defaults ---"
cargo run --quiet --example run_file -- /tmp/gt/d5.js 2>&1 | head -4

cat > /tmp/gt/d6.js <<'EOF'
function F(a = 1) { this.a = a; }
const o = new F();
console.log(o.a);
EOF
echo "--- new with default ---"
cargo run --quiet --example run_file -- /tmp/gt/d6.js 2>&1 | head -3
