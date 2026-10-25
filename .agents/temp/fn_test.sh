#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/fn.js <<'EOF'
function foo(a, b) { return a; }
console.log(foo.name);
console.log(foo.length);
const bar = function baz() { return 1; };
console.log(bar.name);
const arrow = (x) => x;
console.log(arrow.length);
EOF
cargo run --quiet --example run_file -- /tmp/gt/fn.js 2>&1 | head -6
echo "--- switch fallthrough repro ---"
cat > /tmp/gt/sw5.js <<'EOF'
switch (1) {
  case 1:
  case 2:
    console.log('one or two');
    break;
}
console.log('end');
EOF
cargo run --quiet --example run_file -- /tmp/gt/sw5.js 2>&1 | head -3
cat > /tmp/gt/sw6.js <<'EOF'
switch (3) {
  case 1:
    console.log('one');
  case 2:
    console.log('two');
}
console.log('end2');
EOF
cargo run --quiet --example run_file -- /tmp/gt/sw6.js 2>&1 | head -4
