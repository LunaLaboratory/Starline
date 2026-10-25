#!/bin/bash
source ~/.cargo/env
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime
cd "$BASE" || exit 1
cargo build --release 2>&1 | tail -2
ls -la "$BASE/target/release/" | grep -E 'bang_engine' | head -3
