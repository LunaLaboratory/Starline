# Async generator: auto-await + `yield*` over async iterables

- 作成: 2026/11/30 [crash30-18](agents/list/crash30-18.md)(v1)
- branch: `crash30/18-async-generator`, base `f986fe23`

## 目的

`async function*` の `yield` 値を自動 await し、`yield*` が async iterable
(`Symbol.asyncIterator`) を委譲できるようにする。既存の `.next()` / `.return()` /
`.throw()` が Promise を返すプロトコルは維持する。

## 実装

### 新しい Op (`src/vm.rs`, `src/compiler.rs`)

- `Op::AwaitAsyncGen`: スタック先頭を await して中断する。現在の generator が
  `is_async_gen` でなければ値をスタックへ戻して no-op。同期/非同期で共通の
  lowering を使うための実行時ガード。
- `Op::LoadAsyncResult`: 再開時に `st.sent` (await 解決値) をスタックへ積む。
  同期 generator では no-op (値は既にスタック上)。

`Op::AwaitAsyncGen` は既存の `Op::Await` と同じ中断/マイクロタスク再開経路を
共有する (Reaction::Resume / Microtask::Resume)。

### `yield` の lowering

```
<value>
AwaitAsyncGen
LoadAsyncResult
Yield          // async gen では async_pending Promise を {value, done:false} で解決
LoadSent       // yield 式の値 = 次回 .next(v) の引数
```

### `yield*` の lowering

```
%it = MakeIter(iterable)
loop:
  %res = %it.next(sent)
  AwaitAsyncGen; LoadAsyncResult   // async iterator の next() 結果を await
  StoreVar(%res)
  if (%res.done) break
  %res.value
  AwaitAsyncGen; LoadAsyncResult   // 委譲先の yield 値も await
  Yield
  LoadSent; Pop
end:
  %res.value
  AwaitAsyncGen; LoadAsyncResult
  YieldStarEnd
```

### `MakeIter` (`src/vm.rs`)

async generator 内では `Symbol.asyncIterator` (文字キー
`"Symbol(Symbol.asyncIterator)"` を含む) を優先して反復子を取得し、
`ForeignIter` に包む。無ければ従来どおり `Symbol.iterator` を使う。
generator オブジェクトは従来どおりそのまま完全委譲する。

## テスト

`crates/starail-engine/tests/async_generator_autoawait.rs`:

1. yield した Promise が自動 await される (`.next()` の結果が解決値になる)。
2. 通常の yield も従来どおり Promise プロトコルを維持する。
3. `yield*` over async iterable: next() 結果の await、sent 値の転送、
   戻り値が `yield*` 式の値になること。
4. `yield*` over async generator の完全委譲。
5. `.throw()` / `.return()` が従来どおり Promise を解決すること。
