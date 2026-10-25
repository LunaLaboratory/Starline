//! # luna-rt-mini
//!
//! 最小構成の **シングルスレッド** async ランタイム。タスク状態機械・`block_on`・
//! `spawn` / `JoinHandle`・FIFO 意味論の mpsc・hashed timing wheel を
//! **標準ライブラリのみ**で実装する。
//!
//! ## 設計の出所 (クリーンルーム)
//!
//! 本クレートは RE レポート
//! `projects/software/oss4/reports/06-tokio-analysis.md` (Tokio 1.53.2) のみを仕様の正本として
//! 独力で書き直したものである。Tokio のソースコードは clone・参照ともに行っていない。
//! 使用したのはレポートに記述された**構造と制約**のみ:
//!
//! * タスク状態機械: 1 本の atomic word に lifecycle bit (`RUNNING` / `COMPLETE`)・
//!   `NOTIFIED`・join 管理 bit・参照カウントを畳み、**全遷移を CAS/RMW で実施**
//!   (レポート R1, 不変条件 I1-I5, 所見 F1-F7)。初期参照カウント 3
//!   (owned / run queue / JoinHandle)。
//! * `Runtime::block_on`: 解析対象の current_thread スケジューラ方式を模倣。
//!   スケジューラコアは `AtomicCell` 風のスロット (`CoreSlot`) が取り合い、
//!   取得できなければ `Notify` で空きを待つ。コアは単一 FIFO 実行キューを駆動する
//!   (レポート §4.2, R3)。`DEFAULT_GLOBAL_QUEUE_INTERVAL = 31` を再現。
//! * waker: 生の `RawWakerVTable` を手書きし、wake は状態機械の
//!   notified 遷移 + 実行キューへの再投入として実装 (レポート §7)。
//! * mpsc: FIFO 順序の保証・close 後の動作 (レポート §5.1 の意味論)。
//! * timer: 6 level x 64 slot の hashed timing wheel、レベル毎に `occupied`
//!   bitfield を持ち、スロットの時間窓が開いたら下位レベルへ cascade、分解能 1 ms
//!   (レポート §4.5, 提案 3)。
//!
//! ## 非目標・既知制限 (README にも同記)
//!
//! * シングルスレッドのみ。work-stealing・マルチスレッドスケジューラは非目標。
//! * I/O driver (epoll/kqueue/IOCP)・signal・`spawn_local` は持たない。
//! * `spawn` される future は `Send` を要求しない (シングルスレッドのため)。
//!   `JoinHandle` は `'static` を要求する。
//! * タイマ分解能はミリ秒。sleep の精度は OS スケジューラ依存。
//! * `block_on` 対象の future が `Pending` にもかかわらず実行可能タスクも
//!   保留タイマも無い場合、永久ブロックせず **panic する** (デッドロック検出)。
//! * 再入 `block_on` (同一 `Runtime` の入れ子) は panic する。
//! * panic したタスクは cancelled 扱いで完了し、panic は `block_on` の呼び出し側に伝播する。

#![forbid(unsafe_op_in_unsafe_fn)]

pub mod mpsc;
pub mod task;
pub mod timer;

use std::cell::{Cell, RefCell, UnsafeCell};
use std::collections::VecDeque;
use std::future::Future;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
use std::time::Duration;

use task::{JoinHandle, RawTask};

/// inject queue の内容をコアのローカル FIFO へ移す tick 間隔。
/// 解析対象の current_thread スケジューラの
/// `DEFAULT_GLOBAL_QUEUE_INTERVAL = 31` を再現したもの。ただしローカルキューが
/// 空の場合は間隔に関係なく drain するので、タスクが飢えることはない。
const GLOBAL_QUEUE_INTERVAL: u32 = 31;

// ---------------------------------------------------------------------------
// CoreSlot - block_on が取り合うスケジューラコア (AtomicCell 風)
// ---------------------------------------------------------------------------

