#!/bin/bash
sed -n '25,60p' "$HOME/test262/test/language/statements/for-of/break-from-finally.js"
echo "=== minimal repro ==="
cat > /tmp/gt/bf.js <<'EOF'
for (const x of [1, 2, 3]) {
  try {
    break;
  } finally {
  }
}
console.log('done');
EOF
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
cargo run --quiet --example run_file -- /tmp/gt/bf.js 2>&1 | head -4
