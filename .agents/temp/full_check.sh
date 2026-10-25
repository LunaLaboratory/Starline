#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime
cd "$BASE" || exit 1
echo "=== SPEC ==="
bash scripts/spec.sh 2>&1 | grep -c PASS
echo "=== E2E ==="
bash scripts/e2e.sh 2>&1 | grep -cE 'OK|PASS'
echo "=== TEST262 ==="
TEST262_DIR=~/test262 bash scripts/test262.sh 2>&1 | tail -2