/// スケジューラコアの所有権セル。解析対象の current_thread スケジューラが使う
/// `AtomicCell<Core>` の構造を模倣したもの。`block_on` は実行キューを駆動する前に
/// コアの独占所有権を得なければならず、競合時は [`Notify`] で空きを待つ。
/// 本ランタイムはシングルスレッドなので実際に競合は発生しないが、取り合いの
/// 構造自体は保持する。
pub(crate) struct CoreSlot<T> {
    taken: AtomicBool,
    core: UnsafeCell<Option<T>>,
}

impl<T> CoreSlot<T> {
    pub(crate) fn new(core: T) -> Self {
        CoreSlot {
            taken: AtomicBool::new(false),
            core: UnsafeCell::new(Some(core)),
        }
    }

    /// コアを取り出す。既に誰かが所有していれば `None`。
    pub(crate) fn try_take(&self) -> Option<T> {
        if self
            .taken
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            // SAFETY: `taken` フラグの CAS に成功したので、put_back までの間
            // このセルへの排他アクセスを持つ。
            unsafe { (*self.core.get()).take() }
        } else {
            None
        }
    }

    /// コアを返却して `taken` を落とす。
    pub(crate) fn put_back(&self, core: T) {
        // SAFETY: 呼び出し側が `taken` を保持しており、セルの唯一の書き手。
        unsafe { *self.core.get() = Some(core) };
        self.taken.store(false, Ordering::Release);
    }
}

/// コアの空きを待つためのラッチ + Condvar。解析対象の `Notify` 同期プリミティブの
/// 責務 (「起こされた」を 1 ビットで保持し、待ち手を起こす) のみを最小実装したもの。
pub(crate) struct Notify {
    flag: Mutex<bool>,
    cv: Condvar,
}

impl Notify {
    fn new() -> Self {
        Notify {
            flag: Mutex::new(false),
            cv: Condvar::new(),
        }
    }

    /// 通知が来るまでブロックする (ラッチなので通知は 1 度だけ消費される)。
    fn wait(&self) {
        let mut guard = self.flag.lock().unwrap();
        while !*guard {
            guard = self.cv.wait(guard).unwrap();
        }
        *guard = false;
    }

    fn notify_one(&self) {
        let mut guard = self.flag.lock().unwrap();
        *guard = true;
        drop(guard);
        self.cv.notify_one();
    }
}

// ---------------------------------------------------------------------------
// Scheduler / Core
// ---------------------------------------------------------------------------

/// コア = ローカル FIFO 実行キュー + tick。`block_on` 中だけ存在する。
pub(crate) struct Core {
    queue: VecDeque<RawTask>,
    tick: u32,
}

impl Core {
    fn new() -> Self {
        Core {
            queue: VecDeque::new(),
            tick: 0,
        }
    }
}

/// ランタイムの共有部分。コアの外にあるため、コアを誰かが所有していても
/// spawn や wake はここを経由する (解析対象の `Shared` + inject queue に相当)。
pub(crate) struct Scheduler {
    /// 自分自身への弱参照。タスクが `Rc<Scheduler>` を保持するために使う。
    /// (タスク -> Scheduler は Rc、Scheduler -> タスクは生ポインタ + 参照カウント
    /// なので Rc 循環は発生しない。)
    me: Weak<Scheduler>,
    slot: CoreSlot<Core>,
    core_available: Notify,
    /// inject queue: block_on 外からの spawn と実行中の wake の受け先。
    inbox: RefCell<VecDeque<RawTask>>,
    /// owned tasks: 生存タスクのリスト (shutdown 時に全参照を解放する)。
    owned: RefCell<Vec<RawTask>>,
    wheel: RefCell<timer::Wheel>,
}

impl Scheduler {
    fn new() -> Rc<Self> {
        Rc::new_cyclic(|me| Scheduler {
            me: me.clone(),
            slot: CoreSlot::new(Core::new()),
            core_available: Notify::new(),
            inbox: RefCell::new(VecDeque::new()),
            owned: RefCell::new(Vec::new()),
            wheel: RefCell::new(timer::Wheel::new()),
        })
    }

    fn rc(&self) -> Rc<Scheduler> {
        self.me
            .upgrade()
            .expect("scheduler must not outlive its Runtime")
    }

