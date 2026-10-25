#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/pd.js <<'EOF'
function f(a, b = 10) { return a + b; }
console.log(f(1));
EOF
printf 'function f(a, b = 10) { return a + b; }\nconsole.log(f(1));\n' > /tmp/gt/pd2.js
echo "--- dump with cat-written file ---"
./target/debug/examples/run_file --dump-bc /tmp/gt/pd.js 2>&1 | head -1 | cut -c1-700
echo "--- dump with printf-written file ---"
./target/debug/examples/run_file --dump-bc /tmp/gt/pd2.js 2>&1 | head -1 | cut -c1-700
