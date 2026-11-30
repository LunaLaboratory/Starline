# Atomics / SharedArrayBuffer — 単一スレッド VM の許容逸脱マニフェスト (正本)

対象: `starail-engine` (`dev/bang-runtime/crates/starail-engine/src/{vm.rs,shared_memory.rs,gc.rs}`)
基準: ECMA-262 の Atomics / SharedArrayBuffer 仕様
状態: **本文が atomics 系の正本**。実装と回帰テストの対応を本文で管理する。

| 文書 | 状態 |
|---|---|
| `atomics-deviations.md` (本文) | 正本。許容逸脱とテスト対応の唯一の根拠 |
| `atomics-full.md` | 設計記録 (WaitQueues / BigInt / growable SAB の設計意図)。本文と衝突する場合は本文を優先 |
| `atomics-wait-semantics.md` | **superseded (廃止)**。旧 `atomics-wait` 期の意味論 (`notify` 常に 0 / `waitAsync` 常に同期) を記述しており現行コードと一致しない |

基準実装: `fa1d97c3` (branch `crash31/19-atomics-deviation` の起点)。実装系統は `atomics-full` 系。

## 1. 前提

Starail の VM は **単一スレッド・単一エージェント** であり、並行エージェントも実時間タイマーも存在しない。
ECMA-262 の `Atomics.wait` は別エージェントの `notify` による起床を前提とするが、本 VM ではその経路を
現実的に作れない。したがって次の方針を取る。

- 決定的に観測できる結果 (`not-equal` / `timed-out` / `notify` の起床数 / Promise の解決) は仕様どおり返す。
- 到達不能・実装不能な経路は例外または明示的な制約として本文に集約する。
- 待機は実スリープではなく `shared_memory::WaitQueues` による登録→起床/破棄の状態機械として実装し、
  FIFO 順序で決定的にテストできるようにする。

## 2. 現行の観測挙動 (実装の要約)

### `Atomics.wait(target, index, value, timeout = +∞)`

1. `target` / `index` を `atomics_slot` で検証 (不正なら `TypeError` / `RangeError`)。BigInt 混在は `TypeError`。
2. `timeout` は `ToIntegerOrInfinity` 相当。省略/`undefined` は `+∞`、`NaN`/負数は `0`、小数は切捨て、BigInt は `TypeError`。
3. 現在値と `value` を SameValue (数値) / ビット一致 (BigInt) で比較し、不同なら即 `"not-equal"`。
4. 一致 + 有限 timeout → 待機を登録して直ちに `cancel` し `"timed-out"` (実スリープなし)。
5. 一致 + 無限 timeout → `TypeError` (逸脱 A)。

### `Atomics.notify(target, index, count = +∞)`

1. `target` / `index` を検証。`count` の BigInt は `TypeError`。
2. `count`: 省略/`+∞` は全件、`0`/負/`NaN` は 0 件、小数は切捨て。
3. 同一 `(SAB id, byte offset)` の保留待機を FIFO で最大 `count` 件起床させ、対応する Promise を
   `"ok"` で解決する。戻り値は **実際に起床した件数** (旧ドキュメントの「常に 0」は廃止)。
4. registered shared view と SAB 直接アクセスは同じキューを見る (`atomics_location`)。

### `Atomics.waitAsync(target, index, value, timeout = +∞)`

1. `wait` と同じ検証・比較。不同なら `{ async: false, value: "not-equal" }`。
2. 一致 + `timeout === 0` → `{ async: false, value: "timed-out" }` (仕様どおり同期)。
3. 一致 + それ以外 (有限 / `+∞`) → 保留待機を登録し
   `{ async: true, value: <Promise> }` を返す。無限 timeout は許容 (仕様どおり)。
4. 後続の `notify` が Promise を `"ok"` で解決する。タイマー満了の自動検出は無い (逸脱 C)。

## 3. 許容逸脱一覧 (authoritative)

| ID | ECMA-262 | Starail (単一スレッド) | 理由 | 回帰テスト |
|---|---|---|---|---|
| A | 無限 timeout で起床までブロックし `"ok"` を返す | 同期待機は `TypeError` | 起床経路が無く実装するとデッドロック | `deviation_a_sync_wait_infinite_timeout_typeerror` |
| B | 有限 timeout の間 actually sleep して起床/満了を待つ | 登録→即時破棄で `"timed-out"` | 決定論的テストと高速性を優先 | `deviation_b_sync_wait_never_real_sleeps` |
| C | 有限 timeout の満了をタイマーが自動検出する | 自動満了なし。`notify` による `"ok"` のみ。`timeout=0` は同期 `"timed-out"` | タイマー／イベントループが無い | `deviation_c_wait_async_finite_timeout_needs_notify` |
| D | 複数エージェント間の SAB 共有と SeqCst メモリモデル | 単一 VM 内で `Rc<RefCell<Vec<u8>>>` を直接共有 | 単一エージェント (AgentCluster 未実装) | `deviation_d_shared_bytes_alias_single_vm` |
| E | 全 Atomics 操作が真の SeqCst | `read_bits` / `write_bits` 前後の `fence(Ordering::SeqCst)` で近似 | 実並行性が無く単一スレッドでは観測差なし | `deviation_e_seqcst_fence_approximation` |
| F | `maxByteLength` は実装依存だが任意の整数長を許容しうる | Number のみ・`2^31` 上限。超過は `RangeError`、非 growable の `grow` は `TypeError` | 実用上の上限と型制約 | `deviation_f_growable_sab_numeric_limits` |
| I | `wait` 系は `Int32Array` / `BigInt64Array` のみ許可 | `SharedArrayBuffer` 直接 (Uint8 フォールバック) と登録済み全 non-float view を受け付ける | 共有メモリ基盤が全 `ElementKind` に同じ規則を適用 | `deviation_i_wait_accepts_nonstandard_element_kinds` |