    /// 実行キューに入れる (通知参照を消費する)。
    fn push_ready(&self, raw: RawTask) {
        self.inbox.borrow_mut().push_back(raw);
    }

    fn has_inbox(&self) -> bool {
        !self.inbox.borrow().is_empty()
    }

    fn drain_inbox_into(&self, queue: &mut VecDeque<RawTask>) {
        queue.extend(self.inbox.borrow_mut().drain(..));
    }

    fn now_ms(&self) -> u64 {
        self.wheel.borrow().now_ms()
    }

    /// owned list から 1 つのタスクを外し、その所有参照を解放する。
    /// (complete && !JOIN_INTEREST のときだけ呼ばれる。)
    pub(crate) fn owned_release(&self, raw: &RawTask) {
        let mut owned = self.owned.borrow_mut();
        if let Some(pos) = owned.iter().position(|r| r.ptr_eq(raw)) {
            let removed = owned.swap_remove(pos);
            drop(removed); // RawTask の Drop が所有参照を解放する
        } else {
            debug_assert!(false, "owned_release: task is not in the owned list");
        }
    }

    pub(crate) fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + 'static,
        F::Output: 'static,
    {
        let (fut, output) = task::box_future(future);
        let raw = RawTask::new(fut, output, self.rc());
        // SAFETY: 生成直後のタスクは参照カウント 3 (owned list / run queue /
        // JoinHandle) を会計上持つ。以下の 3 つのハンドルがそれぞれ 1 参照ずつ
        // 所有権を引き受ける。`raw` 自身が owned list 行き、`queued` は実行キュー、
        // `joined` は JoinHandle。
        let queued = unsafe { raw.handle_ref() };
        let joined = unsafe { raw.handle_ref() };
        self.owned.borrow_mut().push(raw);
        self.push_ready(queued);
        JoinHandle::new(joined)
    }

    /// 実行キューから pop したタスクを 1 回 poll する。
    /// `raw` は通知参照 (キュー要素) の所有権を持つ。
    pub(crate) fn run_task(&self, raw: RawTask) {
        use task::{TransitionToIdle, TransitionToRunning};
        let task = raw.get();

        match raw.transition_to_running() {
            TransitionToRunning::Success => {
                let mut fut = match task.take_future() {
                    Some(f) => f,
                    None => {
                        // 到達不能のはず (running タスクは future を持つ)。
                        // 防御的に cancelled 完了させる。
                        raw.complete();
                        return;
                    }
                };
                let waker = raw.waker();
                let mut cx = Context::from_waker(&waker);
                // タスク内 panic は catch して「cancelled 完了」に落とし、
                // unwind は再開する (同じタスクが二度 poll されるのを防ぐ)。
                let polled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    fut.as_mut().poll(&mut cx)
                }));
                match polled {
                    Ok(Poll::Ready(())) => {
                        task.put_future(fut);
                        raw.complete();
                        // `raw` はスコープ終了で Drop -> 通知参照を解放
                    }
                    Ok(Poll::Pending) => {
                        task.put_future(fut);
                        match raw.transition_to_idle() {
                            // ポーリング中に wake された: 通知参照はキューの
                            // 要素としてそのまま移す (参照カウント変化なし)。
                            TransitionToIdle::OkNotified => {
                                self.push_ready(raw);
                            }
                            // wake されなかった: 遷移自体が通知参照を解放したので
                            // ここでは解放してはいけない。
                            TransitionToIdle::Ok | TransitionToIdle::OkDealloc => {
                                std::mem::forget(raw);
                            }
                            // abort されていた: future を drop してキャンセル完了。
                            TransitionToIdle::Cancelled => {
                                let _ = task.take_future();
                                raw.complete();
                            }
                        }
                    }
                    Err(payload) => {
                        // future は unwind により既に drop されている。
                        drop(fut);
                        raw.complete();
                        std::panic::resume_unwind(payload);
                    }
                }
            }
            // abort されたタスク: future を drop してキャンセル完了とする
            // (= drop された future のタスクは完了扱い)。
            TransitionToRunning::Cancelled => {
                let _ = task.take_future();
                raw.complete();
            }
            // 実行中/完了済みタスクへの stale notification: 遷移が参照を
            // 消費済み (レポート所見 F3) なのでここでは解放しない。
            TransitionToRunning::Failed | TransitionToRunning::Dealloc => {
                std::mem::forget(raw);
            }
        }
    }

    /// timer wheel を現在時刻まで進め、期限到来のエントリを起床させる。
    fn advance_timers(&self) {
        let now = self.now_ms();
        let fired = self.wheel.borrow_mut().advance(now);
        // wheel の borrow を外してから wake する ( wake -> schedule で
        // inbox を触るが、wheel は触らない)。
        for state in fired {
            if let Some(waker) = state.borrow_mut().fire() {
                waker.wake();
            }
        }
    }

    fn next_timer_delay(&self) -> Option<Duration> {
        let now = self.now_ms();
        self.wheel.borrow().next_delay(now)
    }

    /// shutdown (レポート R2 の順序を模倣): ローカル実行キュー -> inject queue ->
    /// timer wheel -> owned list。各コンテナの Drop が保持していた参照を
    /// それぞれ 1 度ずつ解放するので、逆順であっても参照の収支は崩れない。
    pub(crate) fn shutdown(&self) {
        if let Some(mut core) = self.slot.try_take() {
            core.queue.clear();
            self.slot.put_back(core);
        }
        self.inbox.borrow_mut().clear();
        self.wheel.borrow_mut().clear();
        self.owned.borrow_mut().clear();
    }
}

