#!/bin/bash
# RPi4 (aarch64) 向けビルド確認。
# WSL上でクロスコンパイルし、RPi4へ渡す aarch64 の静的lib/バイナリを作る手順の確認。
# 使い方: wsl -- bash projects/software/runtime/scripts/arm64-check.sh
set -e
source ~/.cargo/env
root="$(cd "$(dirname "$0")/.." && pwd)"

if ! rustup target list --installed | grep -q aarch64-unknown-linux-gnu; then
  rustup target add aarch64-unknown-linux-gnu
fi

cd "$root/crates/bang-engine"
# 型検査のみ (リンク不要)。実機では RPi4 側で gcc を使う想定。
cargo check --target aarch64-unknown-linux-gnu
echo "aarch64 check OK"
