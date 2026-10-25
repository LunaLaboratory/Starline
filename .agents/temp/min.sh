#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt
run() { echo "--- $1 ---"; printf '%s\n' "$2" > /tmp/gt/m.js; cargo run --quiet --example run_file -- /tmp/gt/m.js 2>&1 | tail -2; }
run "for-of + empty try + finally break" 'for (var x of [1]) { try { } finally { break; } }
console.log("done");'
run "for-of + try break + empty finally" 'for (var x of [1]) { try { break; } finally { } }
console.log("done");'
run "for-of + finally body only" 'for (var x of [1]) { try { } finally { console.log("f"); } }
console.log("done");'
run "for loop + try/finally break" 'for (var i = 0; i < 1; i = i + 1) { try { } finally { break; } }
console.log("done");'
run "while + try/finally break" 'var i = 0; while (i < 1) { try { } finally { break; } }
console.log("done");'
