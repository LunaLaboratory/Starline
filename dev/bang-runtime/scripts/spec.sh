#!/bin/bash
# ローカル回帰スイート (projects/software/runtime/tests/local/*.js) を実行し、
# 各ファイルの `// EXPECT:` コメントと実際の出力を比較する。
# 使い方: wsl -- bash projects/software/runtime/scripts/spec.sh
set -e
source ~/.cargo/env
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root/crates/bang-engine"
cargo build --example run_file 2>&1 | tail -1

run="$(pwd)/target/debug/examples/run_file"
cd "$root"
fail=0
for f in tests/local/*.js tests/local/*.ts; do
  [ -e "$f" ] || continue
  expected=$(sed -n 's|^//> ||p' "$f" | tr -d '\r')
  actual=$("$run" "$f" 2>&1) || fail=1
  if [ "$expected" = "$actual" ]; then
    echo "PASS $f"
  else
    echo "FAIL $f"
    echo "--- expected ---"; echo "$expected"
    echo "--- actual   ---"; echo "$actual"
    fail=1
  fi
done
exit $fail
