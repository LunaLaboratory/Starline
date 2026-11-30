> **設計記録**: 本文は `atomics-full` の設計意図を残す資料です。
> 現行の正本は [atomics-deviations.md](atomics-deviations.md) (許容逸脱マニフェスト) です。
> 本文の制約 A〜F は正本へ統合済み、G/H は仕様準拠として再分類しました。

# SharedArrayBuffer / Atomics 拡張 — `atomics-full`

対象: `starail-engine` (`crates/starail-engine/src/shared_memory.rs`, `vm.rs`, `gc.rs`)。
起点: `fix/function-hoisting` @ `392f7f30`。ブランチ/Worktree: `atomics-full`。

## 1. 基本方針

Starail の VM は **単一スレッド・単一エージェント** である。ECMA-262 の
`Atomics.wait` は別エージェントの `notify` による起床を前提とするが、本 VM には
並行エージェントも実時間タイマーも無い。したがって次の方針を取る。

- 観測できる結果 (not-equal / timed-out / notify の起床数 / Promise の解決) は
  **仕様どおり**実装する。
- 到達不能・実装不能な経路は **例外または明示的な制約** として文書化する。
- 待機は「実スリープ」ではなく **登録→起床/破棄** の状態機械として実装し、
  決定的にテストできるようにする (FIFO 順序)。

## 2. 待機状態機械 (wait / notify / waitAsync)

`shared_memory.rs` の `WaitQueues` / `Waiter` / `WaitLocation` が状態を保持する。

```text
WaitLocation = (SharedArrayBuffer id, byte offset)
Waiter       = { id, location, expected_bits, kind, timeout_ms, promise }
```

| 状態 | 遷移 |
|---|---|
| (未登録) | `waitAsync` が値一致・timeout≠0 のとき `register` し `async:true` + Promise を返す |
| Registered | `notify(t, i, count)` が先頭 `count` 件を FIFO で取り出し、Promise を `"ok"` で解決 → Woken |
| Registered | `wait` (同期) は登録直後に `cancel` し `"timed-out"` を返す → Cancelled |
| Woken / Cancelled | キューから削除済み。Promise は解決済みなので再起床されない |

- `notify` の戻り値は **実際に起床した件数** (従来は常に 0)。
- `count` 省略 / `+∞` は全件、`0` または負数は 0 件、BigInt は `TypeError`。
- 同じ `(SAB id, byte offset)` を共有する view と SAB 直接アクセスは同じキューを見る。
  ( registered shared view の `buffer` id を使うため)

### `Atomics.wait`
1. 対象・添字を検証 (不正なら `TypeError` / `RangeError`)。
2. 値が不同なら `"not-equal"`。
3. 値が一致し有限 timeout なら状態機械に登録→即時破棄し `"timed-out"`。
4. 無限 timeout は `TypeError` (制約 A)。

### `Atomics.waitAsync`
1. 不同なら `{ async:false, value:"not-equal" }`。
2. 一致し `timeout === 0` なら `{ async:false, value:"timed-out" }` (仕様どおり同期)。
3. 一致し `timeout > 0` または `+∞` なら保留 wait を登録し
   `{ async:true, value: <Promise> }` を返す。**無限 timeout を許可**するよう改善。
4. Promise は後続の `notify` が `"ok"` で解決する (`run_source` はマイクロタスクを
   ドレインするので `.then` で観測できる)。

### `Atomics.notify`
- 指定 location の保留 wait を最大 `count` 件起床させ、起床数を返す。

## 3. BigInt64 / BigUint64 Atomics

`ElementKind` に `BigInt64` / `BigUint64` (8 バイト) を追加。

- `Atomics.load / store / add / sub / and / or / xor / exchange / compareExchange`
  は要素型が BigInt なら **`Value::BigInt` を返す** (Number へ変換しない)。
- 値変換は `ToBigInt64` / `ToBigUint64` 相当 (2^64 で割った非負剰余、端数 Number は
  `TypeError`)。数値型に BigInt を混在させると `TypeError`。
- `wait` / `waitAsync` の比較はビット一致 (BigInt の SameValue 相当)。
- `Atomics.isLockFree(8)` は 64bit ホストとして `true` に変更。
- `Float32Array` / `Float64Array` の SAB view は保持するが、Atomics からは
  `TypeError` (仕様どおり float は不可)。

