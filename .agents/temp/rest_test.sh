#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/r1.js <<'EOF'
const [a, ...[b, c]] = [1, 2, 3];
console.log(a + b + c);
const [d, ...[e]] = [4, 5, 6];
console.log(d + e);
const {x, ...rest} = {x: 1, y: 2, z: 3};
console.log(x + rest.y + rest.z);
function f([p, ...q]) { return p + q.length; }
console.log(f([7, 8, 9]));
const [i = 1, ...j] = [];
console.log(i + j.length);
EOF
cargo run --quiet --example run_file -- /tmp/gt/r1.js 2>&1 | head -8
echo "--- test262 rest tests ---"
n=0; ok=0
for f in $HOME/test262/test/language/statements/try/dstr/ary-ptrn-rest-*.js; do
  n=$((n+1))
  if ./target/debug/examples/run_file --test262 "$f" >/projects/software/null 2>&1; then ok=$((ok+1)); fi
done
echo "rest tests: $ok / $n"
