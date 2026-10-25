#!/bin/bash
# 失敗バケットの中身を確認する (読み取り専用)。
cd /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime || exit 1
python3 - <<'PYEOF'
import io
lines = io.open('projects/software/bang-runtime/test262-log.md', encoding='utf-8').read().split('\n')
for pat in ['N !== undefined ()', 'undefined !== N ()', 'bad completion', 'First iteration: pre-yield']:
    print('===', pat)
    n = 0
    for l in lines:
        if 'FAIL' in l[:8] and pat in l:
            print('  ', l[:135])
            n += 1
            if n >= 8:
                break
    print('   (shown %d)' % n)
PYEOF
echo
echo "=== a sample test: cptn-no-dflt-match-final.js ==="
cat "$HOME/test262/test/language/statements/switch/cptn-no-dflt-match-final.js"
