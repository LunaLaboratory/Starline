#!/bin/bash
# 失敗バケットの中身を確認する (読み取り専用)。
cd /mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime || exit 1
python3 - <<'PYEOF'
import io
lines = io.open('projects/software/bang-runtime/test262-log.md', encoding='utf-8').read().split('\n')
for pat in ['N !== N ()', 'undefined !== N ()', 'N !== N (Value is retrieved)', '(no bang error)', 'スタック不足']:
    print('===', pat)
    n = 0
    for l in lines:
        if 'FAIL' in l[:8] and pat in l:
            print('  ', l[:140])
            n += 1
            if n >= 10:
                break
    print('   (shown %d)' % n)
PYEOF
