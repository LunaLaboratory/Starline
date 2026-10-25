#!/bin/bash
# agents/temp 内の JS をまとめて走らせる (検証用)。
set -u
cd /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine || exit 1
run="$(pwd)/target/debug/examples/run_file"
d=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/agents/temp
for f in "$@"; do
  echo "--- $f"
  timeout 5 "$run" "$d/$f" 2>&1
  echo "rc=$?"
done
