#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/lb.js <<'EOF'
outer: for (let i = 0; i < 3; i = i + 1) {
  for (let j = 0; j < 3; j = j + 1) {
    if (j === 2) { break outer; }
    console.log(i + ':' + j);
  }
}
console.log('after');
let n = 0;
lbl: while (true) {
  n = n + 1;
  if (n > 2) { break lbl; }
  console.log('n=' + n);
}
console.log('n final=' + n);
let m = 0;
cont: for (let a = 0; a < 3; a = a + 1) {
  for (let b = 0; b < 3; b = b + 1) {
    if (b === 1) { continue cont; }
    m = m + 1;
  }
}
console.log('m=' + m);
EOF
cargo run --quiet --example run_file -- /tmp/gt/lb.js 2>&1 | head -12
