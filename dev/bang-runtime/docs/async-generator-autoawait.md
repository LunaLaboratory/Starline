# Async generator: auto-await + `yield*` over async iterables

- 作成: 2026/11/30 [crash30-18](agents/list/crash30-18.md)(v1)
- branch: `crash30/18-async-generator`, base `f986fe23`

## 目的

`async function*` の `yield` 値を自動 await し、`yield*` が async iterable
(`Symbol.asyncIterator`) を委譲できるようにする。既存の `.next()` / `.return()` /
`.throw()` が Promise を返すプロトコルは維持する。

## 実装

### 新しい Op (`src/vm.rs`, `src/compiler.rs`)

- `Op::AwaitAsyncGen`: スタック先頭の値を解決して積み直す。現在の generator が
  `is_async_gen` でなければ no-op (値はそのまま)。
  - Promise でない / 既に解決済み: マイクロタスクを挟まず解決値を積む。
    そのため `.throw()` / `.return()` の再開経路や同期 generator の
    lowering を乱さない。
  - pending Promise: `Reaction::Resume` を登録して中断する。再開時にこの
    命令を再実行できるよう frame の `ip` を戻し、スタックに `Value::Hole`
    プレースホルダを置く。再実行時に `st.sent` (解決値) へ置き換える。

### `yield` の lowering

```
<value>
AwaitAsyncGen   // async gen では先に解決値へ置き換える (同期では no-op)
Yield           // async gen では async_pending Promise を {value, done:false} で解決
LoadSent        // yield 式の値 = 次回 .next(v) の引数
```

### `yield*` の lowering

```
%it = MakeIter(iterable)
loop:
  %res = %it.next(sent)
  AwaitAsyncGen              // async iterator の next() 結果 Promise を解決
  StoreVar(%res)
  if (%res.done) break
  %res.value
  AwaitAsyncGen              // 委譲先の yield 値も自動 await
  Yield
  LoadSent; Pop
end:
  %res.value
  AwaitAsyncGen
  YieldStarEnd
```

### `MakeIter` (`src/vm.rs`)

async generator 内では `Symbol.asyncIterator` (文字キー
`"Symbol(Symbol.asyncIterator)"` を含む) を優先して反復子を取得する。
得た async iterator は **`ForeignIter` で包まずそのまま使う**。包むと
`generator_next()` が `next()` の Promise を `{value: undefined, done: false}`
に分解してしまい、lowering 側の await が元の Promise を見失うため。
同期 iterator は従来どおり `ForeignIter` に包む。generator オブジェクトは
そのまま完全委譲する。

## テスト

`crates/starail-engine/tests/async_generator_autoawait.rs`:

1. yield した Promise が自動 await される (`.next()` の結果が解決値になる)。
2. 通常の yield も従来どおり Promise プロトコルを維持する。
3. `yield*` over async iterable: next() 結果の await、sent 値の転送、
   戻り値が `yield*` 式の値になること。
4. `yield*` over async generator の完全委譲。
5. `.throw()` / `.return()` が従来どおり Promise を解決すること。
