#!/bin/bash
# 直前コミットの test262 ログと現行ログを比較する (読み取り専用)。
cd /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime || exit 1
OLD=agents/temp/old-log.md
NEW=projects/software/bang-runtime/test262-log.md
echo "old fails: $(grep -c '^- FAIL' $OLD)  new fails: $(grep -c '^- FAIL' $NEW)"
echo
echo "=== スタック不足: old ==="
grep '^- FAIL' $OLD | grep 'スタック不足' | head -8
echo "=== スタック不足: new ==="
grep '^- FAIL' $NEW | grep 'スタック不足' | head -8
echo
echo "=== 新たに失敗したテスト (old pass -> new fail) ==="
grep '^- FAIL' $OLD | sed 's/^- FAIL //; s/:.*//' | sort > /tmp/of.txt
grep '^- FAIL' $NEW | sed 's/^- FAIL //; s/:.*//' | sort > /tmp/nf.txt
comm -13 /tmp/of.txt /tmp/nf.txt | head -40
echo "(count: $(comm -13 /tmp/of.txt /tmp/nf.txt | wc -l))"
echo
echo "=== 新たに通ったテスト (old fail -> new pass) ==="
comm -23 /tmp/of.txt /tmp/nf.txt | head -40
echo "(count: $(comm -23 /tmp/of.txt /tmp/nf.txt | wc -l))"
