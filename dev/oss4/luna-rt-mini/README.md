# luna-rt-mini

Tokio 1.53.2 の**最小サブセット**を、標準ライブラリのみ (外部 crate ゼロ) で
クリーンルーム実装したシングルスレッド async ランタイム。
仕様の正本は `projects/software/oss4/reports/06-tokio-analysis.md` のみ。
Tokio のソースコードは clone・参照ともに行っていない。

## 目的

1. **task 状態機械** — lifecycle bit (`RUNNING` / `COMPLETE`)・`NOTIFIED`・join 管理
   bit・`CANCELLED`・参照カウントを 1 本の `AtomicU32` に畳み、全遷移を CAS/RMW で
   実施する (レポート R1 / 不変条件 I1-I5 / 所見 F1-F7)。初期参照カウント 3
   (owned list / run queue / JoinHandle)。
2. **`Runtime::block_on`** — current_thread スケジューラ方式を模倣。スケジューラ
   コアは `AtomicCell` 風スロット (`CoreSlot`) の取り合いとし、取得できない場合は
   `Notify` で空きを待つ。コアは単一 FIFO 実行キューを駆動し、inject queue は
   `DEFAULT_GLOBAL_QUEUE_INTERVAL = 31` に相当する間隔で取り込む (レポート §4.2・R3)。
3. **手書き Waker** — `RawWakerVTable` を自前で持ち、wake は状態機械の notified
   遷移 + 実行キューへの再投入として実装 (レポート §7)。
4. **mpsc** — FIFO 順序の保証・bounded の backpressure・close 後の挙動
   (レポート §5.1 の意味論)。
5. **hashed timing wheel** — 6 level x 64 slot・レベル毎に `occupied` bitfield・
   上位 level の slot の時間窓が開いたら下位 level へ cascade・分解能 1 ms
   (レポート §4.5・提案 3)。

## 使い方

```rust
use luna_rt_mini::{mpsc, task, timer, Runtime};
use std::time::Duration;

fn main() {
    let rt = Runtime::new();
    rt.block_on(async {
        // 1. spawn + JoinHandle
        let handle = task::spawn(async { 21 * 2 });
        assert_eq!(handle.await.unwrap(), 42);

        // 2. mpsc (FIFO / close)
        let (tx, mut rx) = mpsc::unbounded::<u32>();
        tx.send(1).await.unwrap();
        assert_eq!(rx.recv().await, Some(1));
        drop(tx);
        assert_eq!(rx.recv().await, None); // close 後は None

        // 3. timer (期限付き sleep、分解能 1 ms)
        timer::sleep(Duration::from_millis(50)).await;

        // 4. 協調的な実行権譲渡 (wake による再スケジュール)
        task::yield_now().await;
    });
}
```

```bash
# テスト (標準ライブラリのみ・外部依存ゼロ)
cargo test
```

## モジュール構成

```
src/lib.rs     Runtime (block_on / spawn / shutdown)・CoreSlot・Notify・Scheduler・
               実行キュー駆動ループ・main future 用手書き waker・スレッドローカル
               なランタイムコンテクスト
src/task.rs    State (AtomicU32 の状態機械)・RawTask (参照カウント管理)・
               手書き RawWakerVTable・JoinHandle / JoinError・yield_now
src/mpsc.rs    bounded / unbounded channel (FIFO・close 意味論・backpressure)
src/timer.rs   hashed timing wheel (6 level x 64 slot + occupied bitfield + cascade)
               と sleep / Sleep
tests/         runtime / waker / mpsc / timer の統合テスト (正常系・異常系・境界)
```

## 非目標

- シングルスレッドのみ。work-stealing・マルチスレッドスケジューラは対象外。
- I/O driver (epoll / kqueue / IOCP)、signal、`spawn_local` は持たない。
- ネットワーク・ファイル I/O、プロセス管理は扱わない。

## 既知制限

- `spawn` される future は `Send` を要求しない (シングルスレッドのため)。
  `JoinHandle<T>` は `F::Output: 'static` を要求する。
- タイマ分解能はミリ秒。sleep の精度は OS スケジューラ依存 (ms 級 + slack)。
- 同時刻に期限到来した timer エントリは**期限順**に発火する (決定論的な順序のため)。
- `block_on` 対象の future が `Pending` にもかかわらず、実行可能タスクも保留
  タイマも無い場合、永久ブロックせず **panic** する (デッドロック検出)。
- 同一 `Runtime` への再入 `block_on` (入れ子) は panic する。
- タスクの poll 中に panic すると、そのタスクは cancelled 完了になり、panic は
  `block_on` の呼び出し側に伝播する。以後の `block_on` は継続して使える。
- `Sleep` を登録後に drop すると、wheel のエントリは期限まで残る (発火時は no-op)。
- mpsc は単一 consumer を前提とする。讓歩待ちの sender は容量開放時に全員起こす
  (thundering herd) 方式で、ロックフリーな block list は実装しない。

## ライセンス

MIT OR Apache-2.0 (クリーンルーム実装の独自著作物)。
