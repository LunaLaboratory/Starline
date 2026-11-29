> **SUPERSEDED (廃止) — 2026/11/30**: 本文は旧 `atomics-wait` 期の意味論
> (`Atomics.notify` が常に `0` / `waitAsync` が常に同期結果) を記述したもので、**現行コードと一致しません**。
> 正本は [atomics-deviations.md](atomics-deviations.md) (単一スレッド VM の許容逸脱マニフェスト)、
> 設計記録は [atomics-full.md](atomics-full.md) を参照してください。以下は履歴参照用に残します。

# Atomics.wait / notify / waitAsync — シングルスレッド VM での意味論 (旧)

対象: `projects/software/bang-runtime` (Starail) の `starail-engine`。
実装: `src/vm.rs` の `shared_builtin` / `atomics_timeout` / `atomics_same_value` /
`atomics_expected_number` / `atomics_wait_async_result`、`src/gc.rs` の `Builtin` 3 種。

## 1. 基本方針

Starail の VM は現状 **単一スレッド・単一エージェント** である。ECMA-262 の
`Atomics.wait` は「別エージェントの `Atomics.notify` による起床」を前提にしているが、
起床を発生させられる並行エージェントが存在しない。したがって本実装は
「決定的に観測できる結果だけを正しく返し、到達不能な経路は明示的に拒否または
制約として文書化する」という方針を取る。

- 待ち (`wait`) は **実スリープしない**。有限 timeout の最終結果は仕様どおり
  `"timed-out"` であり、起床経路が無いので即時に返しても観測結果は同じ。
- 起床 (`notify`) は常に `0` を返す (待機キューが存在しない)。
- 非同期待ち (`waitAsync`) は同期解決 (`async: false`) の結果オブジェクトのみを返す。

## 2. 各メソッドの返り値

### `Atomics.wait(target, index, value, timeout = +∞)`

1. `target` / `index` を `atomics_slot` で検証する (不正なら `TypeError` /
   `RangeError`)。`value` の BigInt は `TypeError`。
2. `timeout` を `ToIntegerOrInfinity` 相当で解釈する。省略時/
   `undefined` は `+∞`、`NaN` と負数は `0`、小数は切捨て、BigInt は `TypeError`。
3. 現在値と `value` を `SameValue` (数値) で比較し、**不同なら即 `"not-equal"`**。
   (この経路は timeout が無限でも例外にならない。仕様の順序に合わせている。)
4. 値が等しい場合:
   - 有限 timeout → `"timed-out"` (即時)。
   - 無限 timeout → `TypeError` を投げる (§4 制約 A)。

### `Atomics.notify(target, index, count = +∞)`

1. `target` / `index` を検証し、`count` の BigInt を `TypeError` にする。
2. 常に数値 `0` を返す。`count` の値は起床先が無いため利用しない。

### `Atomics.waitAsync(target, index, value, timeout = +∞)`

1. `wait` と同じ検証・比較を行う。
2. 値が不同なら `{ async: false, value: "not-equal" }`。
3. 値が等しく有限 timeout なら `{ async: false, value: "timed-out" }`。
4. 無限 timeout は `TypeError` (§4 制約 A)。

結果オブジェクトは 2 自身のプロパティ `async` (boolean) と `value` (string) を持つ。

## 3. 共有メモリの扱い

既存の Atomics 基盤 (`shared_memory.rs`) をそのまま利用する。

- `SharedArrayBuffer` を `Uint8` ビューとして扱う (型付き配列が無い時代の
  フォールバック)。
- `Vm::define_shared_view` で登録された型付き配列ビューがあれば、その
  `(bytes, byte_offset, elements, kind)` を優先する。待機メソッドも
  `atomics_slot` を共有しているため、同じ添字・要素幅の規則が適用される。

## 4. 明示的な制約 (未実装 / 仕様からの逸脱)

| ID | 制約 | 理由 | 代替動作 |
|---|---|---|---|
| A | 無限 timeout の待ち (`"ok"` を待つ無期限ブロック) は未サポート | シングルスレッドで起床経路が無く、実装するとデッドロックする | `TypeError` を投げる |
| B | `Atomics.notify` は待機スを起こさない | 並行エージェント／待機キューが無い | 常に `0` |
| C | `waitAsync` が `async: true` + `Promise` を返す経路は未実装 | 非同期起床イベントを生成する仕組みが無い | 常に同期結果 (`async: false`) |
| D | 実時間スリープは行わない | 決定論的テストと高速性を優先。結果は有限 timeout で同一 | 即時に `"timed-out"` |
| E | 整数型の制限 (仕様は `Int32Array` / `BigInt64Array` のみ許可) を強制しない | 基盤が `Uint8` フォールバックを提供しており、全 `ElementKind` で同じ規則を適用 | `SharedArrayBuffer` と登録済み view を受け付ける |
| F | 非共有 `ArrayBuffer` 上のビューは `TypeError` (仕様は `wait` が `"not-equal"` / `notify` が `0`) | 基盤 `atomics_target` が SAB のみを対象にしている | 型エラーで失敗 |
| G | AgentCluster / cross-agent の SAB 同一性・メモリモデル (SeqCst の可視性) は未実装 | 単一 VM 内で `Rc<RefCell<Vec<u8>>>` を直接共有 | 同一 `Rc` をクローンして共有 (基盤のセマンティクス) |

## 5. 決定的テスト

`src/vm.rs` の `vm::tests` に 6 件追加 (いずれも時刻・スレッドに依存しない):

- `atomics_wait_deterministic_results` — not-equal / timed-out (有限・負 timeout)
- `atomics_wait_timeout_edge_cases` — 省略時 +∞ の TypeError、NaN・小数・Infinity
- `atomics_notify_always_returns_zero` — count 各値・BigInt・不正 target・範囲外
- `atomics_wait_async_returns_synchronous_result_objects` — オブジェクト形状
- `atomics_wait_and_notify_errors` — BigInt 混在・不正 target・範囲外
- `atomics_wait_notify_via_registered_typed_array_view` — `define_shared_view` 経路

## 6. 検証

- `cargo test` (crate `starail-engine`): **lib 345 passed / 0 failed**、全 integration
  targets green。
- ビルド成果物は D: ドライブの空き枯渇を避けるため `CARGO_TARGET_DIR` を C: の一時
  ディレクトリに設定して実行した (ソース・リポジトリ自体の変更はなし)。
