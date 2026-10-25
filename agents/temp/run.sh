#!/bin/bash
# 使い捨てビルド/テストランナー (再生成可能)。出力はリポジトリ内のファイルへ書く。
# 使い方: wsl -- bash /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/agents/temp/run.sh test
set -u
ROOT=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime
LOG="$ROOT/agents/temp/out.log"
source ~/.cargo/env
cd "$ROOT/projects/software/bang-runtime/crates/bang-engine" || exit 1
case "${1:-test}" in
  test) cargo test "$@" > "$LOG" 2>&1 ;;
  build) cargo build > "$LOG" 2>&1 ;;
  *) cargo "$@" > "$LOG" 2>&1 ;;
esac
echo "exit=$?" >> "$LOG"
tail -n 40 "$LOG" | tr -d '\r' | iconv -f utf-8 -t ascii//translit
