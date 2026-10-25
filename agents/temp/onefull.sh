#!/bin/bash
# 個別の Test262 ファイルの出力を全部見る (読み取り専用の検証)。
# 使い方: bash agents/temp/onefull.sh <test262 相対パス>
set -u
cd /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine || exit 1
run="$(pwd)/target/debug/examples/run_file"
for f in "$@"; do
  echo "===== $f"
  out=$(timeout 10 "$run" --test262 "$HOME/test262/$f" 2>&1)
  echo "rc=$? (${#out} bytes)"
  printf '%s\n' "$out"
done
