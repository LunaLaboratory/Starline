# 19-b02-tokio-mini-runtime

- カテゴリ: B (クリーンルームリライト)
- 対象: Tokio 1.53.2 の最小サブセット (ミニ single-thread async runtime `luna-rt-mini` v0.1.0)
- 実施日: 2026/10/11
- 実行者: kagerou 配下サブエージェント (B-02, 仕様来自立実装)
- 仕様の正本: `projects/software/oss4/reports/06-tokio-analysis.md` のみを参照 (Tokio のソースコードは
  clone・参照ともに行っていない)
- 成果物: `projects/software/oss4/luna-rt-mini/` (外部 crate 依存ゼロ・標準ライブラリのみ)
- 検証: WSL Ubuntu-24.04 / cargo 1.99.0 (5f94df478 2026-08-27) / rustc 1.99.0

## 要約 (3行以内)

1. Tokio の task 状態機械 (1 本の `AtomicU32` に lifecycle bit + `NOTIFIED` + join bit +
   参照カウントを畳み全遷移を CAS/RMW で実施)・current_thread 型 `block_on`
   (`AtomicCell` 風スロットの取り合い + `Notify`)・FIFO 意味論の mpsc・6 level x 64 slot
   の hashed timing wheel を標準ライブラリのみで実装した。
2. `cargo test` は **59 件すべてパス** (lib 単体 22・mpsc 9・runtime 16・timer 8・
   waker 4)。5 回連続実行でも同一結果 (フレーク無し)。異常系 (close 後の recv/send・
   二重 poll 禁止・timer の過去期限・デッドロック検出・再入 block_on) も網羅。
3. デバッグ中に実際のバグを 3 件修正: (a) 手書き waker の clone が参照を獲得しない
   致命的な二重解放、(b) `transition_to_idle` の cancelled 時の「書き込みなし」
   仕様違反、(c) timer の同時刻発火順が slot ハッシュ順になり期限順にならない問題。

## 実装内容

```
projects/software/oss4/luna-rt-mini/
├── Cargo.toml        (11行)  name: luna-rt-mini / license = "MIT OR Apache-2.0" /
│                              rust-version 1.80 / edition 2021 / [dependencies] は空
├── README.md         (61行)  目的・用法・仕様の出所・非目標・既知制限
├── CHANGELOG.md      (16行)  0.1.0 初期
├── src/lib.rs        (417行) Runtime・CoreSlot・Notify・Scheduler・block_on 駆動
│                              ループ・main future 用手書き waker・ランタイム
│                              コンテクスト (thread_local)・shutdown
├── src/task.rs       (731行) State (状態機械)・RawTask (参照カウント)・
│                              RawWakerVTable・JoinHandle / JoinError・yield_now
├── src/mpsc.rs       (297行) bounded / unbounded channel・同期 API・エラー型
├── src/timer.rs      (299行) hashed timing wheel・sleep / Sleep
└── tests/
    ├── runtime.rs    (281行) 16 tests - 正常系・cancellation・異常系 (panic 3 件)
    ├── waker.rs      (160行)  4 tests - 手書き vtable・自己 wake・waker による再開
    ├── mpsc.rs       (142行)  9 tests - FIFO・backpressure・close・切断
    └── timer.rs      (130行)  8 tests - 精度・順序・過去期限・境界
```

### task 状態機械 (src/task.rs)

1 本の `AtomicU32` にbit 配置を再現 (`RUNNING=1<<0`, `COMPLETE=1<<1`, `NOTIFIED=1<<2`,
`JOIN_INTEREST=1<<3`, `JOIN_WAKER=1<<4`, `CANCELLED=1<<5`, 参照カウントは `1<<6` 以上)。
`INITIAL_STATE = REF_ONE*3 | JOIN_INTEREST | NOTIFIED` (owned list / run queue /
JoinHandle の 3 参照)。遷移は `transition_to_running` / `transition_to_idle` /
`transition_to_complete` / `notify` / `abort` / `set_join_waker` /
`drop_join_handle` の 7 種で、すべて `compare_exchange_weak(AcqRel, Acquire)` の CAS
ループ (または RMW)。`transition_to_complete` のみ CAS 不要 (RUNNING 保持中のため
`fetch_xor`)。タスクは `RawTask = NonNull<Task>` + 状態機械内の参照カウントで管理し、
1 つのハンドル値が生存参照 1 つを意味し `Drop` が必ず 1 参照を解放、0 で dealloc する
(仕様 F3 の stale notification・F6 の Relaxed ref_inc・F7 の全遷移 RMW を再現)。

