#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime
cd "$BASE" || exit 1
echo "=== cargo test (all) ==="
(cd crates/bang-engine && cargo test 2>&1 | grep -E 'test result' | head -8)
echo "=== spec.sh ==="
bash scripts/spec.sh 2>&1 | grep -c PASS
echo "=== e2e.sh ==="
bash scripts/e2e.sh 2>&1 | grep -cE 'OK|PASS'
echo "=== Go host build + run ==="
export PATH="$HOME/go120dist/go/bin:$PATH"
(cd go/bang-host && go build -a -o "$BASE/target/bang-host" . 2>&1 | tail -2)
mkdir -p /tmp/gt
cat > /tmp/gt/final.js <<'EOF'
function* gen() {
  yield 1;
  const r = yield* [2, 3];
  return r;
}
for (const v of gen()) { console.log(v); }
function f(a, b = a + 1, [c = 5] = []) { return a + b + c; }
console.log(f(1));
console.log(Array.isArray([1]) + ' ' + Object.keys({x: 1}).join(','));
LBL: for (let i = 0; i < 3; i = i + 1) {
  for (let j = 0; j < 3; j = j + 1) {
    if (j > 0) { break LBL; }
    console.log('i=' + i + ' j=' + j);
  }
}
do { console.log('once'); } while (false);
console.log((1, 2, 3));
console.log(eval('7 * 6'));
EOF
"$BASE/target/bang-host" run /tmp/gt/final.js 2>&1 | head -12
