# Promise / async 準拠ギャップ (branch promise-gaps)

基準: `promise` ブランチ (a1d85a77) の初回実装で報告されたギャップ。

## 対応済み

### 1. 非同期 `finally`
- `Promise.prototype.finally(cb)` は `then` の反応として**マイクロタスク**で `cb` を呼ぶ
  (初回実装は同期的に呼んでいた)。
- `cb` が thenable を返した場合はそれを adopt し、落ち着いてから元の値/理由を伝播する。
- `cb` が例外を投げた場合は元の値/理由より `cb` の例外が優先。
- fulfill/reject の両方で同じ `cb` が呼ばれ、戻り値は無視される (素の値なら元の値/理由を素通し)。
- `cb` が呼出可能でない場合は `then(cb, cb)` と同じ素通し。

### 2. thenable adoption / 循環
- thenable の `.then(resolve, reject)` 呼出をマイクロタスクへ遅延
  (`Microtask::Thenable`)。同期呼出による順序逆転と再帰を解消。
- 同じ promise に対する二重 adoption を `thenable_resolving` でガードし、
  `resolve` / `reject` の二重呼出は無視される。
- `resolve(promise自身)` は `TypeError: Promise chaining cycle` で reject。

### 3. rejection / マイクロタスク順序
- マイクロタスクキューは FIFO。`then` / `catch` / `finally` / async 再開 / adoption を
  同一キューで処理する。
- ハンドラが投げた例外は、`last_uncaught` だけでなく `self.exception` も見て
  実際の例外値を reject 理由にする (组込みハンドラの throw も捕捉)。

### 4. `for await...of`
- AST / parser / compiler を拡張し、async function 内の `for await` は各要素を
  `await` してから本体へ渡す (配列・文字列・同期 generator・Promise の配列で動作)。
- トップレベルの `for await` もトップレベル await 機構経由で動作。

### 5. トップレベル await
- トップレベルに `Op::Await` を含むプログラムは、コンパイル済み本体を
  `<module>` の async function として起動する合成フレームで実行する。
- `await` / `try` による捕捉 / `for await` がトップレベルで動作。

## 制限 (未対応・近似)

1. **thenable プロトコルは部分対応**
   - `is_thenable` は `then` プロパティの getter が投げた例外を飲み込み、
     そのオブジェクトを「thenable でない」として fulfill する。
   - thenable の `then` が投げた例外は文字列 (`StrHost`) の reject 理由になる
     場合がある (実際の例外オブジェクトが保持されないケースがある)。
   - 相互に参照し合う thenable の cycles は検出しない
     (ネイティブ Promise の自己解決のみ検出)。無限チェーンは 200,000
     マイクロタスク上限で停止する。

2. **`for await...of` は同期イテレータのみ**
   - `Symbol.asyncIterator` / async generator は未実装。`next()` が Promise を
     返す独自の非同期イテレータはサポートしない (同期 `next()` の `.value` を await する)。
   - `break` / `return` 時のクローズは既存の同期イテレータクローズを使用する。
   - `forin` (反復子スタック) は VM 全体の状態のため、中断中の `for await` と
     別マイクロタスクの for-of が同時に走るケースは未検証。

3. **トップレベル await のスコープ**
   - トップレベル宣言は通常のトップレベルと同じく合成環境 (`new_env()`) に置かれ、
     グローバルオブジェクトのプロパティにはならない (既存挙動と同一)。
   - モジュール本体の Promise は生成されるが外部へ公開されない。
   - `import` / `export` 自体は未実装のため、ES module の評価順序は扱わない。
   - 実装検知はトップレベル命令列の `Op::Await` 走査であり、
     入れ子関数のみが `await` を持つ場合は通常経路のまま。

4. **unhandled rejection / イベントループ**
   - 未処理 reject の追跡・警告は未実装 (reject はサイレントに破棄されうる)。
   - マイクロタスクは各 `run_source` 末尾で drain するのみ。macrotask /
     イベントループは未実装のため、`setTimeout` 等非同期 API との順序は保証しない。
   - `AggregateError` は文字列プレースホルダであり、実際の Error オブジェクトではない
     (`Promise.any` の全 reject 時)。

## テスト

`dev/bang-runtime/crates/starail-engine/tests/promise.rs` に 18 件の焦点テストを追加
(全 30 件 green)。`cargo test` 全体も green (275 lib + 他の結合テスト)。
