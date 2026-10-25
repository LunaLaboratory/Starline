#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
echo "--- do-while ---"
cat > /tmp/gt/dw.js <<'EOF'
var i = 0;
do { i = i + 1; console.log(i); } while (i < 3);
var j = 10;
do { j = j + 1; } while (false);
console.log(j);
do { break; } while (true);
console.log('break ok');
var k = 0;
do { k = k + 1; if (k < 3) { continue; } } while (k < 5);
console.log(k);
EOF
cargo run --quiet --example run_file -- /tmp/gt/dw.js 2>&1 | head -8
echo "--- comma operator ---"
cat > /tmp/gt/cs.js <<'EOF'
console.log((1, 2));
var a = 0;
console.log((a = 5, a + 1));
let b = (1, 2, 3);
console.log(b);
EOF
cargo run --quiet --example run_file -- /tmp/gt/cs.js 2>&1 | head -5
