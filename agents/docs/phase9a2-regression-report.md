# Phase 9A-2 Regression Report

## 対象テスト

- Path: `test262/test/language/statements/continue/shadowing-loop-variable-in-same-scope-as-continue.js`
- (local: `/home/nekomakura/test262/test/language/statements/continue/shadowing-loop-variable-in-same-scope-as-continue.js`)

## テスト内容

```js
var count = 0;
for (let x = 0; x < 10;) {
  x++;
  count++;
  {
    let x = "hello";
    continue;
  }
}
assert.sameValue(count, 10, "The value of `count` is `10`");
```

`for` ループ変数 `x` を内側ブロックの `let x = "hello"` がシャドウイングし、
`continue` でループ継続する。期待は count == 10。

## 実行結果 (bang)

簡略化版 (count を console.log) を bang で実行したところ `1` を出力。
すなわち 1 回目の反復で inner `let x = "hello"` が outer のループ変数 `x` を
`"hello"` で上書きし、ループ条件 `x < 10` が偽 (NaN 比較) になってループが
早期終了する。assert は count !== 10 で失敗する。

## 根本原因分析

- bang の VM は Environment Chain / Block Scope をまだ導入していない (9A-2.1 で
  EnvRef/Environment 構造は入ったが、Env ごとの binding 作成・block entry/exit は未実装)。
- `let` 宣言は `store_var` 経由で既存 binding を **最も内側から検索して上書き** する。
  そのため inner `let x = "hello"` は outer ループ変数 `x` の binding を破壊的に更新し、
  シャドウイングが発生しない。
- `continue` 自体のジャンプは正しく動作している (ジャンプ先は update→top)。
  失敗は TDZ/Shadowing/Per-block TDZ の未実装によるもの。
- 9A-1 (TDZ + typeof) の変更が直接の原因ではなく、9A-1 設計 doc でも本テストを
  9A-2 で解消する候補として挙げていた。

## 判定

- 仕様準拠の失敗ではなく、実装の未完 (block scope / shadowing) による既知のギャップ。
- 9A-2.4 (TDZ/Shadowing/Per-block TDZ) で修正すべき。9C には回さない。

## 修正方針 (9A-2.4 で実施)

- `Stmt::Block` を EnterBlock + CreateBinding + body + ExitBlock にコンパイル。
- VarDecl Let/Const を CreateBinding(Uninitialized) at block entry + InitializeBinding at declaration。
- store_var を Environment chain 内側優先の SetMutableBinding に置換し、shadowing を実現。
- break/continue/return/throw で ExitBlock を経由 (finally と同様に inline)。
- Generator/Closure/GC 回帰は 9A-2.5 で検証。