### SAB 上の型付き配列

`new Int32Array(sab, byteOffset, length)` / `new BigInt64Array(sab, ...)` /
`new DataView(sab, ...)` / `subarray()` が SAB を直接読み書きするようになった。
生成時に `Vm::define_shared_view` で `ElementKind` を登録するため、通常の
`arr[i]` アクセスと `Atomics.load(arr, i)` が **同じバイト列** を見る。

## 4. メモリオーダリング (近似)

ECMA-262 の Atomics 操作はすべて sequentially consistent (SeqCst)。本 VM では
`read_bits` / `write_bits` の前後で `std::sync::atomic::fence(Ordering::SeqCst)`
を呼び、SeqCst として扱う意図を明示する。単一スレッドでは実質 no-op だが、
将来マルチスレッド化するときの差し替え境界として残す。

## 5. growable SharedArrayBuffer

`new SharedArrayBuffer(length, { maxByteLength })` で growable SAB を作る。

- `growable` getter: boolean
- `maxByteLength` getter: number (非 growable は `byteLength` と同じ)
- `grow(newLength)`: 現在長以上・maxByteLength 以下なら拡張して新長を返す。
  違反は `RangeError`、非 growable に対する呼出は `TypeError`。
- 拡張時は既存バイトを保持し、追加分を 0 で埋める (`Vec::resize`)。
- `slice()` の結果は常に非 growable。

## 6. ディスクリプタ / @@toStringTag

- `SharedArrayBuffer.prototype[Symbol.toStringTag]` は getter
  (`enumerable:false, configurable:true`) で `"SharedArrayBuffer"`。
- `Atomics[Symbol.toStringTag]` はデータプロパティ
  (`writable:false, enumerable:false, configurable:false`) で `"Atomics"`。
- `byteLength` / `growable` / `maxByteLength` は非列挙アクセサ。
- `slice` / `grow` / `constructor` は非列挙・設定可能。
- `SharedArrayBuffer.isView` / `ArrayBuffer.isView` は registered shared view も認識。

## 7. 明示的な制約 (未実装 / 仕様からの逸脱)

| ID | 制約 | 理由 | 代替動作 |
|---|---|---|---|
| A | 同期 `wait` の無限 timeout は未サポート | 起床経路が無く実装するとデッドロック | `TypeError` |
| B | `wait` は実スリープしない | 決定論性と高速性 | 登録→即時 `"timed-out"` |
| C | `waitAsync` の有限 timeout はタイマー満了を自動検出しない | タイマー／イベントループが無い | `notify` による `"ok"` のみ。timeout=0 は同期 `"timed-out"` |
| D | 複数エージェント間の SAB 共有は未実装 | 単一 VM | 同一 `Rc<RefCell<Vec<u8>>>` を直接共有 |
| E | Atomics の SeqCst は fence による近似 | 実並行性が無い | 単一スレッドでは観測差なし |
| F | growable SAB の `maxByteLength` は Number のみ (2^31 上限) | 実用上の上限 | 超過は `RangeError` |
| G | grow 後の既存 view の `length` は固定 | 仕様どおり (view 生成時に決定) | 拡張分は `subarray()` 等で参照 |
| H | float typed array は SAB 上に作れるが Atomics では拒否 | 仕様どおり float は不可 | `TypeError` |

## 8. 決定的テスト

`vm.rs` の `vm::tests` に追加 (すべて時刻・スレッド非依存):

- `atomics_notify_wakes_async_waiters_deterministically`
- `atomics_notify_count_limits_and_fifo_order`
- `atomics_wait_async_infinite_timeout_is_allowed`
- `atomics_bigint64_and_biguint64_operations`
- `atomics_bigint_wait_async_notify`
- `typed_arrays_backed_by_sab_and_atomics`
- `growable_shared_array_buffer`
- `shared_array_buffer_and_atomics_descriptors_and_tags`
- `atomics_wait_async_returns_synchronous_result_objects` (更新)

`shared_memory.rs` の `tests` には `WaitQueues` の FIFO / cancel と 8 バイト
read/write の単体テストを追加。

## 9. 検証

`CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo test -j 1 --lib`:

- **391 passed / 0 failed** (起点 381 + 新規 10)。
- ビルド成果物は `dev/bang-runtime/target/` (gitignore 済み)。
