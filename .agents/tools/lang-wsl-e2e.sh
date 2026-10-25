#!/bin/sh
# Lang WSL内フルE2E検証。
# 使い方 (Windows側から): wsl -- sh /mnt/c/.../.agents/tools/lang-wsl-e2e.sh
# 内容: cargo test → emit-llvm → llvmlite verify/object → gcc link → interpと一致確認。
set -e
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
LANG_DIR="$REPO/projects/software/lang-language/langc"
CARGO="${CARGO:-$HOME/.cargo/bin/cargo}"
OBJ="${LANG_E2E_OBJ:-$HOME/langobj}"

if [ ! -x "$CARGO" ]; then
  echo "cargo not found at $CARGO (WSLにrustupを導入してください)" >&2
  exit 2
fi
mkdir -p "$OBJ"
cd "$LANG_DIR"

echo "== cargo test =="
"$CARGO" test 2>&1 | grep -E "^test result|FAILED" || true

echo "== emit-llvm =="
for n in hello own point result fib show par enum enum_generic; do
  "$CARGO" run --quiet -- --emit-llvm "examples/$n.lang" >/projects/software/null
done

echo "== verify+object =="
python3 "$REPO/.agents/tools/lang-wsl-check.py" "$OBJ"

echo "== native vs interp =="
# 逐次の例は出力順まで比較する。par は並列実行のため順序不定なので sort して比較する。
FAIL=0
for n in hello own point result fib show enum enum_generic; do
  gcc -O2 -pthread "$OBJ/$n.o" runtime/lang_rt.c -o "$OBJ/$n" 2>/projects/software/null
  NATIVE=$("$OBJ/$n")
  INTERP=$("$CARGO" run --quiet -- --run "examples/$n.lang" 2>/projects/software/null | tail -n +3)
  if [ "$NATIVE" = "$INTERP" ]; then
    echo "$n: MATCH"
  else
    echo "$n: MISMATCH"
    echo "--- native ---"; echo "$NATIVE"
    echo "--- interp ---"; echo "$INTERP"
    FAIL=1
  fi
done
for n in par; do
  gcc -O2 -pthread "$OBJ/$n.o" runtime/lang_rt.c -o "$OBJ/$n" 2>/projects/software/null
  "$OBJ/$n" | sort > "$OBJ/$n.native.sorted"
  "$CARGO" run --quiet -- --run "examples/$n.lang" 2>/projects/software/null | tail -n +3 | sort > "$OBJ/$n.interp.sorted"
  if diff -q "$OBJ/$n.native.sorted" "$OBJ/$n.interp.sorted" > /projects/software/null; then
    echo "$n: MATCH (sorted, parallel)"
  else
    echo "$n: MISMATCH"
    diff "$OBJ/$n.native.sorted" "$OBJ/$n.interp.sorted" | head -20
    FAIL=1
  fi
done
[ "$FAIL" = 0 ] && echo "ALL OK" || exit 1
