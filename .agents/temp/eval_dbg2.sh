#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
echo "--- A: switch in eval (single-quoted with escapes) ---"
printf "console.log(eval('switch (\"a\") { default: case \"a\": 7; }'));\n" > /tmp/gt/e1.js
cat /tmp/gt/e1.js
cargo run --quiet --example run_file -- /tmp/gt/e1.js 2>&1 | head -3
echo "--- B: plain switch value ---"
printf "const r = (function () { switch (\"a\") { default: case \"a\": 7; } })();\nconsole.log(r);\n" > /tmp/gt/e2.js
cargo run --quiet --example run_file -- /tmp/gt/e2.js 2>&1 | head -3
echo "--- C: switch stmt alone ---"
printf "switch (\"a\") { default: case \"a\": 7; }\nconsole.log('ok');\n" > /tmp/gt/e3.js
cargo run --quiet --example run_file -- /tmp/gt/e3.js 2>&1 | head -3
echo "--- D: eval of a simple object literal ---"
printf "console.log(eval('({a: 1}).a'));\n" > /tmp/gt/e4.js
cargo run --quiet --example run_file -- /tmp/gt/e4.js 2>&1 | head -3
echo "--- E: eval with a semicolon + expr ---"
printf "console.log(eval('1; 2'));\n" > /tmp/gt/e5.js
cargo run --quiet --example run_file -- /tmp/gt/e5.js 2>&1 | head -3
