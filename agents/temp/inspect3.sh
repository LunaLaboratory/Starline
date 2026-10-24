#!/bin/bash
# 「yield の後に到達した」系の失敗テストが何をしているか確認する (読み取り専用)。
cd "$HOME/test262" || exit 1
echo "=== files with the message (count) ==="
grep -rl 'This code is unreachable' test/language/ | wc -l
echo "=== sample (statements/for-of) ==="
for f in $(grep -rl 'This code is unreachable' test/language/statements/for-of/ | head -3); do
  echo "--- $f"
  sed -n '1,60p' "$f"
done
