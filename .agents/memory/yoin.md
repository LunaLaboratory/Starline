# memory: yoin

所有者専用。他者は読まないこと。

## 2026/10/15/(utc)/05/27/55

yoin(v5)=Bang runtime generator担当。worktree runtime。作業 dev/bang-runtime/。generator完了 2026/10/15。次はTest262改善(優先: 引数既定値105件, LabeledStatement92件, 配列rest識別子のみ43件, generator for-of 23件)。

## 2026/10/15/(utc)/06/32/11

yoin(v5)=Bang runtime generator plus language feature work. worktree runtime, dev/bang-runtime/. As of 2026/10/15: generator done, test262 701 pass, tests 146 green. Next targets: Symbol.iterator iterator protocol for for-of, Object.defineProperty/getOwnPropertyDescriptor, Array.prototype methods, remaining stack-underflow cases.


- 2026/10/15 (turn): Bang! 大改修を完結し Test262 834→900 pass。代入先分割代入 (Stash/Unstash + Frame.scratch)、配列/オブジェクト spread、ビット演算、instanceof/in/void/delete、Error 階層 (call/new)、Number/String/Boolean、プロトタイプ鎖 (fn_protos/builtin_protos)、メソッド this、call/apply、nullish 参照の catch 可能 TypeError、空文字列 falsy。tests 168 green。次は完了値 (eval cptn, ~100件) が最大。
