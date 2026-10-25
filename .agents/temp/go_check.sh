#!/bin/bash
# Go ホスト (bang-host) のビルド+簡易動作確認。
export PATH="$HOME/go120dist/go/bin:$PATH"
BASE=/mnt/c/Users/neko-/OneDrive/ドキュメント/GitHub/Alice-worktrees/runtime/projects/software/bang-runtime
mkdir -p /tmp/gt
cd "$BASE/go/bang-host" || exit 1
go build -a -o "$BASE/target/bang-host" . 2>&1 | tail -5
cat > /tmp/gt/gen_cli.js <<'EOF'
function* gen() { yield 1; yield 2; return 7; }
const g = gen();
console.log(g.next().value);
console.log(g.next().value);
console.log(g.next().value);
EOF
"$BASE/target/bang-host" run /tmp/gt/gen_cli.js 2>&1 | tail -4
