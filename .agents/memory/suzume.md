# suzume memory

- 担当: Starail Test262 ランナー (worktree test262-runner / branch test262-runner)。
- 起点: fix/function-hoisting @ ec51ca4e (2026/11/29)。
- ランタイム意味論変更禁止。ランナー/レポートのみ。
- WSL: user=nekomakura, HOME=/home/nekomakura, cargo=~/.cargo/bin/cargo, zig=~/zig-extract/zig-x86_64-linux-0.17.1/zig, test262=~/test262。

## 完了結果 (2026/11/29 19:04 JST)

- 11 カテゴリ合計: 1432 pass / 3482 fail / 7136 skip (pass rate 29.1%)。
- 最良: Proxy 55.9%, RegExp 47.6%, TypedArray 37.6%, String 35.7%, Modules 31.8%。
- 最悪: Iterator 0%, Promise 9.0%, BigInt 20.0%, Object 21.2%, Reflect 22.0%, Symbol 23.8%。
- レポート: dev/bang-runtime/reports/ (summary.md / analysis.md / 11 category md)。
- WSL DrvFS (/mnt/d) で cargo build すると I/O error。~/starail-t262 にコピーしてビルドすること。