### block_on (src/lib.rs)

仕様 §4.2 / R3 のように、スケジューラコアを `CoreSlot` (`AtomicBool` + `UnsafeCell`
の `AtomicCell` 風スロット) が取り合い、取得できなければ `Notify` (ラッチ + Condvar)
で空きを待つ。取得後の 1 イテレーションは (1) inject queue (`inbox`) をローカル FIFO
に取り込み (`tick % 31 == 0` またはキュー空) → (2) ローカル FIFO を空になるまで
`run_task` (transition_to_running → poll → transition_to_idle / complete) → (3) main
future を poll → (4) timer wheel を現在時刻まで進めて期限到来分を wake → (5) 継続判定
(キュー/inbox に仕事があれば継続、main future が自身を wake していれば継続、
timer があればその期限まで `thread::sleep`、いずれも無ければ**デッドロックと判断して
panic**)。panic で脱出する場合もコアは drop guard で必ず返却する。

### mpsc (src/mpsc.rs)

仕様 §5.1 からは**意味論のみ**を写し取った: 厳密 FIFO (`VecDeque`)、bounded は
backpressure (容量で送り手を止め、容量開放で起床)、unbounded は即時完了、
全 sender drop で切断、Receiver drop / `close()` で送信側がエラー値付きで失敗、
close 後もバッファ済みの値は受信でき空になれば `None`。ロックフリーな block list
(仕様の提案 2) は意図的に実装していない (単一スレッドのため `Mutex` で意味論を満たす)。
`Sender::send().await`・`Sender::try_send`・`Receiver::recv().await` (main future に対して
そのまま使えるよう `poll_fn` で実装)・`Receiver::try_recv`・`Receiver::close` を提供。
ランタイム外でも同期 API だけで使える。

### timer (src/timer.rs)

6 level x 64 slot の hashed timing wheel。level n の 1 slot = 64^n ms
(1 ms / 64 ms / ~4 s / ~4 min / ~4 h / ~12 day)。各レベルは `occupied: u64`
bitfield で占有スロットを管理。insert は「期限までの距離 dt」でレベルを決め
(dt < 64 → level 0、以降 level L は dt < SPANS[L+1])、slot index = (期限 / span) % 64。
`advance` は**上位 level から下位 level へ**処理し、slot の時間窓が開いた
(`now / span >= deadline / span`) エントリを下位 level へ cascade、期限が過ぎていれば
発火。level 0 は実期限で判定して発火。`next_delay` は全エントリの最小期限
(1 ms に切り上げ)。block_on はこの期限まで `thread::sleep` するので、ミリ秒級の
sleep が実現する。同時刻に到来した複数エントリは**期限順**に発火させる
(決定論的なタスク実行順のため)。

### デバッグ記録 (バグ 3 件と修正)

| # | 症状 | 原因 | 修正 |
|---|---|---|---|
| 1 | mpsc の producer/consumer テストで SIGSEGV | 手書き `task_waker_clone` が借用ハンドルをそのまま drop していたため、clone しても参照が増えず、waker の参照が過剰に解放され UAF | `mem::forget` で借用ハンドルを解放しないようにした |
| 2 | 状態機械の単体テスト失敗 (`cancelled_task_drops_to_idle_without_ref_dec`) | `transition_to_idle` が cancelled でも RUNNING を解除していた。仕様は「書き込みなし」(RUNNING 保持) で、呼び出し側がそのまま `transition_to_complete` できなければならない | cancelled 時は RMW を行わず早期 return するようにした |
| 3 | `concurrent_sleeps_fire_in_deadline_order` が ["slow","fast"] を返す | 同時刻判定で level 0 の複数 slot が発火対象になったとき、発火順が slot ハッシュ位置順となり、64 slot リングの折り返し位置次第で期限順が崩れる | 発火リストを期限でソートしてから wake するようにした |

加えて、`sleep()` は生成時にランタイムコンテクストを要求していたため
(`sleep_from_before_block_on_still_fires` が panic)、期限計算をプロセス共通の
時刻原点 (静的 `OnceLock<Instant>`) に変更し、生成時点で期限が確定するようにした
(tokio の sleep と同様のセマンティクス)。デバッグ用の `eprintln!` はすべて除去済み
(最終ビルドの warning 0 件)。

## テスト結果 (コンソール転記)

呼び出しコマンド (WSL Ubuntu-24.04)。日本語パスを含むため quote で囲い、wslpath は
使わない。出力は ASCII のみ (改行多く、テスト名はすべて ASCII)。

