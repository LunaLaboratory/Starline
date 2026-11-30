#!/usr/bin/env bash
set -euo pipefail

# Full Cargo regression for ES2022 verification.
# Mandated low-memory / deterministic build settings.
# Usage: bash scripts/es2022-regression.sh [extra cargo test args...]
#   T262_SLOT  override slot script path
#   T262_TARGET_DIR override CARGO_TARGET_DIR

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ENGINE_DIR="$ROOT/dev/bang-runtime/crates/starail-engine"
SLOT="${T262_SLOT:-/mnt/e/starail/worktrees/integration-round2/agents/temp/crash30_cargo_slot.sh}"
TARGET_DIR="${T262_TARGET_DIR:-/mnt/e/starail-target-es2022-regression}"

if [ ! -f "$SLOT" ]; then
  echo "slot script not found: $SLOT" >&2
  exit 2
fi
if [ ! -d "$ENGINE_DIR" ]; then
  echo "engine dir not found: $ENGINE_DIR" >&2
  exit 2
fi

export CARGO_TARGET_DIR="$TARGET_DIR"
export CARGO_BUILD_JOBS=1
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_INCREMENTAL=0

echo "== es2022-regression =="
echo "date: $(date -u '+%Y/%m/%d/(utc)/%H/%M/%S')"
echo "root: $ROOT"
echo "engine: $ENGINE_DIR"
echo "slot: $SLOT"
echo "CARGO_TARGET_DIR=$CARGO_TARGET_DIR"
echo "CARGO_BUILD_JOBS=$CARGO_BUILD_JOBS CARGO_PROFILE_DEV_DEBUG=$CARGO_PROFILE_DEV_DEBUG CARGO_INCREMENTAL=$CARGO_INCREMENTAL"
echo "cargo test -j 1 --no-fail-fast $*"
echo

cd "$ENGINE_DIR"
bash "$SLOT" cargo test -j 1 --no-fail-fast "$@"
