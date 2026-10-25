#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
echo "--- A: eval in if-test + else ---"
cat > /tmp/gt/a1.js <<'EOF'
if (eval("true")) { console.log("then"); } else { console.log("else"); }
EOF
cargo run --quiet --example run_file -- /tmp/gt/a1.js 2>&1 | head -3
echo "--- B: eval in if-test + false ---"
cat > /tmp/gt/a2.js <<'EOF'
if (eval("false")) { console.log("then"); } else { console.log("else"); }
EOF
cargo run --quiet --example run_file -- /tmp/gt/a2.js 2>&1 | head -3
echo "--- C: throw new in else ---"
cat > /tmp/gt/a3.js <<'EOF'
function Foo(m) { this.m = m; }
try {
  if (false) { console.log("then"); } else { throw new Foo("x"); }
} catch (e) { console.log("caught"); }
EOF
cargo run --quiet --example run_file -- /tmp/gt/a3.js 2>&1 | head -4
echo "--- D: throw new without if ---"
cat > /tmp/gt/a4.js <<'EOF'
function Foo(m) { this.m = m; }
try { throw new Foo("x"); } catch (e) { console.log("caught"); }
EOF
cargo run --quiet --example run_file -- /tmp/gt/a4.js 2>&1 | head -4
echo "--- E: eval in if-test with throw in else ---"
cat > /tmp/gt/a5.js <<'EOF'
try {
  if (eval("true")) { } else { throw new Error("x"); }
} catch (e) { console.log("caught"); }
console.log("end");
EOF
cargo run --quiet --example run_file -- /tmp/gt/a5.js 2>&1 | head -4