```
$ wsl -d Ubuntu-24.04 -- bash -lc "cd '<vault>/projects/software/oss4/luna-rt-mini' && cargo test 2>&1"
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.13s
     Running unittests src/lib.rs (target/debug/deps/luna_rt_mini-0ba5f8bfabb973b7)

running 22 tests
test mpsc::tests::bounded_backpressure_is_visible_through_try_send ... ok
test mpsc::tests::close_keeps_buffered_values_but_rejects_new_sends ... ok
test mpsc::tests::dropping_all_senders_disconnects ... ok
test mpsc::tests::unbounded_send_and_fifo_order_without_a_runtime ... ok
test mpsc::tests::sending_after_the_receiver_is_dropped_fails ... ok
test task::tests::abort_queues_an_idle_task_and_only_flags_a_running_one ... ok
test task::tests::cancelled_task_drops_to_idle_without_ref_dec ... ok
test task::tests::completing_swaps_running_for_complete ... ok
test task::tests::drop_join_handle_clears_interest_and_drops_output_when_complete ... ok
test task::tests::initial_state_has_three_references ... ok
test task::tests::join_waker_bit_protocol ... ok
test task::tests::notify_of_a_running_task_defers_the_submit ... ok
test task::tests::notify_of_an_idle_task_creates_a_new_reference ... ok
test task::tests::ref_dec_reports_the_last_reference ... ok
test task::tests::running_then_idle_releases_the_notification_reference ... ok
test task::tests::stale_notification_consumes_a_reference ... ok
test timer::tests::entries_are_removed_once_fired ... ok
test timer::tests::high_level_entries_cascade_and_fire_on_time ... ok
test timer::tests::next_delay_reports_the_earliest_deadline ... ok
test timer::tests::past_deadline_fires_on_the_next_advance ... ok
test timer::tests::pick_level_follows_slot_spans ... ok
test timer::tests::short_sleep_fires_at_its_deadline ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/mpsc.rs (target/debug/deps/mpsc-5adeee6055a87a76)

running 9 tests
test send_after_the_receiver_is_dropped_fails_with_the_value ... ok
test bounded_channel_reports_full_through_try_send ... ok
test recv_after_all_senders_dropped_returns_none ... ok
test unbounded_channel_preserves_fifo_order ... ok
test cloned_senders_all_deliver_in_order ... ok
test a_disconnected_channel_wakes_a_blocked_receiver ... ok
test recv_waits_until_a_producer_sends ... ok
test sending_blocks_until_a_consumer_frees_capacity ... ok
test explicit_close_keeps_buffered_values_and_rejects_sends ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

（続き: runtime / timer / waker の各テスト）

```
     Running tests/runtime.rs (target/debug/deps/runtime-84732ddad85d1e6e)

running 16 tests
test nested_spawn_from_inside_a_task ... ok
test join_handles_carry_arbitrary_output_types ... ok
test block_on_drives_a_future_to_completion ... ok
test a_task_that_sends_to_a_starved_task_wakes_it ... ok
test shutdown_drops_unfinished_task_futures_exactly_once ... ok
test dropping_the_join_handle_drops_the_unread_output ... ok
test abort_before_the_first_poll_never_runs_the_body ... ok
test dropping_the_join_handle_detaches_but_the_task_finishes ... ok
test abort_reports_cancelled_and_drops_the_future ... ok
test block_on_rejects_entrancy_on_the_same_runtime - should panic ... ok
test join_handle_cannot_be_polled_twice - should panic ... ok
test block_on_detects_deadlock_instead_of_hanging - should panic ... ok
test tasks_are_run_in_fifo_order ... ok
test spawn_and_join_handle_return_the_output ... ok
test spawn_from_outside_block_on_runs_when_it_starts ... ok
test yield_now_interleaves_tasks ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/timer.rs (target/debug/deps/timer-f68f8a7e886149e4)

running 8 tests
test sleep_with_a_zero_duration_completes_immediately ... ok
test a_dropped_sleep_does_not_break_the_wheel ... ok
test sleep_from_before_block_on_still_fires ... ok
test many_sleeps_all_fire_within_a_bounded_time ... ok
test sleeps_inside_spawned_tasks_fire ... ok
test sleep_completes_after_the_requested_duration ... ok
test concurrent_sleeps_fire_in_deadline_order ... ok
test timer_accuracy_is_millisecond_granular ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

     Running tests/waker.rs (target/debug/deps/waker-22b20c963c3bd97f)

