#!/bin/bash
# 個別の Test262 ファイルを走らせて合否を確認する (読み取り専用の検証)。
# 使い方: bash agents/temp/one.sh <test262 相対パス> [...]
set -u
cd /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine || exit 1
run="$(pwd)/target/debug/examples/run_file"
for f in "$@"; do
  out=$(timeout 10 "$run" --test262 "$HOME/test262/$f" 2>&1)
  rc=$?
  if [ $rc -eq 0 ]; then
    echo "PASS  $f"
  else
    echo "FAIL  $f  -> $(echo "$out" | head -1)"
  fi
done
