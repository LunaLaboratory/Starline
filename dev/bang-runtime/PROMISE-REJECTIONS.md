# Promise rejections / AggregateError / combinators (branch promise-rejections)

`promise-gaps` の「未対応・近似」節のうち、以下を改善した。

## 1. unhandled rejection 追跡

- `PromiseState` に `handled` / `unhandled_reported` / 対応する Promise オブジェクトを保持。
- マイクロタスク checkpoint (`drain_microtasks` 末尾) で、`handled == false` な
  rejected Promise を promise id 順に検出し、理由を `unhandled_rejections` に記録。
  二重報告は `unhandled_reported` で防ぐ。
- `then` / `catch` / `finally` / `await` / resolve adoption の反応を取り付けると
  `handled = true`。報告後にハンドラが付いた場合は `handled_rejections` に記録し、
  `rejectionHandled` 相当の通知を行う。
  - `then(onFulfilled only)` は reject を派生 Promise へ転送するため元を handled とみなし、
    未処理なら**派生側だけ**が報告される (重複なし)。
- Host 向け API: `Vm::take_unhandled_rejections()` / `Vm::take_handled_rejections()`。
- JS 向けフック: `process.on("unhandledRejection", (reason, promise) => ...)` /
  `process.on("rejectionHandled", (reason, promise) => ...)`。
  リスナーは checkpoint で同期呼び出しし、リスナーが投げた例外は無視する。
- 報告キューとリスナーは GC ルートに含めた。

## 2. AggregateError の実オブジェクト化

- `Promise.any` の全 reject 時、文字列プレースホルダではなく
  `make_aggregate_error()` で生成した実際の `AggregateError` で reject する。
  - `name === "AggregateError"` / `message === "All promises were rejected"`
  - `errors`: 各 rejection 理由を**入力順**に保持 (`__errors` 配列)。
  - `instanceof AggregateError` が true。
- `Promise.any([])` も空の `errors` 配列を持つ AggregateError で reject。

## 3. combinator エッジケース

- `Promise.race([])` は従来 `[]` で fulfill していたが、仕様どおり**永久に pending** に修正。
- 反復可能でない入力 (`Promise.all(42)` / `Promise.any(null)` / `Promise.race()` など) は
  空配列として扱わず、`TypeError` で reject する (同期例外にしない)。
- iterator が例外を投げた場合も `TypeError` で reject し、残った VM 例外状態をクリア。
- `Promise.all` / `allSettled` / `any` / `race` の既存挙動 (空配列、plain value の adopt、
  最初の fulfill/reject 優先、allSettled の status オブジェクト) は維持。

## テスト

`dev/bang-runtime/crates/starail-engine/tests/promise_rejections.rs` に 16 件追加。

- 未処理/処理済み reject の追跡、遅延ハンドラ、`process.on` リスナー
- AggregateError の実体・`errors` 順序・空配列
- combinator の空入力・非反復可能入力・race の pending・allSettled

検証: `cargo test` 全 green (lib 330 + 全 integration tests)。

## 残課題

- checkpoint は `run_source` 末尾のみ。macrotask / イベントループは未実装のため、
  同一 turn 内で後から付いたハンドラの `rejectionHandled` は次回 `run_source` で検出される。
- `process.on` は `unhandledRejection` / `rejectionHandled` のみ対応 (他のイベントは無視)。
- `rejectionHandled` リスナーには理由と Promise を渡すが、追加情報 (ハンドラの種別など) は持たない。