running 4 tests
test a_hand_built_raw_waker_vtable_is_invoked ... ok
test a_waker_stored_by_the_main_future_is_fired_by_a_task ... ok
test self_waking_tasks_are_rescheduled_until_they_finish ... ok
test a_self_waking_main_future_is_repolled ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests luna_rt_mini

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**合計 59 passed / 0 failed** (22 + 9 + 16 + 8 + 4 + doctest 0)。`cargo build` の
warning も 0 件。5 回連続の `cargo test` で全て 59 passed / 0 failed (フレーク無し)。

## 受け入れ条件の達成表

| 受け入れ条件 | 達成 | 証拠 (テスト / 実装) |
|---|---|---|
| `Runtime::new()` + `block_on(future)` — 最後まで駆動 | 達成 | `block_on_drives_a_future_to_completion`・`block_on` 駆動ループ (lib.rs) |
| `spawn` 相当のタスク生成 | 達成 | `Runtime::spawn` / `task::spawn`、`spawn_and_join_handle_return_the_output`・`nested_spawn_from_inside_a_task`・`spawn_from_outside_block_on_runs_when_it_starts` |
| JoinHandle で完了待ち | 達成 | `JoinHandle<T>: Future<Output = Result<T, JoinError>>`、上記 + `join_handles_carry_arbitrary_output_types` |
| waker による再スケジュール (自力で Waker を構築) | 達成 | 手書き `RawWakerVTable` (task.rs) + `a_hand_built_raw_waker_vtable_is_invoked`・`self_waking_tasks_are_rescheduled_until_they_finish`・`a_waker_stored_by_the_main_future_is_fired_by_a_task`・`a_self_waking_main_future_is_repolled` |
| mpsc: send/recv | 達成 | `unbounded_channel_preserves_fifo_order`・`recv_waits_until_a_producer_sends`・`sending_blocks_until_a_consumer_frees_capacity` |
| mpsc: FIFO 順序の保証 | 達成 | `unbounded_channel_preserves_fifo_order`・`cloned_senders_all_deliver_in_order`・`tasks_are_run_in_fifo_order` (実行順) |
| mpsc: close 後の挙動 | 達成 | `recv_after_all_senders_dropped_returns_none`・`explicit_close_keeps_buffered_values_and_rejects_sends`・`send_after_the_receiver_is_dropped_fails_with_the_value`・`a_disconnected_channel_wakes_a_blocked_receiver` |
| timer: 期限付き sleep | 達成 | `sleep_completes_after_the_requested_duration`・`sleeps_inside_spawned_tasks_fire`・`sleep_from_before_block_on_still_fires` |
| timer: 精度はミリ秒級 | 達成 | `timer_accuracy_is_millisecond_granular` (15/25/40 ms を期限以上・+500 ms 未満)・`concurrent_sleeps_fire_in_deadline_order`・`many_sleeps_all_fire_within_a_bounded_time` |
| cancellation: drop された future のタスクは完了扱い | 達成 | `RawTask` の Cancelled 遷移 + `abort`/run_task の cancelled パス、`abort_reports_cancelled_and_drops_the_future`・`abort_before_the_first_poll_never_runs_the_body` |
| 異常系: close 後の recv | 達成 | `recv_after_all_senders_dropped_returns_none`・`explicit_close_keeps_buffered_values_and_rejects_sends` |
| 異常系: 二重 poll 禁止 | 達成 | `join_handle_cannot_be_polled_twice - should panic` |
| 異常系: timer の過去期限 | 達成 | `sleep_with_a_zero_duration_completes_immediately`・`past_deadline_fires_on_the_next_advance` (単体) |
| 依存は標準ライブラリのみ | 達成 | `Cargo.toml` の `[dependencies]` は空。tokio 等への参照コードはゼロ |
| クリーンルーム (tokio ソース未参照) | 達成 | 本タスクで clone/fetch した tokio ソースは無し。参照したのは `06-tokio-analysis.md` のみ (仕様の正本) |
| WSL Ubuntu で `cargo test` 全通過の証跡 | 達成 | 上記コンソール転記 (59/59, warning 0 件) |

## 既知制限

1. **シングルスレッドのみ**。work-stealing・マルチスレッドスケジューラは非目標のため
   未実装。そのため `spawn` される future は `Send` を要求しない (`JoinHandle<T>` は
   `F::Output: 'static` のみ要求)。tokio の `spawn` は `Send + 'static` を要求するので、
   ここは意図的な簡略化。