補足:

- 旧 `atomics-full.md` の G (grow 後も既存 view の `length` は固定) と H (float は SAB 上に作れるが
  Atomics は `TypeError`) は **仕様どおりの挙動** であり逸脱ではないため、本文では §4 に移した。
- 旧 `atomics-wait-semantics.md` の F (非共有 `ArrayBuffer` のビューは `TypeError`) も仕様どおりであり、
  許容逸脱から除外した (旧文書の分類を更新)。
- `notify` の FIFO 順序は仕様が起床順序を規定しないための **決定的選択** であり逸脱ではない。

## 4. 仕様準拠だが特筆すべき点

- `notify` の戻り値は実際に起床した件数。registered view と SAB 直接アクセスは同じ待機キューを共有する。
- `BigInt64Array` / `BigUint64Array` の Atomics 結果は `Value::BigInt` で往復する (Number へ変換しない)。
- `Float32Array` / `Float64Array` は SAB 上に作れるが、Atomics からは `TypeError` (`is_atomic() == false`)。
- growable SAB: `byteLength` / `growable` / `maxByteLength` は非列挙アクセサ、`slice()` の結果は常に非 growable、
  `grow` は既存バイトを保持し追加分を 0 埋めする。
- `SharedArrayBuffer.prototype[Symbol.toStringTag]` は getter、`Atomics[Symbol.toStringTag]` は
  書込不可・非列挙・設定不可のデータプロパティ。
- `Atomics.isLockFree(8)` は 64bit ホストとして `true` (1/2/4/8 のみ `true`)。

## 5. 旧文書との差分 (reconciliation)

### `atomics-wait-semantics.md` (旧 `atomics-wait` 期 → superseded)

| 旧 ID | 旧記述 | 現行 | 扱い |
|---|---|---|---|
| A | 無限 timeout の待ちは `TypeError` | 同一 | 本文 A に統合 |
| B | `notify` は常に `0` | 起床数を返す (保留 wait を起床) | **廃止**。本文 §2 を参照 |
| C | `waitAsync` は常に同期結果 (`async: false`) | 保留待機を登録し `{ async: true, Promise }` を返す | **廃止**。本文 §2 を参照 |
| D | 実スリープしない | 同一 (register→即 `timed-out`) | 本文 B に統合 |
| E | 整数型制限を強制しない | 同一 (ただし float は `TypeError` に強化、BigInt を追加) | 本文 I に統合 |
| F | 非共有 `ArrayBuffer` は `TypeError` (逸脱扱い) | 同一の `TypeError` だが仕様どおり | 許容逸脱から除外 (本文 §4) |
| G | cross-agent SAB 同一性・メモリモデル未実装 | 同一 `Rc` を直接共有 | 本文 D に統合 |

### `atomics-full.md` (設計記録 → 本文が正本)

| 旧 ID | 現行 | 扱い |
|---|---|---|
| A | 同期 `wait` の無限 timeout は `TypeError` | 本文 A |
| B | `wait` は実スリープしない | 本文 B |
| C | `waitAsync` の有限 timeout は自動満了しない | 本文 C |
| D | 複数エージェント共有未実装 | 本文 D |
| E | SeqCst は fence で近似 | 本文 E |
| F | growable SAB の上限 | 本文 F |
| G | grow 後も view `length` 固定 | 仕様準拠のため本文 §4 へ |
| H | float は Atomics で `TypeError` | 仕様準拠のため本文 §4 へ |

## 6. 回帰テスト

新規テスト (`deviation_*`) は全て時刻・スレッド非依存で、各許容逸脱を 1 件ずつ固定する。

- `vm.rs::tests`: A / B / C / F / I
- `shared_memory.rs::tests`: D / E

既存の `atomics_*` / `growable_shared_array_buffer` / `typed_arrays_backed_by_sab_and_atomics` 群と併せて
`cargo test -j 1 --lib -p starail-engine` で検証する (cargo は `crash30_cargo_slot.sh` 経由、
`CARGO_TARGET_DIR=/mnt/e/starail-target-crash31-19-atomics-deviation`)。