// ---------------------------------------------------------------------------
// Runtime
// ---------------------------------------------------------------------------

/// シングルスレッド async ランタイム。
pub struct Runtime {
    inner: Rc<Scheduler>,
    /// 同一 Runtime への再入 block_on を検出する。
    active: Cell<bool>,
}

impl Runtime {
    pub fn new() -> Self {
        Runtime {
            inner: Scheduler::new(),
            active: Cell::new(false),
        }
    }

    /// `future` が完了するまで駆動する。スケジューラコアの所有権を取得し、
    /// 実行キュー・spawn・timer を捌きながら `future` を poll し続ける。
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        if self.active.replace(true) {
            panic!("luna-rt-mini: re-entrant block_on on the same Runtime is not supported");
        }
        struct ActiveGuard<'a>(&'a Cell<bool>);
        impl Drop for ActiveGuard<'_> {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }
        let _active = ActiveGuard(&self.active);

        let mut future = Box::pin(future);
        let ctrl = Rc::new(MainFlag {
            woken: Cell::new(false),
        });
        let waker = main_waker(Rc::clone(&ctrl));
        let mut cx = Context::from_waker(&waker);
        let _enter = EnterGuard::new(Rc::clone(&self.inner));

        // コアの取り合い: 取れなければ Notify で空きを待つ。
        let core = loop {
            if let Some(core) = self.inner.slot.try_take() {
                break core;
            }
            self.inner.core_available.wait();
        };
        // panic で脱出する場合もコアは必ず返却する。
        struct CoreGuard<'a> {
            slot: &'a CoreSlot<Core>,
            notify: &'a Notify,
            core: Option<Core>,
        }
        impl Drop for CoreGuard<'_> {
            fn drop(&mut self) {
                if let Some(core) = self.core.take() {
                    self.slot.put_back(core);
                    self.notify.notify_one();
                }
            }
        }
        let mut guard = CoreGuard {
            slot: &self.inner.slot,
            notify: &self.inner.core_available,
            core: Some(core),
        };
        let core: &mut Core = guard.core.as_mut().unwrap();

        loop {
            core.tick = core.tick.wrapping_add(1);
            if core.tick % GLOBAL_QUEUE_INTERVAL == 0 || core.queue.is_empty() {
                self.inner.drain_inbox_into(&mut core.queue);
            }
            // ローカル FIFO を空にする。実行中に spawn / wake があれば
            // inbox に積まれるので、キューが空になった時点で drain する。
            while let Some(raw) = core.queue.pop_front() {
                self.inner.run_task(raw);
                if core.tick % GLOBAL_QUEUE_INTERVAL == 0 || core.queue.is_empty() {
                    self.inner.drain_inbox_into(&mut core.queue);
                }
            }

            ctrl.woken.set(false);
            if let Poll::Ready(out) = future.as_mut().poll(&mut cx) {
                return out;
            }

            // timer wheel を回す (期限到来は task / main future の wake)。
            self.inner.advance_timers();

            if !core.queue.is_empty() || self.inner.has_inbox() {
                continue;
            }
            if ctrl.woken.get() {
                continue;
            }
            if let Some(delay) = self.inner.next_timer_delay() {
                std::thread::sleep(delay);
                continue;
            }
            panic!(
                "luna-rt-mini: block_on stalled: the future is Pending, no task is runnable, \
                 and no timer is pending (deadlock)"
            );
        }
    }

    /// タスクを生成し、その [`JoinHandle`] を返す。
    /// `block_on` の外から呼んでもよい (inject queue に入る)。
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + 'static,
        F::Output: 'static,
    {
        self.inner.spawn(future)
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        self.inner.shutdown();
    }
}

