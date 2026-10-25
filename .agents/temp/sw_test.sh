#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
echo "--- switch bc ---"
printf 'switch ("a") { default: case "a": 3; }\n' > /tmp/gt/sw.js
./target/debug/examples/run_file --dump-bc /tmp/gt/sw.js 2>&1 | head -2 | cut -c1-600
echo "--- switch as value (statement) ---"
printf 'let r = 0;\nswitch ("a") { default: case "a": 3; }\nconsole.log(1);\n' > /tmp/gt/sw2.js
cargo run --quiet --example run_file -- /tmp/gt/sw2.js 2>&1 | head -3
echo "--- empty switch ---"
printf 'switch ("a") { default: case "a": }\nconsole.log(2);\n' > /tmp/gt/sw3.js
cargo run --quiet --example run_file -- /tmp/gt/sw3.js 2>&1 | head -3
echo "--- if eval ---"
printf 'if (eval("true")) { console.log("yes"); } else { console.log("no"); }\n' > /tmp/gt/sw4.js
cargo run --quiet --example run_file -- /tmp/gt/sw4.js 2>&1 | head -3
echo "--- test262 if file ---"
./target/debug/examples/run_file --test262 "$HOME/test262/test/language/statements/if/S12.5_A2.js" 2>&1 | head -3