2. **I/O driver を持たない**。epoll/kqueue/IOCP・socket readiness・signal は対象外
   (仕様 §4.4・§13 の「提案 1」スコープ外)。ファイル・ネットワーク I/O は使えない。
3. **タイマ分解能はミリ秒**。ミリ秒未満の期限は丸め、sleep の実精度は OS スケジューラ
   依存 (テストでは期限以上・+500 ms 未満を検証)。timer wheel の「hashed slot を 1 ms
   ずつ巡る」代わりに「全 slot をスキャンして実期限で判定」する簡略実装のため、
   大量の同時期限では発火順を期限ソートで矯正している (上記バグ 3 の修正)。
4. **デッドロックは panic**。「Pending なのに実行可能タスクも保留タイマも無い」状態を
   永久ブロックではなく panic として検出する。外部スレッドからの wake を想定した
   設計ではない (シングルスレッドのため)。
5. **再入 block_on は panic** (同一 `Runtime` の入れ子)。別 `Runtime` の入れ子は可能
   (thread_local の退避/復元で対応)。
6. **タスク内 panic** は cancelled 完了にしてから `block_on` 呼び出し側へ伝播する。
   以後の `block_on` は継続利用可能。ただし panic した future の output は存在しない
   (JoinHandle は `Err(JoinError::Cancelled)`、tokio の `JoinError::Panic` に相当する
   区別はしていない)。
7. **mpsc は single consumer 前提**。`recv` は waker を共有スロットに 1 つだけ保持する
   ため、future を跨いだ scan/retain は壊れる。capacity 待ちの sender は容量開放時に
   全員起こす (thundering herd)。ロックフリー block list (仕様の提案 2) は未実装。
8. **leak 検出は限定的**。参照カウントの過剰解放 (UAF) は今回のバグ 1 のように実害が
   出るまで気付きにくい。loom 相当の網羅的な interleaving 検査は未実施
   (仕様 R1 の I1-I5 は単体テストで検証)。

## 次アクション

1. **loom 相当の検証**: `State` の CAS 遷移に exhaustive interleaving テスト
   (スレッド数 2 に限定した列挙) を書く。今回はシングルスレッドなので遷移の競合は
   実装上発生しないが、仕様 F7 (全遷移 RMW) の前提を崩さないための回帰テストになる。
2. **I/O driver の追加検討**: `Sleep` / mpsc と同等の設計で readiness を抽象化し、
   `mio` なしの `Poll` ラッパ (epoll 直叩きは Linux のみ) を追加するか判断する。
   ランタイムコンテクスト (thread_local) は既に分離されているので拡張点は明確。
3. **multi-thread 化の評価**: 今回の `Scheduler` は `Rc`/`RefCell` ベースなので、
   マルチスレッド化するには `Arc`/`Mutex` + inject queue の lock-free 化が必要。
   仕様 §4.1 (work stealing) は別クレート/別タスクとして切り出すのが妥当。
4. **`spawn_local` / `!Send` future**: 今回は spawn される future に `Send` を要求して
   いないため実質 `!Send` を通せるが、`block_on` 側の main future も `!Send` を許す
   設計になっている。意図を README の既知制限に明記済み。

## 出典

- 仕様の正本: `projects/software/oss4/reports/06-tokio-analysis.md` (Tokio 1.53.2 解析レポート)。
  参照したのは §4.2 (current_thread スケジューラ / block_on), §4.5 (time driver),
  §5.1 (mpsc), §6 (coop budget), §7 (waker / task header), R1 (task state machine,
  不変条件 I1-I5, 所見 F1-F7), R2 (shutdown 順序), R3 (block_on 実装方式),
  §13 提案 1/3 (ミニ runtime / hashed timer wheel)。
- Tokio のソースコード (git clone / fetch / ローカル clone) は本タスクでは一切参照して
  いない。クリーンルーム条件を維持。
- 検証環境: WSL Ubuntu-24.04 x86_64 / cargo 1.99.0 / rustc 1.99.0。
  実行パスは `/mnt/c/Users/neko-/OneDrive/.../projects/software/oss4/luna-rt-mini` (日本語パスを含む
  ため quote 必須、wslpath は未使用)。
- 本レポートの執筆に際し、AGENTS.md の「ログ・git 操作は Supervisor が実施」の指示に
  従い、サブエージェントからの git コマンド実行・cmdlog 等への書込は行っていない
  (commit は Supervisor kagerou が扱う)。



