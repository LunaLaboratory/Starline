#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt

cat > /tmp/gt/d1.js <<'EOF'
function f(a, b = 10) { return a + b; }
console.log(f(1));
console.log(f(1, 2));
function g(a = 1, b = a + 1) { return a + b; }
console.log(g());
function h([x = 5, y = 6] = []) { return x + y; }
console.log(h());
console.log(h([1]));
function k({p = 3, q = 4} = {}) { return p * q; }
console.log(k());
console.log(k({p: 2}));
const arrow = (a = 7) => a * 2;
console.log(arrow());
const {m = 8, n = 9} = {m: 1};
console.log(m + n);
EOF
cargo run --quiet --example run_file -- /tmp/gt/d1.js 2>&1 | head -14
