#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
echo "--- eval single expr ---"
cat > /tmp/gt/ev1.js <<'EOF'
console.log(eval('1 + 2'));
console.log(eval('true'));
console.log(eval('switch ("a") { default: case "a": }'));
console.log(eval('switch ("a") { default: case "a": 3; }'));
console.log(eval('var q = 5; q * 2'));
EOF
cargo run --quiet --example run_file -- /tmp/gt/ev1.js 2>&1 | head -8
echo "--- eval with stmts returns undefined ---"
cat > /tmp/gt/ev2.js <<'EOF'
const r = eval('var z = 1; z + 1;');
console.log(r);
console.log(eval('var w = 10;'));
EOF
cargo run --quiet --example run_file -- /tmp/gt/ev2.js 2>&1 | head -4
echo "--- test262 switch cases ---"
for f in cptn-b-final cptn-no-dflt-match-final cptn-b-final; do
  printf '%s: ' "$f"
  ./target/debug/examples/run_file --test264 "$HOME/test262/test/language/statements/switch/$f.js" 2>/projects/software/null
  ./target/debug/examples/run_file --test262 "$HOME/test262/test/language/statements/switch/$f.js" >/projects/software/null 2>&1 && echo OK || echo "FAIL"
done
echo "--- if/S12.5_A2 ---"
./target/debug/examples/run_file --test262 "$HOME/test262/test/language/statements/if/S12.5_A2.js" >/projects/software/null 2>&1 && echo OK || echo FAIL
