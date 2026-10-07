#!/bin/bash
# Bang! のE2E検証: Rust(staticlib) と Go Host(cgo) の両経路で examples/*.js を実行して一致を比べる。
# 前提: WSL/Ubuntu に rustup と Go があること (Go は ~/go120dist/go/bin を参照)。
# 使い方: wsl -- bash dev/runtime/scripts/e2e.sh
set -e
source ~/.cargo/env
export PATH="$HOME/go120dist/go/bin:$PATH"
root="$(cd "$(dirname "$0")/.." && pwd)"

cd "$root/crates/bang-engine"
cargo build --release
cargo build --example run_file

cd "$root/go/bang-host"
# cgo でリンクする静的libの変更がGoのビルドキャッシュに反映されないことがあるため、
# 毎回フルリビルド (-a) する。go clean -cache だけでは追従しないケースがあった。
go clean -cache
go build -a -o bang .

cd "$root"
fail=0
for f in examples/*.js examples/*.ts; do
  [ -e "$f" ] || continue
  # hostfs.js は Go Host 経由の platform 呼び出し (fs/process/http) を使うため、
  # Rust 側 StdHost との挙動一致を取る対象から外す (Rust側では Undefined になる)。
  if [ "$f" = "examples/hostfs.js" ]; then
    continue
  fi
  echo "=== $f ==="
  a=$(crates/bang-engine/target/debug/examples/run_file "$f" 2>&1) || fail=1
  b=$(go/bang-host/bang run "$f" 2>&1) || fail=1
  if [ "$a" = "$b" ]; then
    echo "OK (両経路一致)"
    echo "$a" | sed 's/^/    /'
  else
    echo "MISMATCH"
    echo "--- cargo ---"; echo "$a"
    echo "--- bang  ---"; echo "$b"
    fail=1
  fi
done
exit $fail
