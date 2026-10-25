#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
echo "--- 1: array rest with pattern ---"
printf 'const [a, ...[b, c]] = [1, 2, 3];\nconsole.log(a + b + c);\n' > /tmp/gt/r2.js
cargo run --quiet --example run_file -- /tmp/gt/r2.js 2>&1 | head -3
echo "--- 2: object rest ---"
printf 'const {x, ...rest} = {x: 1, y: 2};\nconsole.log(x);\nconsole.log(rest.y);\n' > /tmp/gt/r3.js
cargo run --quiet --example run_file -- /tmp/gt/r3.js 2>&1 | head -4
echo "--- 3: object rest pattern ---"
printf 'const {x, ...{y}} = {x: 1, y: 2};\nconsole.log(y);\n' > /tmp/gt/r4.js
cargo run --quiet --example run_file -- /tmp/gt/r4.js 2>&1 | head -3
echo "--- 4: dump object rest bc ---"
printf 'const {x, ...rest} = {x: 1, y: 2};\nconsole.log(rest.y);\n' > /tmp/gt/r5.js
./target/debug/examples/run_file --dump-bc /tmp/gt/r5.js 2>&1 | head -2 | cut -c1-500
