#!/bin/bash
# generator 系の動作確認。WSL 内で完結させる (tmp ファイルを自前で書く)。
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine
cd "$BASE" || exit 1
mkdir -p /tmp/gt

cat > /tmp/gt/ys.js <<'EOF'
function* inner() { yield 1; yield 2; return 'IN'; }
function* outer() { const r = yield* inner(); console.log('ret=' + r); yield 3; }
const g = outer();
console.log(g.next().value);
console.log(g.next().value);
console.log(g.next().value);
console.log(g.next().value);
console.log(g.next().done);
EOF

cat > /tmp/gt/ys2.js <<'EOF'
function* g() { yield* [1, 2, 3]; yield 'x'; yield* 'ab'; }
const it = g();
console.log(it.next().value);
console.log(it.next().value);
console.log(it.next().value);
console.log(it.next().value);
console.log(it.next().value);
console.log(it.next().value);
console.log(it.next().done);
EOF

cat > /tmp/gt/ys3.js <<'EOF'
function* g() { const a = yield 1; const b = yield 2; console.log('a=' + a); console.log('b=' + b); }
const it = g();
console.log(it.next().value);
console.log(it.next(10).value);
console.log(it.next(20).done);
EOF

cat > /tmp/gt/g1.js <<'EOF'
function* gen() { for (let i = 0; i < 3; i = i + 1) { yield i * 10; } }
const g = gen();
console.log(g.next().value);
console.log(g.next().value);
console.log(g.next().value);
console.log(g.next().done);
EOF

cat > /tmp/gt/g2.js <<'EOF'
function* g() {
  const arr = [];
  for (const x of [1,2,3]) { arr.push(x); }
  return arr.join(',');
}
console.log(g().next().value);
EOF

for f in "$@"; do
  echo "=== $f ==="
  cargo run --quiet --example run_file -- "/tmp/gt/$f.js" 2>&1 | head -12
done
