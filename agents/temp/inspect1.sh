#!/bin/bash
# 失敗理由の実地確認用 (読み取り専用)。
cd "$HOME/test262" || exit 1
echo "=== files containing 'bad completion' ==="
grep -rl 'bad completion' test/language/statements/ | head -8
echo
f=$(grep -rl 'bad completion' test/language/statements/ | head -1)
echo "=== $f ==="
cat "$f"
echo
echo "=== assert.sameValue signature in our VM ==="
grep -n -A25 'fn assert_builtin' /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime/crates/bang-engine/src/vm.rs | head -45
