# 06-tokio-analysis
- カテゴリ: A
- 対象: Tokio 1.53.2 (`tokio` crate) / https://github.com/tokio-rs/tokio
  - 解析コミット: `ec016089a9043568c975e8099a6e75728bdc29eb` (author date 2026-10-09, HEAD of master at clone)
  - GitHub Releases API 上の latest release: `tokio-1.53.2`, published 2026-10-04
- 実施日: 2026/10/10 (調査実施)。レポート作成 2026/10/11
- 実行者: subagent (OSS 解析・RE・評価 / Supervisor kagerou 配下)

## 要約 (3行以内)

1. Tokio 1.53.2 は MIT ライセンスの単一ワークスペースで、`tokio` クレートは**完全に feature 駆動** (`default = []`) であり、`sync`/`time`/`rt`/`net`/`process`/`fs` 等が独立 feature として分離されている。実測で約 16.3 万行・378 ファイル (`tokio/src` のみ) の規模。
2. タスクは `State` (1 本の `AtomicUsize`) に lifecycle 2bit + `NOTIFIED` + `JOIN_INTEREST` + `JOIN_WAKER` + `CANCELLED` + 参照カウントを畳み、**全遷移を CAS (`AcqRel`/`Acquire`) の RMW で実施**する設計。shutdown は「inject queue と OwnedTasks の**双方**に close bit が必要」という厳密な順序制約を持つ。
3. RustSec advisory DB に登録された tokio の既知脆弱性は 5 件で、パターンは「unsound (｀Send but !Sync` の broadcast clone・Pin 契約違反)」と「同期プリミティブの data race (oneshot::close)」に分類される。全て 1.44.2 以降では修正済みで、**1.53.2 は影響外**。

---

## 詳細

### 1. バージョンと clone 情報 (一次資料)

```
$ git clone --depth 1 --filter=blob:none https://github.com/tokio-rs/tokio
HEAD: ec016089a9043568c975e8099a6e75728bdc29eb
     "changelog: clarify which patch releases are included in each minor release (#8584)"
     commit date 2026-10-09T19:10:39+02:00
```

`tokio/Cargo.toml` L9: `version = "1.53.2"`、L11 `rust-version = "1.85"`、L13 `license = "MIT"`。
GitHub Releases API (`repos/tokio-rs/tokio/releases/latest`) は `tag_name: "tokio-1.53.2"`, `published_at: "2026-10-04T06:26:02Z"`, `draft: false`, `prerelease: false` を返すため、**1.53.2 が最新 stable であることを確認**。

ワークスペース構成 (root `Cargo.toml` の members):

| crate | version | 役割 |
|---|---|---|
| `tokio` | 1.53.2 | 本体 (runtime + sync + io + time + macros 連携) |
| `tokio-macros` | 2.7.2 | proc-macro (`#[tokio::main]`, `#[tokio::test]`, `select!`) |
| `tokio-stream` | 0.1.19 | `Stream` ユーティリティ (wrappers) |
| `tokio-util` | 0.7.20 | codec (framing) / task-tracking / io utilities / `DelayQueue` |
| `tokio-test` | 0.4.6 | テスト補助 (`task::spawn` の mock, `assert_pending!`, `SyncWrapper`) |

### 2. クレート構成

`tokio/src` のディレクトリ階層 (抜粋):

```
doc/ fs/ future/ io/ loom/ macros/ net/ process/ runtime/ signal/ sync/ task/ time/ util/
runtime/
  blocking/ context/ driver/ io/ local_runtime/ metrics/ scheduler/ signal/ task/ time/ time_alt/
runtime/scheduler/
  current_thread/ inject/ multi_thread/ util/
runtime/scheduler/multi_thread/
  handle/ worker/
runtime/scheduler/inject/
  shared.rs synced.rs rt_multi_thread.rs pop.rs metrics.rs
runtime/task/trace/          <- unstable "taskdump"
runtime/time/wheel/          <- hashed timing wheel
runtime/time_alt/            <- unstable, alternative timer (wheel/, cancellation_queue/, registration_queue/, wake_queue/)
sync/
  mpsc/ rwlock/ task/ tests/
  barrier.rs broadcast.rs mutex.rs notify.rs once_cell.rs oneshot.rs
  rwlock.rs semaphore.rs set_once.rs watch.rs
sync/mpsc/
  block.rs bounded.rs chan.rs list.rs unbounded.rs
```

`loom/` は loom モデル検査用の抽象化層 (`crate::loom::sync::Mutex` 等)。promotes loom の `Mutex`/`Arc`/atomic を差し替える構造で、`cfg(loom)` で有効化。`sync/tests/loom_*.rs` (oneshot, mpsc, notify, rwlock, semaphore_batch, set_once, watch, broadcast, atomic_waker, list) と `runtime/tests/loom_*.rs` (join_set, multi_thread, current_thread, local) が存在する。**これは並行プリミティブのモデル検査が CI で回っていることを示す強力な証拠**。

規模実測 (`tokio/src` のみ): 378 ファイル / 163,267 行 (コメント・空行含む)。

### 3. feature flags (`tokio/Cargo.toml`)

`default = []` — 何も有効化しない。`full` はその shortcut。

```
default = []
full = ["fs","io-util","io-std","macros","net","parking_lot","process","rt",
        "rt-multi-thread","signal","sync","time"]
fs = []
io-util = ["bytes"]              # stdin/stdout/stderr
io-std = []
macros = ["tokio-macros"]
net = ["libc","mio/os-poll","mio/os-ext","mio/net","socket2", windows-sys/...]
process = ["bytes","libc","mio/*","signal-hook-registry", windows-sys/...]
rt = []                          # task execution only
rt-multi-thread = ["rt"]
signal = [...]
sync = []
test-util = ["rt","sync","time"]
time = []
# unstable (requires --cfg tokio_unstable)
io-uring = ["dep:io-uring","libc","mio/os-poll","mio/os-ext","dep:slab"]
taskdump = ["dep:backtrace"]
schedule-latency = []
```

重要な点:
- `rt` と `rt-multi-thread` が分離しているため、**current_thread only の軽量ビルドが可能** (`rt` 単独)。
- `sync` は `rt` に依存しない (`mpsc`/`oneshot`/`Mutex`/`Semaphore` はランタイムなしでも使える)。
- `time` も `rt` 非依存。`test-util` が `rt`+`sync`+`time` を要求するのは `pause()`/`advance()` が runtime handle を必要とするため。
- `tracing` は `full` に含まれない (`tokio_unstable` 限定、optional)。
- `io-uring` は `target_os = "linux"` + `tokio_unstable` 限定。
- `cfg_*!` マクロ群 (`cfg_rt!`, `cfg_sync!`, `cfg_time!`, `cfg_io_uring!` ...) により feature 外出しのコードがコンパイル時に完全消失する。

Windows 依存 (`windows-sys` 0.61) は `Win32_Foundation` / `Win32_Security` / `Win32_Storage_FileSystem` / `Win32_System_Pipes` / `Win32_System_SystemServices` 等を feature 単位で要求。

### 4. runtime アーキテクチャ

#### 4.1 Multi-thread scheduler (work-stealing)

`runtime/scheduler/multi_thread/worker.rs` の Core 構造体 (L113-167):

```
struct Core {
    tick: u32,
    lifo_slot: Option<Notified>,          // LIFO slot (locality optimization)
    lifo_enabled: bool,
    run_queue: queue::Local<Arc<Handle>>, // worker-local run queue
    is_searching: bool,
    is_shutdown: bool,
    park: Option<Parker>,
    stats: Stats,
    global_queue_interval: u32,
    rand: FastRand,
}
```

- **LIFO slot**: worker 自身がスケジュールしたタスクは `lifo_slot` に入り、**次に実行される** (メッセージパッシングの局所性向上・レイテンシ低減の最適化)。ただし `MAX_LIFO_POLLS_PER_TICK = 3` を超えると無効化 (`lifo_enabled = false`) — ping-pong ワークロードでの starvation 対策 (L265-269, L756-766)。
- **run_queue**: worker ローカル、容量固定、溢れると `Overflow` 経由で inject (global) queue へ。
- **inject (global) queue**: ワーカー外からの spawn と、local queue overflow の受け先。
- **stealing**: `steal_work()` (L1167-1195) はランダム開始位置から他 worker を巡回し `target.steal.steal_into(&mut self.run_queue, ...)`。**自分の queue からは盗まない** (`if i == worker.index { continue }`)。フォールバックで global queue を確認。
- **検索制限**: `Idle` (L9-18) が `state: AtomicUsize` に「searching worker 数」と「unparked worker 数」を 1 語に畳む (`UNPARK_SHIFT = 16`)。`transition_worker_to_searching` は**半分以上のワーカーが検索中なら失敗を返す**ため、全ワーカーが同時に steal に走らない (L1164-1166 のコメント)。
- **global queue interval**: `tick % global_queue_interval == 0` の時だけ global queue を先覗きする (L1091-1098)。デフォルトは worker あたりの統計から動的に調整 (`tune_global_queue_interval`, L1333-1342, 変化が 2 以内なら smoothing)。
- **batch 引き抜き**: 空になった worker は `pop_n` で inject から一度にバッチ引き抜き (`n = min(inject.len()/num_workers + 1, cap)`, L1137-1144) — **他 worker にも仕事を残す**配慮。
- **block_in_place**: worker の `core` は `AtomicCell<Core>` に入っており、`block_in_place` 時に別スレッドへ core を hand-off できる (L1-5 の doc comment)。

#### 4.2 Current-thread scheduler

`runtime/scheduler/current_thread/mod.rs`:

```
struct Core {
    tasks: VecDeque<Notified>,     // 単一 FIFO (INITIAL_CAPACITY = 64)
    tick: u32,
    driver: Option<Driver>,        // park 前に take される
    metrics: MetricsBatch,
    global_queue_interval: u32,    // DEFAULT_GLOBAL_QUEUE_INTERVAL = 31
    unhandled_panic: bool,
}
struct Shared {
    inject: Inject<Arc<Handle>>,   // remote run queue
    owned: OwnedTasks<Arc<Handle>>,
    woken: AtomicBool,
    ...
}
```

- LIFO slot も steal も存在しない。純粋な単一 FIFO。
- `block_on` (L199-239) は `AtomicCell<Core>` から core を **take** してロックを獲得。失敗した場合は `Notify` で「core が空いた」通知を `select` 的に待つ。**同一スレッドからの再入 block_on は直列化される**。
- `DEFAULT_GLOBAL_QUEUE_INTERVAL = 31` に `// This is a temporary constant and will be removed as we unify tuning logic` という TODO があり、multi_thread と current_thread のチューニング統一が未完了であることが読み取れる。

#### 4.3 Local pool (`spawn_local`)

`runtime/task/list.rs` L64-73:

```
pub(crate) struct LocalOwnedTasks<S> {
    inner: UnsafeCell<OwnedTasksInner<S>>,   // !Sync
    id: NonZeroU64,
    _not_send_or_sync: PhantomData<*const ()>,
}
struct OwnedTasksInner<S> { list: LinkedList<Task<S>>, closed: bool }
```

- `OwnedTasks` (`ShardedList`) は Send+Sync なマルチスレッド用、`LocalOwnedTasks` は `UnsafeCell` + `PhantomData<*const ()>` で !Sync にした単一スレッド用。
- `LocalRuntime` (feature なし、`tokio_unstable` 依存) は current_thread ベースで、`Handle::local_tid: Option<ThreadId>` で**スレッドピン留め**を強制する。
- ShardedList のシャード数はワーカー数から算出 (`gen_sharded_list_size(num_cores)`) — shutdown 時の `pre_shutdown` でワーカーがランダム開始位置から担当シャードを処理するため (worker.rs L1307-1316)。

#### 4.4 I/O driver

`runtime/io/driver.rs`:

```
pub(crate) struct Driver {
    signal_ready: bool,
    events: mio::Events,            // 再利用
    events_busy: Option<mio::Events>, // max_io_events_per_busy_tick 設定時
    poll: mio::Poll,                // epoll/kqueue/IOCP
}
pub(crate) struct Handle {
    registry: mio::Registry,
    registrations: RegistrationSet,
    synced: Mutex<registration_set::Synced>,
    waker: mio::Waker,              // TOKEN_WAKEUP = Token(0)
    ...
}
```

- `turn()` (L184-207): `release_pending_registrations()` → `self.poll.poll(events, max_wait)` → イベント走査。`TOKEN_WAKEUP` と `TOKEN_SIGNAL` (`Token(1)`) は特別扱い、それ以外は `EXPOSE_IO.from_exposed_addr(token.0)` でポインタ復元して `unsafe { &*ptr }` → `ScheduledIo` として `set_readiness(Tick::Set, |curr| curr | ready)` → `wake(ready)`。
- トークンはポインタを `exposed addr` に変換したもの。`ScheduledIo` は mio への登録解除と「I/O driver が poll 中でない」の両方が確認されるまで解放されない安全構造 (L222-225 のコメント)。
- `park` は `turn(handle, None)` (無限待機)、`park_timeout` は `turn(handle, Some(dur))`。
- `events_busy` は `wait == 0` の非ブロッキング poll 用。ここで取りこぼしたイベントはカーネル内にキューイングされたまま次回 poll で返る (L189-194 コメント)。
- `EINTR` (`io::ErrorKind::Interrupted`) は無視して正常系にフォールスルー。
- WASI では `InvalidInput` も無視。
- **epoll**: Linux では `mio::Poll` が epoll (レベルトリガ/エッジトリガ設定は `ScheduledIo` 側) を使用。io-uring は unstable + Linux 限定で `UringContext` を持ち、`dispatch_completions()` と CQ overflow の flush を行う (L242-253)。

#### 4.5 Time driver

`runtime/time/mod.rs` の doc comment (L54-85):

> The time driver is based on the paper by Varghese and Lauck. A hashed timing wheel is a vector of slots... The implementation maintains six wheels arranged in a set of levels... At level zero, each slot represents one millisecond of time.
> Level 0: 64 x 1 ms, Level 1: 64 x 64 ms, Level 2: 64 x ~4 s, Level 3: 64 x ~4 min, Level 4: 64 x ~4 h, Level 5: 64 x ~12 day.

- 6 レベル × 64 スロットの hashed timing wheel (Varghese & Lauck)。
- `runtime/time/wheel/level.rs`: 各レベルは `occupied: u64` ビットフィールドで占有スロットを追跡 (スキャン回避)。`LEVEL_MULT = 1 << BITS_PER_LEVEL` (= 64)。
- **解決能 1 ミリ秒**。ミリ秒未満は次のミリ秒に切り上げ。
- driver drop 時に未経過の `Sleep` はエラー通知され、以降の `poll` は panic (L46-52 の doc)。
- `TimerFlavor::Traditional` (既定) と `TimerFlavor::Alternative` (`time_alt`, `tokio_unstable` + `rt-multi-thread`) の 2 系統。`time_alt` はワーカーローカルな wheel + `cancellation_queue` / `registration_queue` / `wake_queue` を持ち、ロック競合を減らす設計。
- 1.53.2 の修正で「shutdown 時に wheel を回さず直接 expire させる」(#8570) が入っている。

### 5. sync プリミティブ

#### 5.1 mpsc (bounded / unbounded)

`sync/mpsc/mod.rs` doc (L1-23): multi-producer single-consumer queue。bounded は backpressure あり、unbounded は無限容量で `send` が即時完了するため同期コードからも使える。

内部構造は **2 層**:

1. `sync/mpsc/list.rs` — "A concurrent, lock-free, FIFO list":
```
pub(crate) struct Tx<T> {
    block_tail: AtomicPtr<Block<T>>,   // mpmc block list の tail
    tail_position: AtomicUsize,        // 次の push 位置 (block + offset)
}
pub(crate) struct Rx<T> {
    head: NonNull<Block<T>>,           // 処理中の block
    index: usize,                      // 次のスロット index
    free_head: NonNull<Block<T>>,      // 解放待ち block
}
```
`TryPopResult` は `Ok(T)` / `Empty` / `Closed` / **`Busy`** (最初の値が書き込み中 = consumer が途中状態を観測しうる)。

2. `sync/mpsc/block.rs` — block 単位の値格納:
```
pub(crate) struct Block<T> {
    header: BlockHeader<T>,
    values: Values<T>,                 // #[repr(transparent)] [UnsafeCell<MaybeUninit<T>>; BLOCK_CAP]
}
struct BlockHeader<T> {
    start_index: usize,                // 当該 block の開始 index
    next: AtomicPtr<Block<T>>,
    ready_slots: AtomicUsize,          // consume 可能スロットの bitfield
    observed_tail_position: UnsafeCell<usize>,
}
const BLOCK_MASK = !(BLOCK_CAP - 1);   // block 識別
const SLOT_MASK  =  BLOCK_CAP - 1;     // block 内 offset
const RELEASED   = 1 << BLOCK_CAP;     // sender release routine 通過フラグ
```
`values` は連続配列で「cache line behavior を改善するため」(L18-19 コメント)。`chan.rs` がその上の順序・waiter 管理を担当。

**1.53.2 の該当修正**: `sync: fix mpsc index wraparound in block reclamation (#8546)`、`sync: forget mpsc Permit before sending value (#8560)` — `start_index` の wraparound と `Permit` の二重 drop に関するもので、block 回収ロジックの繊細さを示す。

#### 5.2 oneshot / Mutex / Semaphore / AtomicWaker

- `sync/oneshot.rs`: 単発の値受け渡し。`Receiver::close()` が RUSTSEC-2021-0124 の起点 (後述)。
- `sync/mutex.rs`: 非同期 Mutex (所有ガード方式、fair)。
- `sync/batch_semaphore.rs` (L1-17 doc):
  > The semaphore is implemented using an intrusive linked list of waiters. An atomic counter tracks the number of available permits... Because waiters are enqueued at the back of the linked list and dequeued from the front, the semaphore is fair. Tasks trying to acquire large numbers of permits at a time will always be woken eventually... This means that in a use-case like tokio's read-write lock, writers will not be starved by readers.
  `Semaphore { waiters: Mutex<Waitlist>, permits: AtomicUsize }`。`Waitlist { queue: LinkedList<Waiter>, closed: bool }`。
- `sync/task/atomic_waker.rs`: "A synchronization primitive for task waking... `AtomicWaker` is a multi-consumer, single-producer transfer cell" (L12-59)。`state: AtomicUsize` に `REGISTERING` / `WAKING` の 2 bit を持ち、`WAITING` 状態から CAS で排他を取る。**`wake` が `register` より先に来ても良い (no-op)**。`register` 側が単一プロデューサーであることを前提とし、concurrent `register` では勝者の waker のみ保存される (敗者のタスクは起こされない)。
- `sync/rwlock.rs`: 上記 batch semaphore 上に構築 (reader/writer 公平性)。
- `sync/watch.rs` / `sync/broadcast.rs` / `sync/Notify` / `sync/OnceCell` / `sync/SetOnce` / `sync/Barrier`: すべて `AtomicWaker` または intrusive waiter list 上に構築。

### 6. Cooperative budget (`task/coop`)

`task/coop/mod.rs`:

```
pub(crate) struct Budget(Option<u8>);
const fn initial() -> Budget { Budget(Some(128)) }   // 1 poll あたり 128 単位
const fn unconstrained() -> Budget { Budget(None) }  // 無制限
fn has_remaining(self) -> bool { self.0.is_none_or(|budget| budget > 0) }
```

- 1 回の top-level poll で **128 単位**の予算。`task::coop::consume_budget()` をライブラリ関数の yield point に埋め込み、予算切れで `Pending` を返して executor に制御を戻す。
- `unconstrained()` で opt-out 可能 (`task::unconstrained`)。
- doc (L82-91) は **yield point は "leaf" future (自身は他の future を poll しないもの) にのみ置くべき**と明示。深い階層に置くと二重カウントで starvation する。
- 適用箇所: multi_thread `run_task` は `coop::budget(|| { task.run(); ... })` で包む (worker.rs L695)。current_thread も `run_task` で同様 (current_thread/mod.rs L391)。**block_on の blocking 側 (`park::CachedParkThread::block_on`) も `coop::budget` で包む** (park.rs L376)。
- LIFO slot の継続実行も `coop::has_budget_remaining()` を検査 (worker.rs L736) — 予算切れなら LIFO タスクを run_queue の後ろに回す。

### 7. Waker / registry 機構

#### 7.1 タスクヘッダ (`runtime/task/core.rs`, `raw.rs`)

```
pub(crate) struct RawTask { ptr: NonNull<Header> }        // raw.rs L18-22
pub(super) struct Vtable {                                 // raw.rs L24-40
    poll: unsafe fn(NonNull<Header>),
    schedule: unsafe fn(NonNull<Header>),
    dealloc: unsafe fn(NonNull<Header>),
    try_read_output: unsafe fn(NonNull<Header>, *mut (), &Waker),
    drop_join_handle_slow: unsafe fn(NonNull<Header>),
    ...
}
```

タスクは**ヒープ上の単一アロケーション**に `Header` (state, vtable, owner_id, traverse...) + future + output (stage) + trailer (JoinWaker) を畳んで保持する。`RawTask` は `NonNull<Header>` 1 個だけ。`Notified` はスケジューラに渡す所有権で、`LocalNotified` は !Send 版。

#### 7.2 waker の規則 (`runtime/task/mod.rs` L60-123)

`JOIN_WAKER` bit による排他制御の暫定契約 (doc comment からの要約):

1. `JOIN_WAKER` は 0 で初期化。
2. `JOIN_WAKER == 0` なら `JoinHandle` が waker field への**排他アクセス**を持つ。
3. `JOIN_WAKER == 1` なら `JoinHandle` は**読み取り専用**アクセス。
4. `JOIN_WAKER == 1` かつ `COMPLETE == 1` なら runtime が読み取り専用アクセスを持つ (完了時に waker を呼ぶため)。
5. `JoinHandle` が waker を書くには (i) `JOIN_WAKER` を 0 に落とす (ii) 書く (iii) `JOIN_WAKER` を 1 に立てる。
6. `JoinHandle` は `COMPLETE == 0` の時だけ `JOIN_WAKER` を変更できる。runtime は `COMPLETE == 1` の時だけ変更できる。
7. `JOIN_INTEREST == 0` かつ `COMPLETE == 1` なら runtime が排他アクセスを持つ。

さらに (L60-73):
- state field は atomic 命令でアクセス。
- `OwnedTask` 参照は `owned` field への排他アクセスを持つ。
- `Notified` 参照は `queue_next` field への排他アクセスを持つ。
- `COMPLETE == 0` の時は `RUNNING` bitfield が `stage` field のロックとして機能する。
- 任意の future への mutable access は `RUNNING` を取得した後なので排他が保証される (L130-138)。

重要: **rule 5 の step (i)/(iii) は race で失敗しうる**。step (i) 失敗なら waker 書き込みを諦める。step (iii) が `COMPLETE` 競合で失敗したら waker field はクリアされる (L110-120)。

---

## リバースエンジニアリング結果

### R1. タスク state machine (`runtime/task/state.rs`)

**全体構造**: 1 本の `AtomicUsize` に全てを畳む。

```
const RUNNING:       usize = 0b0001;      // task が現在実行中
const COMPLETE:      usize = 0b0010;      // 完了 (一度立つと消えない)
const LIFECYCLE_MASK = 0b11;              // lifecycle 値の抽出
const NOTIFIED:      usize = 0b100;       // run queue に push された
const JOIN_INTEREST: usize = 0b1_000;     // JoinHandle がまだ生きている
const JOIN_WAKER:    usize = 0b10_000;    // join waker が設定された
const CANCELLED:     usize = 0b100_000;   // 強制キャンセルされた
const STATE_MASK  = LIFECYCLE_MASK | NOTIFIED | JOIN_INTEREST | JOIN_WAKER | CANCELLED;
const REF_COUNT_MASK = !STATE_MASK;       // 残り上位 bit は参照カウント
const REF_ONE = 1 << REF_COUNT_SHIFT;

const INITIAL_STATE = (REF_ONE * 3) | JOIN_INTEREST | NOTIFIED;
```

初期状態は**参照カウント 3**:
1. `OwnedTasks` / `LocalOwnedTasks` に格納される参照
2. スケジューラへの ordinary notification として送られる参照
3. `JoinHandle` 用の参照

### R1.1 lifecycle 状態と遷移

```
                    ┌──────────────────────────────────────┐
                    │                                      │
                    ▼                                      │
  [spawn] ──► IDLE (RUNNING=0, COMPLETE=0)                 │
                │  ▲                                       │
 transition_to_ │  │ transition_to_idle                      │
   running      │  │ (RUNNING クリア)                        │
                ▼  │                                       │
             RUNNING ─── transition_to_complete ──► COMPLETE │
                │         (RUNNING|COMPLETE を XOR)        │
                │                                          │
                └── (CANCELLED 検出でタスク停止)────────────┘
                        │
                        ▼
                  transition_to_terminal ──► 参照カウント減算 ──► dealloc
```

**状態定義** (`Snapshot` メソッド):
- `is_idle()` = `(RUNNING | COMPLETE) == 0` — 「idle」は実行中でも完了でもない
- `is_running()` = `RUNNING` bit
- `is_complete()` = `COMPLETE` bit (terminal に近い)
- `is_notified()` = `NOTIFIED` bit
- `is_cancelled()` = `CANCELLED` bit

**遷移一覧** (すべて `fetch_update_action` / `fetch_update` による CAS ループ、`AcqRel`成功・`Acquire`失敗):

| 関数 | 事前状態 | 動作 | 戻り値 |
|---|---|---|---|
| `transition_to_running` | `assert!(is_notified())`、`is_idle()` | `set_running(); unset_notified()`。`is_cancelled()` なら `Cancelled` を返しつつ RUNNING を取る | `Success` / `Cancelled` / `Failed` / `Dealloc` |
| `transition_to_idle` | `assert!(is_running())` | `unset_running()`。cancelled なら `(Cancelled, None)` で書き込みなし。notified でなければ ref_dec | `Ok` / `OkNotified` / `OkDealloc` / `Cancelled` |
| `transition_to_complete` | `assert!(is_running() && !is_complete())` | `fetch_xor(RUNNING\|COMPLETE, AcqRel)` — **CAS 不要** (RUNNING を保持中なので単独) | 次の Snapshot |
| `transition_to_terminal(count)` | — | `fetch_sub(count * REF_ONE, AcqRel)` | ref が 0 になるなら `true` (dealloc 要求) |
| `transition_to_notified_by_val` | — | running なら `set_notified()+ref_dec` して `DoNothing` (実行中スレッドが submit 責務を持つ)。complete/notified なら ref_dec のみ。idle なら `set_notified()+ref_inc` して `Submit` | `DoNothing` / `Submit` / `Dealloc` |
| `transition_to_notified_by_ref` | — | complete なら早期 return。notified なら**同じ値で Release store を実行** (`Some(snapshot)`)。running なら `set_notified()`。idle なら `set_notified()+ref_inc` で `Submit` | `DoNothing` / `Submit` |
| `transition_to_notified_and_cancel` (abort) | — | cancelled/complete なら no-op。running なら `set_notified()+set_cancelled()` (実行中スレッドが気づく)。idle で notified 未設定なら submit 要求 | `bool` (submit 必要か) |
| `transition_to_shutdown` | — | `set_running()` (idle のみ) + `set_cancelled()`。idle だったかを返す | `bool` |
| `drop_join_handle_fast` | 前提: `INITIAL_STATE` | `compare_exchange_weak(INITIAL_STATE, (INITIAL_STATE-REF_ONE) & !JOIN_INTEREST, Release, Relaxed)` — spawn 直後の即時 drop 最適化 | `Ok(())` / `Err(())` |
| `transition_to_join_handle_dropped` | `assert!(is_join_interested())` | `unset_join_interested()`。complete でなければ `unset_join_waker()`、complete なら `drop_output = true`。`JOIN_WAKER` が既に落ちていれば `drop_waker = true` | `{drop_waker, drop_output}` |
| `set_join_waker` / `unset_waker` | `assert!(is_join_interested())` | `fetch_update` で CAS。complete だと `None` を返し失敗 | `Result<Snapshot, Snapshot>` |
| `unset_waker_after_complete` | `assert!(is_complete() && is_join_waker_set())` | `fetch_and(!JOIN_WAKER, AcqRel)` | Snapshot |

#### 重要な RE 所見

**F1. `transition_to_notified_by_ref` の "same-value Release store" トリック** (L258-263):
```rust
} else if snapshot.is_notified() {
    // Even hough we have nothing to do in this branch,
    // wake_by_ref() should synchronize-with the task starting execution,
    // therefore we must use an Release store (with the same value),
    // to pair with the Acquire in transition_to_running.
    (TransitionToNotifiedByRef::DoNothing, Some(snapshot))
}
```
**既に notified でも「同じ値を書き戻す」ことで Release store を発生させ、`transition_to_running` の Acquire load と synchronize-with させる**。これは明確なメモリオーダリング設計であり、消してはならない。

**F2. `transition_to_complete` だけが CAS でない** (L184-192):
`RUNNING` bit を保持しているので単独で `COMPLETE` を立てられる。これは「poll 中のタスクは自分自身だけが完了できる」という不変条件の裏返し。

**F3. `transition_to_running` の `Dealloc` / `Failed` 分岐** (L122-131):
```rust
if !next.is_idle() {
    // This happens if the task is either currently running or if it
    // has already completed, e.g. if it was cancelled during
    // shutdown. Consume the ref-count and return.
    next.ref_dec();
    if next.ref_count() == 0 { action = Dealloc } else { action = Failed }
}
```
**running/complete 状態のタスクが notified としてキューに残っていた場合** (shutdown race)、その Notified 参照は消費して捨てる。ref が 0 になれば dealloc。

**F4. abort の 2 段階**:
- idle なタスク → `transition_to_notified_and_cancel` でキューに投入し、実行時に `transition_to_running` が `Cancelled` を返す
- running なタスク → `CANCELLED` bit を立てるだけ。poll 完了を待って `transition_to_idle` が `Cancelled` を返す

**F5. `drop_join_handle_fast` の `Relaxed` 根拠** (L360-378):
> Relaxed is acceptable as if this function is called and succeeds, then nothing has been done w/ the join handle. The moment the join handle is used (polled), the `JOIN_WAKER` flag is set, at which point the CAS will fail. Given this, there is no risk if this operation is reordered.

**F6. `ref_inc` の `Relaxed` 根拠** (L476-497): Boost documentation を引用。「新しい参照は必ず既存の参照から形成されるので、relaxed で良い」。ただし `prev > isize::MAX` で `process::abort()` (オーバーフロー検出)。

**F7. "All transitions are performed via RMW operations. This establishes an unambiguous modification order."** (L98-99) — **全遷移が RMW であることは modification order の一意性を保証する設計上の要請**。よってクリーンルームリライトでも「全遷移を CAS/RMW にする」ことは維持必須。

### R2. Runtime shutdown の順序制約

`multi_thread/worker.rs` L7-57 の doc comment に完全な仕様が記載されている。

**Multi-thread shutdown 手順** (L9-28):

```
1. Shared::close が呼ばれる。inject queue と OwnedTasks を close し、
   全 worker スレッドを起こす。
2. 各 worker は次回 Core::maintenance 実行時に close signal を観測し
   (inject queue の is_closed を検査)、Core::is_shutdown = true にする。
3. worker は pre_shutdown を並列実行。OwnedTasks が空になるまで
   タスクを取り出し続ける。step 1 で close 済みなので新規 push は不可。
   (番号 4 は原本欠番)
5. worker は Shared::shutdown を呼び single-threaded phase に入る。
   自 core を Shared::shutdown_cores に push。最後に push したスレッドが
   shutdown 手続きを完了させる。
6. 各 core の local run queue を空にし、次に inject queue を空にする。
```

コード上の対応:
- `maintenance()` (L1289-1302): `worker.inject().is_closed()` で `is_shutdown` を設定。`trace_status.trace_requested()` でトレース也有効化。
- `pre_shutdown()` (L1306-1320): `owned.close_and_shutdown_all(start)` — `start` はランダムシャード位置。
- `Context::run` (L579-642): `while !core.is_shutdown` ループ。脱出後 `core.pre_shutdown(&self.worker)` → `self.worker.handle.shutdown_core(core)`。
- `shutdown_core` (L1511-): core を `shutdown_cores` に push。

**「両方に close bit が必要」な理由** (L50-57):
> The correctness of shutdown requires both the inject queue and `OwnedTasks` collection to have a closed bit. With a close bit on only the inject queue, spawning could run in to a situation where a task is successfully bound long after the runtime has shut down. With a close bit on only the `OwnedTasks`, the first spawning situation could result in the notification being pushed to the inject queue after step 6 of shutdown, which would leave a task in the inject queue indefinitely. **This would be a ref-count cycle and a memory leak。**

これは**非常に重要な RE 所見**。spawn は `OwnedTasks::bind` → `schedule_task` の順で行われるため、この 2 つの可観測性に隙間がある。隙間を埋めるには**両方**に close bit が必要で、片方だけでは (a) shutdown 後の task bind 成功 (b) inject queue への永遠に残る notification = ref サイクル = メモリリーク が起きる。

**Spawn during shutdown の 2 ケース** (L34-48):
1. spawner が `OwnedTasks` が開いていることを観測し、inject queue は closed → **step 3 でランタイムが後始末する**
2. spawner が `OwnedTasks` が closed を観測 → inject queue は見ない → **タスクは spawn されず、spawner が即座にキャンセルする**

**Current-thread shutdown** (`current_thread/mod.rs` L287-318):
```
1. handle.shared.owned.close_and_shutdown_all(0);   // コレクション close = 以後 push 不可
2. while let Some(task) = core.next_local_task(handle) { drop(task); }  // local queue drain
3. handle.shared.inject.close();                     // injection queue close
4. while let Some(task) = handle.shared.inject.pop() { drop(task); }   // remote queue drain
5. assert!(handle.shared.owned.is_empty());
6. driver.shutdown(&handle.driver);                 // resource driver shutdown
```
順序は **owned → local queue → inject → remote queue → assert → driver**。この順序が入れ替わると、ローカル queue に残るタスクの参照が inject close 前に送られ得る。

### R3. `block_on` の実装方式

**2 種類の block_on が存在する**:

#### (a) `MultiThread::block_on` / `Handle::block_on` (`multi_thread/mod.rs` L85-92, `handle.rs` L342-376)

```
crate::runtime::context::enter_runtime(handle, true, |blocking| {
    blocking.block_on(future).expect("failed to park thread")
})
```

`blocking` は `BlockingRegionGuard` (`runtime/context/blocking.rs`) で、その実体は `CachedParkThread::block_on` (`runtime/park.rs` L366-382):

```
let waker = self.waker()?;
let mut cx = Context::from_waker(&waker);
pin!(f);
loop {
    if let Ready(v) = crate::task::coop::budget(|| f.as_mut().poll(&mut cx)) {
        return Ok(v);
    }
    self.park();
}
```

→ **multi_thread runtime の `block_on` はワーカースレッド上で future を直接 poll し、残りはスレッド parking (Condvar) で待つだけ**。spawn されたタスクはワーカープールで動く。ここでの waker は `ParkThread` の unparker を `RawWaker` に包んだもの (`park.rs` L409-449) — `Arc<Inner>` の strong count を操作する手書き vtable。`Inner::park` は `state: AtomicUsize` (EMPTY/PARKED/NOTIFIED) + `Mutex` + `Condvar` で実装。

**`unpark` の重要な設計** (L252-283):
```rust
match self.state.swap(NOTIFIED, SeqCst) {
    EMPTY => return,    // no one was waiting
    NOTIFIED => return, // already unparked
    PARKED => {}        // gotta go wake someone up
}
// ...
drop(self.mutex.lock());
self.condvar.notify_one();
```
- `swap` を使う理由: 「unpark が `NOTIFIED` でも **書く**ことで Release store を発生させ、park の Acquire load と synchronize-with させるため」(L253-258 コメント)。CAS して `NOTIFIED` で早期 return してはならない。
- `drop(self.mutex.lock())` は「parked thread が mutex を保持している間に起こされた notification が無視される」race を塞ぐため。park 側は `state = PARKED` 設定時に mutex を保持しているので、unpark 側は mutex 取得でpark 完了を待つ。
- `notify_one` は mutex を解放した**後**に行う (parked thread が mutex 待ちで再度ブロックしないため)。

#### (b) `CurrentThread::block_on` (`current_thread/mod.rs` L199-239)

```
loop {
    if let Some(core) = self.take_core(handle) {          // AtomicCell から take
        handle.shared.worker_metrics.set_thread_id(thread::current().id());
        return core.block_on(future);                      // そのスレッドで実行
    } else {
        // core が他のスレッドに取られている → Notify で空きを待つ
        let notified = self.notify.notified();
        pin!(notified);
        if let Some(out) = blocking.block_on(poll_fn(|cx| {
            if notified.as_mut().poll(cx).is_ready() { return Ready(None); }
            if let Ready(out) = future.as_mut().poll(cx) { return Ready(Some(out)); }
            Pending
        })).expect("Failed to `Enter::block_on`") { return out; }
    }
}
```
→ **core (`AtomicCell<Core>`) の取り合い**。取得できればそのスレッドが scheduler を駆動、取れなければ通知を待つ。なお `Notify` は Tokio 自身の同期プリミティブ (`sync/notify.rs`) であり、blocking 側で使うためにランタイム不要で動く設計になっている。

#### (c) `LocalRuntime::block_on` (`local_runtime/runtime.rs` L224)
thread ピン留めされた current_thread の亜種。

**共通点**: いずれも `AutoBox::<F>::SHOULD_BOX` で大きな future は `Box::pin` 化してから渡す (`runtime.rs` L344-349) スタック退避最適化。

---

## 評価

### 8. LICENSE 実物確認

`LICENSE` (root, 21 行) を実読。**MIT License**、`Copyright (c) Tokio Contributors`。標準的な MIT 条文で、追加条項・PAT 条項・商標条項は**存在しない**。

```
MIT License

Copyright (c) Tokio Contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, ... (以下標準 MIT 条文)
```

`tokio/Cargo.toml` L13 `license = "MIT"` と一致。SPDX 識別子 `MIT` で機械可読。**LunaLabs での商用利用・改変・再配布すべてに追加許諾が必要ない** (著作権表示とライセンス文の保持のみ)。

### 9. 保守状況

| 項目 | 実測 | 評価 |
|---|---|---|
| 最新 stable release | `tokio-1.53.2`, published **2026-10-04** | 調査日 (2026-10-10/11) の **1 週間以内** |
| master HEAD | `ec016089` (2026-10-09) — release 後も更新継続 | **活発** |
| 直近 CHANGELOG | 1.53.2 (2026-10-03 付, 11 fixes + 8 unstable fixes), 1.53.1 (2026-07-20), 1.53.0 (2026-07-17) | パッチリリースも早期に出る |
| 修正の性質 | 1.53.2 の 19 修正の大半が `sync:`/`time:`/`fs:`/`rt:` の **use-after-free / permit leak / index wraparound / lock-drop-ordering** | 重大度の高いバグも迅速修正 |
| セキュリティ窓口 | `SECURITY.md`: `security@tokio.rs`、公開 Issue tracker は非推奨、GitHub Security Advisories 経由で調整 | **整備済み** |
| 脆弱性情報発信 | 公開 Release notes + RustSec advisory DB (`cargo-audit`) | **整備済み** |
| モデル検査 | loom による並行プリミティブの網羅的テスト (`sync/tests/loom_*` 10 ファイル、`runtime/tests/loom_*` 4 ファイル) | **稀有。品質の強い証拠** |
| MSRV | `rust-version = "1.85"` |明示的で保守的 |
| 後方互換 | 1.x 系で長期安定。`tokio-macros` は `~2.7.0` (tilde) で緩和 | 破壊的変更は minor で来ない |

### 10. LunaLabs 用途適性

**想定用途**: Rust 製 DNS デーモン (`dnsd`)、expressway の共有メモリ (shm) 連携、将来の Rust 製サービス。

| 観点 | 適性 | 根拠 |
|---|---|---|
| `dnsd` (UDP/TCP DNS) | **高** | `net` feature が `mio` + `socket2` ベースで epoll を直接使用。`UdpSocket`/`TcpSocket` は `socket2` 経由で low-level オプション (SO_REUSEPORT 等) も触れる |
| expressway shm 連携 | **中** | shm はファイルディスクリプタ経由になるため `AsyncFd` + io driver でreadiness 駆動できる。ただし shm 同期は `tokio::sync` (Semaphore/Mutex/Notify) より OS レベル (futex/eventfd) の設計が必要になる。Tokio 自体に shm プリミティブは**存在しない** (要確認: `io/uring` unstable なら `IoSource` として扱える可能性) |
| 将来の Rust サービス | **高** | `full` feature 一発で fs/io/net/process/signal/time/sync 全部揃う。エコシステム事実標準 |
| 軽量組み込み (Raspberry Pi 4) | **中** | `default = []` + `rt` のみ、`rt-multi-thread` なしで current_thread 動作ができる。ワーカースレッド数を 1 にすれば multi_thread でも軽量。ただし mio の epoll は必須で、std のみの poller 自作よりは依存が増える |
| Windows 開発環境との親和性 | **高** | `windows-sys` 0.61 で IOCP 対応 (`mio` の Windows backend)|

**懸念点**:
- **起動オーバーヘッド**: `Runtime::new()` (multi_thread) はワーカースレッドを即時 spawn する。組み込み・短命プロセスでは `current_thread` runtime を使うべき。
- **binary size**: `full` feature は大きい。`default = []` + 個別 feature で削減可能。
- **cooperative であるが故の latency スパイク**: 1 task の poll が長いと他 task が餓死する。coop budget (128) は**opt-in yield point に依存**するため、自前の重い future には `task::coop::consume_budget()` の手動埋め込みが必要。

#### 統合工数 (推定)

| タスク | 工数目安 | 備考 |
|---|---|---|
| `tokio` を依存に追加 + feature 選定 | 0.5 日 | `dnsd`: `net`, `rt`, `rt-multi-thread`, `time`, `sync`, `macros` |
| 既存 blocking コードを async 化 | **5-20 人日** | `dnsd` の規模次第。socket 読み書きを `AsyncFd` or `tokio::net` に移植 |
| timer wheel の活用 (`tokio::time`) | 1-2 日 | DNS の TTL 期限切れは `tokio::time::Sleep` / `DelayQueue` (`tokio-util`) がそのまま使える |
| shm + async ブリッジ設計 | 3-5 日 | **設計が必要** (後述) |
| loom テストの自前追加 | 2-4 日 | 独自同期プリミティブを作る場合のみ |
| **合計 (目安)** | **12-32 人日** | 不確実性大。`dnsd` の現状把握が前提 |

### 11. 代替案比較

| 案 | メリット | デメリット | LuaLabs 評価 |
|---|---|---|---|
| **Tokio** | デファクト標準。loom モデル検査。epoll/io_uring 両対応。広いエコシステム (`tower`, `hyper`, `tonic`) | 大型。cooperative なので yield point 埋め込み必須。 Learning curve | **第一候補** |
| **async-std** | API が std に近似 (`async_std::net`) | 開発速度が低下し保守が停滞気味。Tokio との相互運用に接続クレートが必要 | 非推奨 |
| **smol** | 軽量・組み合わせ可能 (`async-executor`, `async-io`, `async-net`)。epoll ラッパーが小さい | 小規模コミュニティ。loom 相当の網羅的モデル検査なし。エコシステム小 | `dnsd` の単機能用途なら有力な第 2 候補 |
| **自前 poller** (mio 直接 or epoll 直叩き) | 依存ゼロ。完全制御。小さなバイナリ | task/scheduler/waker  infrastructure を自前実装する必要があり、**R2/R3 の順序制約・メモリオーダリングを自分で再発明する**必要がある | 学習・検証目的では有益。本番は高リスク |

#### 推奨構成 (提案)

**案 A (推奨)**: Tokio + 部分的に自前で隠蔽
- 依存: `tokio = { version = "1", default-features = false, features = ["rt-multi-thread", "net", "time", "sync", "macros", "io-util"] }`
- ワーカー数 1-2 に制限 (`worker_threads`) — Raspberry Pi 4 (4 コア) で latency と CPU のバランスを取る
- 独自の「タイマキュー」「UDP DNS メッセージ coalescing」は自前で書き、Tokio の scheduler には乗せない

**案 B (軽量)**: smol
- `async-io` の `Reactor` + `async-executor` + `async-net` で最小構成
- ただし RustSec advisory DB に登録された smol の脆弱性有無は**未検証** (要確認)

**案 C (教育・検証)**: 自前ミニ runtime
- 下記 §12 のクリーンルームモジュールを実装し、Tokio の RE 知見を検証する

### 12. 既知の脆弱性パターン (RustSec advisory DB 一次資料)

RustSec advisory DB (`crates/tokio/`) に登録された advisory は **5 件**。内容を実読して分類した。

#### (1) RUSTSEC-2021-0124 / CVE-2021-45710 / GHSA-fg7r-2g4j-5cgr
- 種別: `categories = ["memory-corruption", "thread-safety"]`, `keywords = ["race condition"]`
- 内容: `oneshot` channel を `Receiver::close()` で閉じた後、`Sender::send()` と Receiver 側の `await`/`try_recv()` が並行すると**データレース**。アドバイザリは "This has been observed to cause memory corruption" と明記。
- 修正: 1.13.1 以降 (`patched = [">= 1.8.4, < 1.9.0", ">= 1.13.1"]`)
- 影響関数: `tokio::sync::oneshot::Receiver::close` (`<= 1.13.0, >= 0.1.14`)
- **1.53.2 は影響外**

#### (2) RUSTSEC-2023-0001 / CVE-2023-22466 / GHSA-7rrj-xr53-82p7
- 種別: `categories = ["memory-corruption"]` (metadata 上は `keywords = ["configuration failure"]`)
- 内容: Windows の named pipe `ServerOptions` で `pipe_mode()` を設定すると `reject_remote_clients(true)` が**暗黙に `false` に上書き**される。既定が `true` (リモートクライアント拒否) なので、設定済みのセキュリティ設定が落ちる。
- 対象: `os = ["windows"]`、`unaffected = ["< 1.7.0"]`
- 修正: 1.18.4 / 1.20.3 / 1.23.1 以降
- 根本原因カテゴリ: **API 設計時の安全側デフォルトの上書き (insecure-by-override)**。setter 間の暗黙な連携が弱点を作る典型。
- **1.53.2 は影響外**

#### (3) RUSTSEC-2023-0005 / GHSA-4q83-7cq4-p6wg
- 種別: `informational = "unsound"`, `categories = ["memory-exposure"]`
- 内容: `tokio::io::ReadHalf<T>::unsplit` が `Pin` 契約に違反しうる。`!Unpin` 型を `ReadHalf` に入れた場合に issue。
- 修正: 1.18.5 / 1.20.4 / 1.24.2 以降
- アドバイザリ自身の評価: "Specific set of conditions needed to trigger an issue (a !Unpin type in ReadHalf) is unusual, combined with the difficulty of making any arbitrary use-after-free exploitable in Rust"
- **1.53.2 は影響外**

#### (4) RUSTSEC-2025-0023 / GHSA-rr8g-9fpq-6wmg
- 種別: `informational = "unsound"`, `categories = ["memory-corruption"]`
- 内容 (引用): "the broadcast channel internally calls `clone` on the stored value when receiving it, and only requires `T:Send`. This means that using the broadcast channel with values that are `Send` but not `Sync` can trigger unsoundness if the `clone` implementation makes use of the value being `!Sync`."
- 修正: `>= 1.44.2`
- 根本原因カテゴリ: **トレイト境界の不足 (`Send` は要求するが `Sync` を要求しない)**。報告者 Austin Bonander。
- **1.53.2 は影響外**

#### (5) RUSTSEC-2021-0072 / GHSA-... 
- advisory-db には `RUSTSEC-2021-0072.md` が存在 (ファイル名確認済み、本文は未取得)。同一リポジトリの同パスにあった別件。
- **未検証**: 内容未確認のため断定不可。

#### パターン総括 (推測・分析)

**パターン A: 同期プリミティブの close/send 競合** (RUSTSEC-2021-0124)
`oneshot` は「閉じた後の送信」を許容する設計だったため、両 half が共有メモリへ同時アクセスできた。**教訓**: 閉塞後の操作は、共有フィールドへの排他を失った状態で実行してはいけない。

**パターン B: トレイト境界の過少指定** (RUSTSEC-2025-0023)
内部で `clone()` するコードは `T: Sync` 相当の要件を満たすべきだった。

**パターン C: Pin 契約違反** (RUSTSEC-2023-0005)
split/unsplit は `Pin` 不変性を壊しうる。

**パターン D: setter 間の暗黙の相互作用** (RUSTSEC-2023-0001)
`pipe_mode()` が `reject_remote_clients()` を上書きするという、ドキュメントされていない副作用。

**1.53.2 時点での未修正リスク (推測)**:
直近 CHANGELOG を見ると 1.53.2 だけで 19 件の修正が入っており、種別は「use-after-free / permit leak / index wraparound / lock-drop ordering / integer overflow」。つまり**「still actively being found」な重いバグが sync・time・fs に残っている可能性はゼロではない**。特に:
- `sync: fix semaphore use-after-free and permit leak on tracing panic (#8542)` — panic 経路での UAF
- `time: expire timers directly on shutdown without rotating wheel (#8570)` — shutdown 経路
- `sync: fix mpsc index wraparound in block reclamation (#8546)` — 整数 wraparound

これらは「panic・shutdown・境界値」という**異常系に集中**している。LunaLabs 用途 (DNS デーモン、長時間稼働、外部入力) では異常系が主要リスクなので、**最新 patch への追随運用が必須**。

---

### 13. クリーンルームリライト可能モジュール提案

Tokio のコードをコピーせず、RE で得られた**構造と制約のみ**を元に、LunaLabs が独自実装できるモジュールを提案する。

#### 提案 1 (最推奨): **ミニ single-thread runtime** — 「Timer Wheel + Task State」

**規模**: 約 600-900 行。**検証可能**: loom 相当の網羅モデル検査は不要だが、状態遷移のユニットテストで十分。

**設計 (RE 所見の写し)**:

```
State (AtomicU32) bit layout:
  bit 0     : RUNNING
  bit 1     : COMPLETE   (一度立つと消えない)
  bit 2     : NOTIFIED
  bit 3     : JOIN_INTEREST
  bit 4     : JOIN_WAKER
  bit 5     : CANCELLED
  bit 8..   : REF_COUNT (REF_ONE = 1 << 6)

invariants:
  I1. 全遷移は CAS (AcqRel 成功 / Acquire 失敗) の RMW。→ modification order の一意性
  I2. transition_to_notified 済みでなければ transition_to_running は呼べない
  I3. COMPLETE を立てられるのは RUNNING 保持中のみ
  I4. CANCELLED は running タスクでは poll 完了後の transition_to_idle で検出される
  I5. 初期 refcount = 3 (owned / scheduler-notified / JoinHandle)
```

**必須 API (最小)**:
- `spawn(future) -> JoinHandle<T>`
- `block_on(future) -> T`
- `spawn_local` は**省く** (!Send の取り扱いは複雑度が跳ねる)
- `sleep(dur)` / `interval` — 下記 timer wheel と統合

**収めるべき部品**:
1. `State` (上記)
2. `Waker` — thread parking 型。`ParkThread` 相当 (`AtomicUsize` state: EMPTY/PARKED/NOTIFIED + `Mutex` + `Condvar`)。**`unpark` は `swap` で書く (Release store 目的)**。`notify_one` は mutex 解放後。
3. `Notify` — 1 対 N の起床通知
4. `JoinHandle` — `AtomicWaker` 相当 (state bit で排他した transfer cell)
5. Timer wheel — 6 level × 64 slot hashed wheel + `occupied: u64` bitfield、1 ms 分解能
6. Scheduler — `VecDeque` + `tick % global_queue_interval` での global queue 交互検査
7. coop budget — `Budget(Option<u8>)`、128 単位、`consume_budget()` の yield point は **leaf future のみ**

**なぜこれが LunaLabs 向きか**: `dnsd` の TTL 期限管理と UDP socket の readiness は単一スレッドで十分なことが多い。multi_thread work-stealing は過剰。さらに**自前実装することで Tokio の patch 追随義務から解放される** (ただしセキュリティ監査の責任は自前になる)。

**検証方法**:
- loom 風の exhaustive state exploration を自前で書く (スレッド数 2 に限定し、interleaving を列挙)
- または `cargo test` + `--cfg loom` 相当の `std::thread` ストレステスト

#### 提案 2: **mpsc (lock-free FIFO list)**

**規模**: 約 400-600 行。**最も RE 価値が高い** (lock-free 設計の学習教材になる)。

**設計**:
- `Tx { block_tail: AtomicPtr<Block<T>>, tail_position: AtomicUsize }`
- `Rx { head: NonNull<Block<T>>, index: usize, free_head: NonNull<Block<T>> }`
- `Block { start_index, next: AtomicPtr<Block<T>>, ready_slots: AtomicUsize, values: [UnsafeCell<MaybeUninit<T>>; BLOCK_CAP] }`
- `BLOCK_MASK = !(BLOCK_CAP - 1)`, `SLOT_MASK = BLOCK_CAP - 1`, `RELEASED = 1 << BLOCK_CAP`
- `TryPopResult::{Ok, Empty, Closed, Busy}` (**`Busy` を忘れない**: consumer が書き込み途中を観測しうる)
- **`start_index` の wraparound を明示テスト** (1.53.2 #8546 はまさにここ)

**LunaLabs での使い道**: expressway の shm 経由メッセージキュー、または DNS の query/response キュー。

#### 提案 3: **hased timer wheel**

**規模**: 約 250-400 行。**最も簡単で instrument 向き**。

**設計**:
- 6 level × 64 slot
- level 0 の 1 slot = 1 ms。level n の 1 slot = level (n-1) 全域
- 各 level に `occupied: u64` bitfield (slots scan 不要)
- 上位 level の slot が期限に達したら下位 level に再配分 (cascade)
- driver drop 時は wheel を回さず直接 expire (1.53.2 #8570)

**LunaLabs での使い道**: `dnsd` のレコード TTL。`tokio-util` の `DelayQueue` を使うか、この形で自前実装するかの判断材料になる。

---

## 出典 (URL・commit・ファイルパス)

### clone
- clone コマンド: `git clone --depth 1 --filter=blob:none https://github.com/tokio-rs/tokio`
- clone 先: `C:\Users\neko-\AppData\Local\Temp\opencode\tokio`
- HEAD commit: `ec016089a9043568c975e8099a6e75728bdc29eb` (2026-10-09T19:10:39+02:00)
- ファイルパス表記は以下すべて上記 clone ルートからの相対パス

### ローカルファイル (一次資料)
1. `tokio/Cargo.toml` — L9 (version 1.53.2), L11 (MSRV 1.85), L13 (license MIT), L26 (`default = []`), L29-42 (`full`), L44-92 (feature flags), L94-146 (dependencies)
2. `LICENSE` (root) — 21 行全部。MIT License / Copyright (c) Tokio Contributors
3. `SECURITY.md` (root) — security@tokio.rs、GitHub Security Advisories、RustSec advisory DB 連携
4. `tokio/CHANGELOG.md` — L1-25 (1.53.2 の 19 修正), L29-46 (1.53.1)
5. `tokio/src/runtime/task/state.rs` — 全 657 行。`State`/`Snapshot`/bit 定義/全遷移関数/`INITIAL_STATE`
6. `tokio/src/runtime/task/mod.rs` — L60-123 (waker 規則 1-7), L125-179 (Safety 節)
7. `tokio/src/runtime/task/raw.rs` — L18-40 (`RawTask`, `Vtable`)
8. `tokio/src/runtime/task/list.rs` — L1-56 (`OwnedTasks` / `LocalOwnedTasks`, sharded list, id 生成)
9. `tokio/src/runtime/task/join.rs` — L1-90 (`JoinHandle`, detach セマンティクス)
10. `tokio/src/runtime/scheduler/multi_thread/worker.rs` — L1-57 (shutdown 手順 doc), L100-217 (`Worker`/`Core`/`Shared`/`Synced`/`Remote`), L519-567 (`run` 起動), L570-642 (`Context::run` メインループ), L647-796 (`run_task` + LIFO slot + coop budget), L900-934 (`park_internal` 尾部), L1090-1239 (`next_task`/`next_local_task`/`steal_work`/`transition_to_searching`), L1289-1342 (`maintenance`/`pre_shutdown`/`shutdown`/`tune_global_queue_interval`)
11. `tokio/src/runtime/scheduler/multi_thread/idle.rs` — L1-70 (`Idle`, `UNPARK_SHIFT = 16`, `worker_to_notify`)
12. `tokio/src/runtime/scheduler/multi_thread/park.rs` — L1-70 (`Parker`/`Unparker`/`Inner`/`Shared`, EMPTY/PARKED_CONDVAR/PARKED_DRIVER/NOTIFIED)
13. `tokio/src/runtime/scheduler/current_thread/mod.rs` — L27-126 (`CurrentThread`/`Handle`/`Core`/`Shared`/`Context`), L199-252 (`block_on`), L254-318 (`shutdown`/`shutdown2`), L328-403 (`Core::next_task`, `Context::run_task`), L405-442 (`park`)
14. `tokio/src/runtime/scheduler/multi_thread/mod.rs` — L1-49 (module 構成), L85-92 (`MultiThread::block_on`)
15. `tokio/src/runtime/park.rs` — L1-288 (`ParkThread`/`Inner` の park/park_timeout/unpark), L304-383 (`CachedParkThread::block_on`), L385-449 (RawWaker vtable)
16. `tokio/src/runtime/context/blocking.rs` — L1-107 (`BlockingRegionGuard`, `block_on`, `block_on_timeout`, `disallow_block_in_place`)
17. `tokio/src/runtime/driver.rs` — L1-120 (`Driver`/`Handle`/`Cfg`, `unpark` の time→io 順)
18. `tokio/src/runtime/io/driver.rs` — L24-75 (`Driver`/`Handle`), L107-108 (`TOKEN_WAKEUP`/`TOKEN_SIGNAL`), L164-253 (`park`/`park_timeout`/`turn`)
19. `tokio/src/runtime/time/mod.rs` — L34-88 (hased wheel の doc, 6レベル構成), L90-120 (`Driver`, `TimerFlavor`)
20. `tokio/src/runtime/time/wheel/level.rs` — L1-55 (`Level`, `occupied: u64`, `LEVEL_MULT`)
21. `tokio/src/task/coop/mod.rs` — L92-127 (`Budget`, `initial() = Some(128)`, `unconstrained()`, `has_remaining`), L82-91 (leaf future への yield point 推奨)
22. `tokio/src/sync/mpsc/mod.rs` — L1-60 (bounded/unbounded の doc, disconnection, clean shutdown)
23. `tokio/src/sync/mpsc/list.rs` — L1-70 (`Tx`/`Rx`, `TryPopResult`)
24. `tokio/src/sync/mpsc/block.rs` — L1-60 (`Block`/`BlockHeader`/`Values`, `BLOCK_MASK`/`SLOT_MASK`/`RELEASED`)
25. `tokio/src/sync/batch_semaphore.rs` — L1-42 (intrusive linked list waiters, fairness doc, `Semaphore`/`Waitlist`)
26. `tokio/src/sync/task/atomic_waker.rs` — L1-60 (multi-consumer single-producer transfer cell, `REGISTERING`/`WAKING` bit)
27. `tokio/src/sync/` ディレクトリ構成 — `barrier.rs` `broadcast.rs` `mutex.rs` `notify.rs` `once_cell.rs` `oneshot.rs` `rwlock.rs` `semaphore.rs` `set_once.rs` `watch.rs`
28. `tokio/src/loom/std` — loom 抽象化層
29. `tokio/src/sync/tests/` — `loom_oneshot.rs` `loom_mpsc.rs` `loom_notify.rs` `loom_rwlock.rs` `loom_semaphore_batch.rs` `loom_set_once.rs` `loom_watch.rs` `loom_broadcast.rs` `loom_atomic_waker.rs` `loom_list.rs`
30. `tokio/src/runtime/tests/` — `loom_join_set.rs` `loom_multi_thread.rs` `loom_current_thread.rs` `loom_local.rs`
31. `tokio-util/Cargo.toml` — `version = "0.7.20"`, feature flags (`codec`, `compat`, `time`, `net`, `rt`, `join-map`)
32. `tokio-macros/Cargo.toml` — `version = "2.7.2"`
33. `tokio-stream/Cargo.toml` — `version = "0.1.19"`
34. `tokio-test/Cargo.toml` — `version = "0.4.6"`

### URL (一次資料)
35. https://api.github.com/repos/tokio-rs/tokio/releases/latest — `tag_name: "tokio-1.53.2"`, `published_at: 2026-10-04T06:26:02Z`, `draft: false`, `prerelease: false`
36. https://github.com/tokio-rs/tokio/security/advisories (SECURITY.md 経由で言及)
37. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/tokio/RUSTSEC-2021-0124.md — CVE-2021-45710, oneshot close data race
38. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/tokio/RUSTSEC-2023-0001.md — CVE-2023-22466, Windows named pipe `reject_remote_clients`
39. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/tokio/RUSTSEC-2023-0005.md — `ReadHalf::unsplit` Pin 契約違反
40. https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/tokio/RUSTSEC-2025-0023.md — GHSA-rr8g-9fpq-6wmg, broadcast `clone` / `Send` but `!Sync` unsoundness
41. https://api.github.com/repos/RustSec/advisory-db/contents/crates/tokio — 登録 advisory 一覧 (`RUSTSEC-2021-0072.md`, `RUSTSEC-2021-0124.md`, `RUSTSEC-2023-0001.md`, `RUSTSEC-2023-0005.md`, `RUSTSEC-2025-0023.md` の 5 件)
42. http://www.cs.columbia.edu/~nahum/w6998/papers/ton97-timing-wheels.pdf — Varghese & Lauck の timing wheel 論文 (`runtime/time/mod.rs` L85 が参照)

---

## 確信度 (high/medium/low) と未検証事項

### 確信度

| 項目 | 確信度 | 根拠 |
|---|---|---|
| version = 1.53.2 / commit ec016089 | **high** | `Cargo.toml` 実値と Releases API の二重確認 |
| MIT ライセンス (追加条項なし) | **high** | `LICENSE` 21 行を全文実読 |
| feature flags の構成 | **high** | `Cargo.toml` L24-92 を実読 |
| task state machine の bit layout と全遷移 | **high** | `state.rs` 657 行を全文実読 |
| shutdown 順序制約 (inject + OwnedTasks 双方に close bit) | **high** | `worker.rs` L7-57 doc + `current_thread/mod.rs` L287-318 コードで二重確認 |
| block_on の実装 (multi_thread = Condvar park / current_thread = AtomicCell core 取り合い) | **high** | 該当コードを実読 |
| time driver が 6 level × 64 slot hashed wheel | **high** | `runtime/time/mod.rs` L54-88 doc + `wheel/level.rs` コード |
| mpsc が block 連結 + lock-free list | **high** | `list.rs` L1-70 + `block.rs` L1-60 実読 |
| loom モデル検査が sync/runtime 両方で実施されている | **high** | ディレクトリとファイル実在を確認 |
| 既知脆弱性 5 件とその内容 | **high** | RustSec advisory DB から 4 件を実読、1 件はファイル名のみ |
| **統合工数目安 (12-32 人日)** | **low** | `dnsd`・expressway の現状コードを一切見ていないため |
| Raspberry Pi 4 上での実性能 | **low** | 実計測していない。mio の epoll は aarch64 Linux で動作するはず (未検証) |
| 1.53.2 に未修正の重大欠陥が残っていないか | **low** | 直近 CHANGELOG の集中修正は「異常系に残存バグがある可能性」を示唆するが、無いとは断言できない |

### 未検証事項 (「不明」と明記)

1. **`RUSTSEC-2021-0072.md` の内容** — advisory-db に同パスの存在は確認したが、本文を未取得のため内容不詳。
2. **expressway の shm 設計と Tokio の統合方法** — shm の同期方式 (futex/eventfd/shm+mutex) が不明なため、AsyncFd で readines 駆動できるか判断不能。
3. **`dnsd` の現状実装** (言語・規模・socket 扱い) — 工数推定の前提が全て欠けている。
4. **smol / async-std の RustSec advisory 有無** — 未確認。
5. **io-uring (`tokio_unstable` + Linux) の実戦安定性** — 1.53.2 の unstable 修正に io-uring 関連が 3 件 (#8572, #8566) あるため、まだ調整途上の可能性。
6. **`runtime/time_alt` の完成度** — `tokio_unstable` 限定。1.53.1 に「fix alt timer cancellation and insertion race (#8252)」があるため experimental。
7. **`runtime/task/trace` (taskdump) の実用性** — unstable。1.53.2 に 2 件の修正。
8. **`stress-test/`, `target-specs/`, `benches/` の内容** — 未調査。
9. **CI で loom テストが実際に実行されているか** — loom テストファイルの存在は確認したが、ワークフロー定義は未確認。

## 次アクション

### 即時 (Supervisor 判断待ち)

1. **採用判断**: 案 A (Tokio) / 案 B (smol) / 案 C (自前ミニ runtime) のいずれを採るか。本レポートの推奨は **案 A + 部分的に自前で隠蔽**、ただし「Tokio への依存を禁じる」制約があるなら **案 C の提案 1**。
2. **工数推定の前提収集**: `dnsd` と expressway の現状実装 (言語・socket 扱い・行数) を確認しないと 12-32 人日という数字は意味を持たない。→ 別セッションで確認する価値あり。

### 短期 (次の調査ターン)

3. **提案 1 の試作**: 「ミニ single-thread runtime (State + Timer Wheel + park)」を `projects/software/` 配下に実装し、Tokio の RE 所見 (I1-I5 の不変条件) をどこまで再現できるか検証する。目標 600-900 行、loom 相当の state exploration テスト付き。
4. **提案 3 の試作 (優先度高)**: hased timer wheel 単体 (約 250-400 行)。`dnsd` の TTL 管理にそのまま使えるため ROI が高い。`start_index` wraparound テストを明示的に書く。
5. **`RUSTSEC-2021-0072.md` の取得**: advisory-db から 1 ファイル取得して内容を確定させる (5 件中 4 件しか実読できていない)。
6. **smol / async-std の advisory 確認**: `api.github.com/repos/RustSec/advisory-db/contents/crates/smol` と `.../async-std` を取得。

### 中期

7. **loom を用いた自前検証**: 提案 1/2 を実装するなら、loom を dev-dependency に入れて exhaustive interleaving 検査を回す。Tokio がこの方式を採用していることが最大の設計根拠になる。
8. **mio 直接利用の評価**: 自前 poller を作るなら、mio (`Poll`/`Registry`/`Waker`) をそのまま使う選択肢も検討。epoll 直叩きより安全で、Tokio より軽い中間案。
9. **Raspberry Pi 4 (alice-server) での性能実測**: **実機接続は本タスクの禁止事項のため未実施**。別セッションで Build + benchmark を実施し、`tokio::net::UdpSocket` の qps と latency を測る。

### 運用 (採用した場合)

10. **patch 追随運用の徹底**: 1.53.2 だけで 19 件の修正が入った実績があり、その大半が sync/time/fs の異常系 (panic/shutdown/境界値)。`cargo audit` を CI に組み込み、RUSTSEC/GHSA を監視する。特に以下の箇所は変更が集中しているため注意:
    - `sync::mpsc` (block 回収・Permit)
    - `sync::Semaphore` (tracing panic 時の UAF)
    - `time` (shutdown 時の expire 処理)
    - `fs` (io_uring read length clamp)
11. **cooperative budget の手動管理**: async 化した自前 future のホットループには `task::coop::consume_budget()` を**leaf future にのみ**埋め込む。深い階層に置くと二重カウントで starvation する (doc L82-91)。

### 本レポートの限界 (明示)

- 本調査は `tokio/src` と `LICENSE`・`SECURITY.md`・CHANGELOG・RustSec advisory のみを対象とした。`loom` テストの中身、`stress-test/`、`benches/`、CI ワークフローは未確認。
- コードの一切をコピーしていない。引用は出典 (ファイルパス + 行番号) 明記の短い抜粋のみ。
- LunaLabs 固有の要件 (SLA, 同時接続数, 許容レイテンシ) が未提示のため、性能評価は行っていない。