// ---------------------------------------------------------------------------
// スレッドローカルなランタイムコンテクスト (task::spawn / timer::sleep 用)
// ---------------------------------------------------------------------------

thread_local! {
    static CURRENT: RefCell<Option<Rc<Scheduler>>> = const { RefCell::new(None) };
}

pub(crate) fn current_scheduler() -> Rc<Scheduler> {
    CURRENT
        .with(|c| c.borrow().clone())
        .expect("luna-rt-mini: no runtime is active on this thread; run this inside Runtime::block_on")
}

struct EnterGuard {
    prev: Option<Rc<Scheduler>>,
}

impl EnterGuard {
    fn new(sched: Rc<Scheduler>) -> Self {
        let prev = CURRENT.with(|c| c.borrow_mut().replace(sched));
        EnterGuard { prev }
    }
}

impl Drop for EnterGuard {
    fn drop(&mut self) {
        let prev = self.prev.take();
        CURRENT.with(|c| *c.borrow_mut() = prev);
    }
}

// ---------------------------------------------------------------------------
// block_on する main future 用の手書き waker
// ---------------------------------------------------------------------------

struct MainFlag {
    woken: Cell<bool>,
}

static MAIN_VTABLE: RawWakerVTable =
    RawWakerVTable::new(main_clone, main_wake, main_wake_by_ref, main_drop);

fn main_waker(ctrl: Rc<MainFlag>) -> Waker {
    let ptr = Rc::into_raw(ctrl) as *const ();
    // SAFETY: vtable の各関数が `*const MainFlag` の参照カウント規約に従う。
    unsafe { Waker::from_raw(RawWaker::new(ptr, &MAIN_VTABLE)) }
}

unsafe fn main_clone(ptr: *const ()) -> RawWaker {
    // SAFETY: waker が 1 参照を保持している (main_waker で into_raw した値)
    let ctrl = unsafe { std::mem::ManuallyDrop::new(Rc::from_raw(ptr as *const MainFlag)) };
    let cloned = Rc::clone(&ctrl);
    RawWaker::new(Rc::into_raw(cloned) as *const (), &MAIN_VTABLE)
}

unsafe fn main_wake(ptr: *const ()) {
    // SAFETY: waker が 1 参照を保持している。consume するので解放する。
    let ctrl = unsafe { Rc::from_raw(ptr as *const MainFlag) };
    ctrl.woken.set(true);
    // `ctrl` is dropped here -> releases the reference
}

unsafe fn main_wake_by_ref(ptr: *const ()) {
    // SAFETY: waker が 1 参照を保持している。参照は保持したまま。
    let ctrl = unsafe { std::mem::ManuallyDrop::new(Rc::from_raw(ptr as *const MainFlag)) };
    ctrl.woken.set(true);
}

unsafe fn main_drop(ptr: *const ()) {
    // SAFETY: waker が 1 参照を保持している
    drop(unsafe { Rc::from_raw(ptr as *const MainFlag) });
}
