#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
cat > /tmp/gt/o1.js <<'EOF'
console.log(Array.isArray([1, 2]));
console.log(Array.isArray('x'));
console.log(Array.isArray({}));
const o = {a: 1, b: 2};
console.log(Object.keys(o).join(','));
console.log(Object.values(o).join(','));
const e = Object.entries(o);
console.log(e.length + ' ' + e[0].key + ' ' + e[1].value);
const t = {};
Object.assign(t, {x: 1}, {y: 2});
console.log(t.x + t.y);
const f = Object.freeze({z: 3});
console.log(f.z);
Object.defineProperty(o, 'c', {value: 9, writable: true});
console.log(o.c);
const d = Object.getOwnPropertyDescriptor(o, 'a');
console.log(d.value + ' ' + d.writable);
console.log(typeof Object.getOwnPropertyDescriptor(o, 'nope'));
console.log(Object.getOwnPropertyNames({p: 1}).length);
EOF
cargo run --quiet --example run_file -- /tmp/gt/o1.js 2>&1 | head -13
echo "--- typeof ---"
cat > /tmp/gt/o2.js <<'EOF'
console.log(typeof Array.isArray);
console.log(typeof Object.keys);
EOF
cargo run --quiet --example run_file -- /tmp/gt/o2.js 2>&1 | head -3
