# CHANGELOG

本プロジェクトの変更履歴。追記のみ。

## 0.1.0 (2026-10-11)

初期リリース。Tokio 1.53.2 の最小サブセットを標準ライブラリのみでクリーンルーム
実装 (仕様の正本: `projects/software/oss4/reports/06-tokio-analysis.md`)。

### 追加

- `Runtime::new` / `Runtime::block_on` — future を最後まで駆動する。スケジューラ
  コアは `AtomicCell` 風スロット (`CoreSlot`) の取り合い + `Notify` で調停し、
  コアは単一 FIFO 実行キューを駆動 (inject queue の取り込み間隔 31 tick)。
- `Runtime::spawn` / `task::spawn` — タスク生成。`JoinHandle<T>` で完了待ち、
  `abort()` でキャンセル、`is_finished()` で完了確認。
- task 状態機械 — `RUNNING` / `COMPLETE` / `NOTIFIED` / `JOIN_INTEREST` /
  `JOIN_WAKER` / `CANCELLED` + 参照カウントを 1 本の `AtomicU32` に畳み、
  全遷移を CAS/RMW (AcqRel 成功 / Acquire 失敗) で実施。初期参照カウント 3。
- 手書き `RawWakerVTable` — clone / wake / wake_by_ref / drop を自前で実装し、
  wake は notified 遷移 + 実行キューへの再投入として解決。
- `mpsc::bounded` / `mpsc::unbounded` — FIFO 順序保証・backpressure・
  close 後の挙動 (バッファ済みの値は受信可、空になれば `None`、close 後の
  send はエラー)・Receiver drop で送信側が切断エラー。
- `timer::sleep` / `Sleep` — 6 level x 64 slot の hashed timing wheel
  (レベル毎に `occupied: u64` bitfield・上位 level の slot の時間窓が開いたら
  cascade・分解能 1 ms・同時刻到来分は期限順に発火)。
- `task::yield_now` — 自身を wake して `Pending` を返す協調譲渡。
- cancellation — drop された future のタスクは完了扱い (cancelled)。

### テスト

- `cargo test` 59 件全パス (lib 単体 22・mpsc 9・runtime 16・timer 8・waker 4)。
- 異常系: close 後の recv / send・二重 poll 禁止 (panic) / timer の過去期限・
  デッドロック検出 (panic) / 再入 block_on (panic)。
- 参照リーク検出: タスク解放・output drop の exactly-once を drop 番兵で検証。
