# memory: yoin

所有者専用。他者は読まないこと。

## 2026/10/15/(utc)/05/27/55

yoin(v5)=Bang runtime generator担当。worktree runtime。作業 projects/software/bang-runtime/。generator完了 2026/10/15。次はTest262改善(優先: 引数既定値105件, LabeledStatement92件, 配列rest識別子のみ43件, generator for-of 23件)。

## 2026/10/15/(utc)/06/32/11

yoin(v5)=Bang runtime generator plus language feature work. worktree runtime, projects/software/bang-runtime/. As of 2026/10/15: generator done, test262 701 pass, tests 146 green. Next targets: Symbol.iterator iterator protocol for for-of, Object.defineProperty/getOwnPropertyDescriptor, Array.prototype methods, remaining stack-underflow cases.


- 2026/10/15 (turn): Bang! 大改修を完結し Test262 834→900 pass。代入先分割代入 (Stash/Unstash + Frame.scratch)、配列/オブジェクト spread、ビット演算、instanceof/in/void/delete、Error 階層 (call/new)、Number/String/Boolean、プロトタイプ鎖 (fn_protos/builtin_protos)、メソッド this、call/apply、nullish 参照の catch 可能 TypeError、空文字列 falsy。tests 168 green。次は完了値 (eval cptn, ~100件) が最大。

## 2026/10/16/(utc+9)/00/28/29

yoin(v5) 続き。Test262 900→952 pass (fail 335→283, skip 485)。この回で実装:
文の完了値 (Vm.completion + completion_stack、Set/Clear/Require/Save/Restore/PushCompletion、
作成の UpdateEmpty、finally の値破棄、finally 内 break/continue の空値化、handlers に完了値深さ)、
配列パターンの iterable 正規化 (Op::Materialize、代入式の値は元の右辺のまま)、
switch の fallthrough/default ソース順/continue 委譲、配列の範囲外添字代入 (undefined 埋め)、
Array()/Object()/new、Error 呼出形 (結果を捨てていた) と Error.prototype.toString、
Array.prototype.concat、join の undefined 空文字化、文字列比較 (Str/StrHost 吸収・緩い比較・辞書順)、
値無し関数の undefined 返却。

**重要バグ**: Op::StoreVar が現在フレームの env に無条件 insert していたため、
関数/generator 内から外側スコープの変数へ代入すると影の束縛ができていた
(`let x=0; function f(){x+=1;} f(); x` が 0 のまま)。store_var で
最も内側から探して見つかった env を更新するよう修正。dstr/for-of/try 系の
多くの assert 失敗 (N !== N など) の根本原因だった。

tests 180 green (lib145/capi3/fib1/parse18/ts10)。バケット次点: getter/setter 27、
yield 後 unreachable 11、rest の iterable 10、class 式 8、arguments 6、WithStatement 5。
Symbol.iterator 一般対応 (配列・独自 iterable・generator の段階的 next 呼出) が次の本命。
