#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cp "$HOME/test262/test/language/statements/if/S12.5_A2.js" /tmp/gt/t1.js
echo "--- exact file ---"
cargo run --quiet --example run_file -- /tmp/gt/t1.js 2>&1 | head -3
cat > /tmp/gt/t2.js <<'EOF'
if (eval("true")) {
} else {
    throw new Test262Error('#1: oops');
}
EOF
echo "--- simplified ---"
cargo run --quiet --example run_file -- /tmp/gt/t2.js 2>&1 | head -3
cat > /tmp/gt/t3.js <<'EOF'
if (eval("true")) {
}
console.log("done");
EOF
echo "--- no else ---"
cargo run --quiet --example run_file -- /tmp/gt/t3.js 2>&1 | head -3
echo "--- dump ---"
./target/debug/examples/run_file --dump-bc /tmp/gt/t3.js 2>&1 | head -3 | cut -c1-400
