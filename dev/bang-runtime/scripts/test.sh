#!/bin/bash
# Bang! のRust側テストを実行する (WSL/Ubuntu前提)。
# 使い方: wsl -- bash projects/software/runtime/scripts/test.sh
set -e
source ~/.cargo/env
cd "$(dirname "$0")/../crates/bang-engine"
cargo test
