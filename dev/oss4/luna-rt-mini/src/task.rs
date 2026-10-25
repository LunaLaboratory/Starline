//! task.rs - タスク状態機械・手書き waker・JoinHandle。
//!
//! 状態機械の bit 配置と遷移規則は仕様の正本
//! (`projects/software/oss4/reports/06-tokio-analysis.md` R1, F1-F7) のみに基づく。

use std::any::Any;
use std::cell::{RefCell, UnsafeCell};
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use crate::Scheduler;

// ---------------------------------------------------------------------------
// State (bit layout per spec R1)
// ---------------------------------------------------------------------------

const RUNNING: u32 = 1 << 0;
const COMPLETE: u32 = 1 << 1;
const LIFECYCLE_MASK: u32 = RUNNING | COMPLETE;
const NOTIFIED: u32 = 1 << 2;
const JOIN_INTEREST: u32 = 1 << 3;
const JOIN_WAKER: u32 = 1 << 4;
const CANCELLED: u32 = 1 << 5;
const REF_COUNT_SHIFT: u32 = 6;
const REF_ONE: u32 = 1 << REF_COUNT_SHIFT;

/// 初期状態: 参照カウント 3 (owned / run queue / JoinHandle) + JOIN_INTEREST +
/// NOTIFIED (spec R1: `INITIAL_STATE = (REF_ONE * 3) | JOIN_INTEREST | NOTIFIED`)。
const INITIAL_STATE: u32 = REF_ONE * 3 | JOIN_INTEREST | NOTIFIED;

#[derive(Clone, Copy)]
pub(crate) struct Snapshot(u32);

impl Snapshot {
    fn is_idle(self) -> bool {
        self.0 & LIFECYCLE_MASK == 0
    }
    fn is_running(self) -> bool {
        self.0 & RUNNING != 0
    }
    fn is_complete(self) -> bool {
        self.0 & COMPLETE != 0
    }
    fn is_notified(self) -> bool {
        self.0 & NOTIFIED != 0
    }
    fn is_cancelled(self) -> bool {
        self.0 & CANCELLED != 0
    }
    fn is_join_interested(self) -> bool {
        self.0 & JOIN_INTEREST != 0
    }
    fn is_join_waker_set(self) -> bool {
        self.0 & JOIN_WAKER != 0
    }
    fn ref_count(self) -> u32 {
        self.0 >> REF_COUNT_SHIFT
    }
    fn raw(self) -> u32 {
        self.0
    }
}

pub(crate) enum TransitionToRunning {
    Success,
    Cancelled,
    Failed,
    Dealloc,
}

pub(crate) enum TransitionToIdle {
    Ok,
    OkNotified,
    OkDealloc,
    Cancelled,
}

pub(crate) enum NotifyOutcome {
    DoNothing,
    Submit,
}

impl NotifyOutcome {
    fn is_submit(&self) -> bool {
        matches!(self, NotifyOutcome::Submit)
    }
}

pub(crate) struct JoinHandleDrop {
    pub drop_waker: bool,
    pub drop_output: bool,
    pub release_owned: bool,
}

/// 1 本の `AtomicU32` に lifecycle bit / NOTIFIED / JOIN_* / CANCELLED /
/// 参照カウントを畳んだ状態機械。全遷移は CAS / RMW (AcqRel 成功・Acquire 失敗)
/// で実施する (spec F7: modification order の一意性)。
pub(crate) struct State(AtomicU32);

impl State {
    pub(crate) fn new(initial: u32) -> Self {
        State(AtomicU32::new(initial))
    }

    fn cas(&self, current: u32, new: u32) -> Result<u32, u32> {
        self.0
            .compare_exchange_weak(current, new, Ordering::AcqRel, Ordering::Acquire)
    }

    pub(crate) fn load(&self) -> Snapshot {
        Snapshot(self.0.load(Ordering::Acquire))
    }

    pub(crate) fn ref_inc(&self) {
        // F6 根拠: 新しい参照は既存の参照から形成されるので Relaxed でよい。
        let prev = self.0.fetch_add(REF_ONE, Ordering::Relaxed);
        debug_assert!(
            (prev >> REF_COUNT_SHIFT) < (isize::MAX as u32),
            "reference count overflow"
        );
    }

    /// 参照を 1 つ減らし、最後の参照だった場合 `true` を返す (dealloc 要求)。
    pub(crate) fn ref_dec(&self) -> bool {
        let prev = self.0.fetch_sub(REF_ONE, Ordering::AcqRel);
        Snapshot(prev).ref_count() == 1
    }

    /// 実行キューから pop された直後に呼ぶ (spec: `transition_to_running`)。
    pub(crate) fn transition_to_running(&self) -> TransitionToRunning {
        let mut snap = self.load();
        loop {
            // I2: notified でなければ呼べない
            debug_assert!(snap.is_notified(), "I2: transition_to_running requires NOTIFIED");
            if snap.is_idle() {
                let next = (snap.raw() | RUNNING) & !NOTIFIED;
                match self.0.compare_exchange_weak(
                    snap.raw(),
                    next,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => {
                        return if snap.is_cancelled() {
                            TransitionToRunning::Cancelled
                        } else {
                            TransitionToRunning::Success
                        };
                    }
                    Err(actual) => snap = Snapshot(actual),
                }
            } else {
                // F3: running / complete なタスクへの stale notification。
                // 参照を消費して捨てる。
                return if self.ref_dec() {
                    TransitionToRunning::Dealloc
                } else {
                    TransitionToRunning::Failed
                };
            }
        }
    }

    /// poll が Pending を返した直後に呼ぶ (spec: `transition_to_idle`)。
    pub(crate) fn transition_to_idle(&self) -> TransitionToIdle {
        let mut snap = self.load();
        loop {
            debug_assert!(snap.is_running(), "I3-adjacent: transition_to_idle requires RUNNING");
            if snap.is_cancelled() {
                // spec: cancelled なら (Cancelled, None) で「書き込みなし」。
                // RUNNING は保持したままなので、呼び出し側がそのまま
                // transition_to_complete できる。
                return TransitionToIdle::Cancelled;
            }
            let next = snap.raw() & !RUNNING;
            match self.cas(snap.raw(), next) {
                Ok(_) => {
                    if snap.is_notified() {
                        return TransitionToIdle::OkNotified;
                    }
                    if self.ref_dec() {
                        return TransitionToIdle::OkDealloc;
                    }
                    return TransitionToIdle::Ok;
                }
                Err(actual) => snap = Snapshot(actual),
            }
        }
    }

    /// poll が Ready を返した直後に呼ぶ (spec F2: RUNNING 保持中なので CAS 不要)。
    pub(crate) fn transition_to_complete(&self) -> Snapshot {
        let prev = self.0.fetch_xor(RUNNING | COMPLETE, Ordering::AcqRel);
        let prev = Snapshot(prev);
        debug_assert!(prev.is_running(), "I3: only a running task may complete");
        debug_assert!(!prev.is_complete(), "COMPLETE is sticky");
        prev
    }

    /// wake_by_ref 相当 (spec: `transition_to_notified_by_ref`)。
    pub(crate) fn notify(&self) -> NotifyOutcome {
        let mut snap = self.load();
        loop {
            if snap.is_complete() || snap.is_cancelled() {
                return NotifyOutcome::DoNothing;
            }
            if snap.is_notified() {
                // F1: 既に notified でも同じ値を Release store することで
                // transition_to_running の Acquire load と synchronize-with
                // させる。消してはならない。
                self.0.store(snap.raw(), Ordering::Release);
                return NotifyOutcome::DoNothing;
            }
            if snap.is_running() {
                // 実行中スレッドが submit 責務を持つ
                match self.0.compare_exchange_weak(
                    snap.raw(),
                    snap.raw() | NOTIFIED,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => return NotifyOutcome::DoNothing,
                    Err(actual) => snap = Snapshot(actual),
                }
            } else {
                // idle: 実行キュー用の参照を 1 つ増やして notified
                match self.0.compare_exchange_weak(
                    snap.raw(),
                    snap.raw() | NOTIFIED,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => {
                        self.ref_inc();
                        return NotifyOutcome::Submit;
                    }
                    Err(actual) => snap = Snapshot(actual),
                }
            }
        }
    }

    /// abort (spec: `transition_to_notified_and_cancel`)。
    pub(crate) fn abort(&self) -> NotifyOutcome {
        let mut snap = self.load();
        loop {
            if snap.is_cancelled() || snap.is_complete() {
                return NotifyOutcome::DoNothing;
            }
            if snap.is_running() || snap.is_notified() {
                let desired = snap.raw() | CANCELLED;
                match self.0.compare_exchange_weak(
                    snap.raw(),
                    desired,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => return NotifyOutcome::DoNothing,
                    Err(actual) => snap = Snapshot(actual),
                }
            } else {
                // idle かつ未 queue: キューに積んで実行時にキャンセルを検出させる
                let desired = snap.raw() | NOTIFIED | CANCELLED;
                match self.0.compare_exchange_weak(
                    snap.raw(),
                    desired,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => {
                        self.ref_inc();
                        return NotifyOutcome::Submit;
                    }
                    Err(actual) => snap = Snapshot(actual),
                }
            }
        }
    }

    /// JoinHandle から waker を登録する (spec rule 5)。
    /// `Err` = 既に complete (呼び出し側は output を直接読むべき)。
    /// 実際の waker フィールドへの書込は `store` に委譲する。
    pub(crate) fn set_join_waker(&self, store: impl Fn()) -> Result<(), Snapshot> {
        let mut snap = self.load();
        loop {
            if snap.is_complete() {
                return Err(snap);
            }
            let mut expected = snap.raw();
            if snap.is_join_waker_set() {
                // rule 5(i): bit を落として排他アクセスを得る
                expected &= !JOIN_WAKER;
                match self.cas(snap.raw(), expected) {
                    Ok(_) => {}
                    Err(actual) => {
                        snap = Snapshot(actual);
                        continue;
                    }
                }
            }
            // rule 2 / 5(ii): 排他アクセスで waker を書く
            store();
            // rule 5(iii): bit を上げて公開
            match self.cas(expected, expected | JOIN_WAKER) {
                Ok(_) => return Ok(()),
                Err(actual) => snap = Snapshot(actual),
            }
        }
    }

    /// complete 後の runtime 側からの waker 回収 (spec:
    /// `unset_waker_after_complete`)。
    pub(crate) fn unset_waker_after_complete(&self) -> bool {
        let prev = Snapshot(self.0.fetch_and(!JOIN_WAKER, Ordering::AcqRel));
        debug_assert!(prev.is_complete(), "unset_waker_after_complete requires COMPLETE");
        prev.is_join_waker_set()
    }

    /// JoinHandle が drop されるとき (spec: `transition_to_join_handle_dropped`)。
    pub(crate) fn drop_join_handle(&self) -> JoinHandleDrop {
        let mut snap = self.load();
        loop {
            debug_assert!(snap.is_join_interested());
            let mut next = snap.raw() & !JOIN_INTEREST;
            let mut drop_waker = false;
            let mut drop_output = false;
            if !snap.is_complete() {
                if snap.is_join_waker_set() {
                    next &= !JOIN_WAKER;
                    drop_waker = true;
                }
            } else {
                drop_output = true;
            }
            match self.0.compare_exchange_weak(
                snap.raw(),
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    return JoinHandleDrop {
                        drop_waker,
                        drop_output,
                        release_owned: Snapshot(next).is_complete(),
                    };
                }
                Err(actual) => snap = Snapshot(actual),
            }
        }
    }

    // (store_join_waker フックは Task 側の cell を使う RawTask::set_join_waker に統合)
}

// ---------------------------------------------------------------------------
// Task / RawTask
// ---------------------------------------------------------------------------

/// JoinHandle と task の間で output を受け渡しするスロット。
pub(crate) type OutputCell = Rc<RefCell<Option<Box<dyn Any>>>>;

/// ヒープ上の 1 アロケーションに状態機械・future・output・join waker を畳んだもの
/// (spec §7.1 の単一アロケーション構成に相当)。
///
/// `future` / `join_waker` は `UnsafeCell`。可変アクセスの排他は状態機械の bit で
/// 保証する (spec §7.2):
/// * `future`: RUNNING を取得した後のみ触ってよい (poll 中は自分だけが実行中)。
/// * `join_waker`: JOIN_WAKER == 0 なら JoinHandle の排他、== 1 なら読み取り専用、
///   完了時に runtime が bit を落としてから読み取る。
pub(crate) struct Task {
    pub(crate) state: State,
    future: UnsafeCell<Option<Pin<Box<dyn Future<Output = ()>>>>>,
    output: OutputCell,
    join_waker: UnsafeCell<Option<Waker>>,
    sched: Rc<Scheduler>,
}

impl Task {
    /// SAFETY: RUNNING bit を保持 (poll 中の排他) であること。
    unsafe fn future_mut(&self) -> &mut Option<Pin<Box<dyn Future<Output = ()>>>> {
        unsafe { &mut *self.future.get() }
    }

    pub(crate) fn take_future(&self) -> Option<Pin<Box<dyn Future<Output = ()>>>> {
        // SAFETY: run_task は transition_to_running (RUNNING 取得) 後に呼ぶ。
        unsafe { self.future_mut().take() }
    }

    pub(crate) fn put_future(&self, future: Pin<Box<dyn Future<Output = ()>>>) {
        // SAFETY: 呼び出し側が RUNNING を保持中。
        unsafe { *self.future_mut() = Some(future) }
    }

    fn take_join_waker_cell(&self) -> Option<Waker> {
        unsafe { (*self.join_waker.get()).take() }
    }

    fn set_join_waker_cell(&self, waker: Waker) {
        unsafe { *self.join_waker.get() = Some(waker) }
    }

    fn take_output(&self) -> Option<Box<dyn Any>> {
        self.output.borrow_mut().take()
    }
}

/// ユーザー future を「output をスロットへ書いて `()` を返す」future に转换する。
/// こうすることで task の型は非総称になり、実行キューが単一型で済む。
pub(crate) fn box_future<F>(future: F) -> (Pin<Box<dyn Future<Output = ()>>>, OutputCell)
where
    F: Future + 'static,
    F::Output: 'static,
{
    let slot: OutputCell = Rc::new(RefCell::new(None));
    let cell = Rc::clone(&slot);
    let adapted = async move {
        let out = future.await;
        *cell.borrow_mut() = Some(Box::new(out) as Box<dyn Any>);
    };
    (Box::pin(adapted), slot)
}

/// 生ポインタ + 状態機械の参照カウントで管理されるタスクハンドル。
/// **1 つの `RawTask` 値は生存する参照 1 つを意味し**、Drop が必ず 1 参照を解放する。
pub(crate) struct RawTask {
    ptr: std::ptr::NonNull<Task>,
}

impl RawTask {
    pub(crate) fn new(
        future: Pin<Box<dyn Future<Output = ()>>>,
        output: OutputCell,
        sched: Rc<Scheduler>,
    ) -> RawTask {
        let task = Box::new(Task {
            state: State::new(INITIAL_STATE),
            future: UnsafeCell::new(Some(future)),
            output,
            join_waker: UnsafeCell::new(None),
            sched,
        });
        RawTask {
            ptr: std::ptr::NonNull::new(Box::into_raw(task)).expect("allocation"),
        }
    }

    pub(crate) fn get(&self) -> &Task {
        // SAFETY: RawTask が存在する = 参照が存在する = Task は生存している。
        unsafe { self.ptr.as_ref() }
    }

    pub(crate) fn ptr_eq(&self, other: &RawTask) -> bool {
        self.ptr == other.ptr
    }

    /// 参照を 1 つ解放する。最後の参照であればアロケーションを解放する。
    fn release(&self) {
        if self.get().state.ref_dec() {
            // SAFETY: 参照カウント 0。以降誰もこのタスクに触れない。
            unsafe { drop(Box::from_raw(self.ptr.as_ptr())) }
        }
    }

    /// 会計上存在する参照 1 つ分の所有権を引き受けるハンドルを作る。
    ///
    /// SAFETY: 対応する参照が会計上存在すること。`RawTask::new` 直後の 3 参照の
    /// 分配、`notify`/`abort` が内部で `ref_inc` した直後の queue 投入、waker
    /// vtable の各関数 (waker が 1 参照を保持している) で使う。
    pub(crate) unsafe fn handle_ref(&self) -> RawTask {
        RawTask { ptr: self.ptr }
    }

    fn sched(&self) -> &Rc<Scheduler> {
        &self.get().sched
    }

    pub(crate) fn transition_to_running(&self) -> TransitionToRunning {
        self.get().state.transition_to_running()
    }

    pub(crate) fn transition_to_idle(&self) -> TransitionToIdle {
        self.get().state.transition_to_idle()
    }

    /// このタスク用の Waker を手書きする (spec §7: RawWakerVTable を自前で持つ)。
    pub(crate) fn waker(&self) -> Waker {
        self.get().state.ref_inc();
        // SAFETY: vtable の各関数が `*const ()` = RawTask ポインタの参照規約に従う。
        unsafe { Waker::from_raw(RawWaker::new(self.ptr.as_ptr() as *const (), &TASK_VTABLE)) }
    }

    /// `notify` が Submit を返した後、新しく生成された参照を実行キューへ移す。
    fn submit_to_queue(&self) {
        // SAFETY: notify/abort が ref_inc で参照を作った直後。
        let queued = unsafe { self.handle_ref() };
        self.sched().push_ready(queued);
    }

    pub(crate) fn notify(&self) -> NotifyOutcome {
        self.get().state.notify()
    }

    pub(crate) fn abort(&self) -> NotifyOutcome {
        self.get().state.abort()
    }

    /// Ready / cancelled のいずれでも「完了」として状態を確定する。
    pub(crate) fn complete(&self) {
        let prev = self.get().state.transition_to_complete();
        self.wake_join();
        if !prev.is_join_interested() {
            self.sched().owned_release(self);
        }
    }

    /// 完了時に join waker を起床させる (spec rule 4)。
    pub(crate) fn wake_join(&self) {
        if self.get().state.unset_waker_after_complete() {
            if let Some(w) = self.get().take_join_waker_cell() {
                w.wake();
            }
        }
    }

    /// JoinHandle から waker を登録する (spec rule 5)。
    /// `Err` = 既に complete。
    fn set_join_waker(&self, waker: &Waker) -> Result<(), ()> {
        let task = self.get();
        let w = waker.clone();
        task.state
            .set_join_waker(|| task.set_join_waker_cell(w.clone()))
            .map_err(|_| ())
    }

    pub(crate) fn take_output(&self) -> Option<Box<dyn Any>> {
        self.get().take_output()
    }

    pub(crate) fn drop_join_handle(&self) -> JoinHandleDrop {
        self.get().state.drop_join_handle()
    }
}

impl Drop for RawTask {
    fn drop(&mut self) {
        self.release();
    }
}

// --- 手書き waker vtable ----------------------------------------------------

static TASK_VTABLE: RawWakerVTable =
    RawWakerVTable::new(task_waker_clone, task_waker_wake, task_waker_wake_by_ref, task_waker_drop);

unsafe fn task_waker_clone(ptr: *const ()) -> RawWaker {
    // SAFETY: waker は 1 参照を保持している。clone 先にも 1 参照を渡すので、
    // ref_inc したうえで借用ハンドルは忘れる (drop すると元の参照を二重解放する)。
    let raw = unsafe { RawTask::from_borrowed(ptr) };
    raw.get().state.ref_inc();
    std::mem::forget(raw);
    RawWaker::new(ptr, &TASK_VTABLE)
}

unsafe fn task_waker_wake(ptr: *const ()) {
    // SAFETY: waker は 1 参照を保持している。consume するので解放も行う。
    let raw = unsafe { RawTask::from_borrowed(ptr) };
    if raw.notify().is_submit() {
        raw.submit_to_queue();
    }
    drop(raw); // waker の参照を解放
}

unsafe fn task_waker_wake_by_ref(ptr: *const ()) {
    // SAFETY: waker は 1 参照を保持している。参照は保持したまま。
    let raw = unsafe { RawTask::from_borrowed(ptr) };
    if raw.notify().is_submit() {
        raw.submit_to_queue();
    }
    std::mem::forget(raw);
}

unsafe fn task_waker_drop(ptr: *const ()) {
    // SAFETY: waker は 1 参照を保持している
    let raw = unsafe { RawTask::from_borrowed(ptr) };
    drop(raw);
}

impl RawTask {
    /// SAFETY: waker vtable の関数は、ポインタ経由で 1 参照を保持した状態で
    /// 呼ばれる。作ったハンドルの Drop / forget がその参照を解放する。
    unsafe fn from_borrowed(ptr: *const ()) -> RawTask {
        RawTask {
            ptr: std::ptr::NonNull::new(ptr as *mut Task).expect("null task waker pointer"),
        }
    }
}

// ---------------------------------------------------------------------------
// JoinHandle / JoinError
// ---------------------------------------------------------------------------

/// タスクが完了前にキャンセルされたことの通知。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinError {
    /// abort された、あるいは future が drop されたため完了しなかった。
    Cancelled,
}

impl std::fmt::Display for JoinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JoinError::Cancelled => write!(f, "task was cancelled before it completed"),
        }
    }
}

impl std::error::Error for JoinError {}

/// タスクの完了を待つハンドル。`Future` として `.await` できる。
///
/// drop するとタスクは detach される (JoinHandle が node  acquires  join interest
/// を落とすだけで、タスク自体は走り続ける)。
pub struct JoinHandle<T> {
    task: RawTask,
    /// output は一度しか取れない (二重 poll 禁止)。
    taken: bool,
    // `fn() -> T` を使うと JoinHandle<T> は T の Unpin 非依存になり、
    // JoinHandle は「出力型が T のタスク」を表すだけになる。
    _t: PhantomData<fn() -> T>,
}

impl<T> JoinHandle<T> {
    pub(crate) fn new(task: RawTask) -> Self {
        JoinHandle {
            task,
            taken: false,
            _t: PhantomData,
        }
    }

    /// タスクをキャンセルする。await は `Err(JoinError::Cancelled)` を返す。
    pub fn abort(&self) {
        if self.task.abort().is_submit() {
            self.task.submit_to_queue();
        }
    }

    /// タスクが既に完了していれば `true`。
    pub fn is_finished(&self) -> bool {
        self.task.get().state.load().is_complete()
    }
}

impl<T> Drop for JoinHandle<T> {
    fn drop(&mut self) {
        let drop = self.task.drop_join_handle();
        if drop.drop_waker {
            self.task.get().take_join_waker_cell();
        }
        if drop.drop_output {
            self.task.take_output();
        }
        if drop.release_owned {
            self.task.get().sched.owned_release(&self.task);
        }
        // self.task の Drop が join 参照を解放する (最後なら dealloc)。
    }
}

impl<T: 'static> JoinHandle<T> {
    fn finish(&mut self) -> Poll<Result<T, JoinError>> {
        if self.taken {
            panic!("luna-rt-mini: JoinHandle polled after it already completed (double poll)");
        }
        self.taken = true;
        Poll::Ready(match self.task.take_output() {
            Some(boxed) => match boxed.downcast::<T>() {
                Ok(value) => Ok(*value),
                Err(_) => panic!("luna-rt-mini: JoinHandle output type mismatch"),
            },
            None => Err(JoinError::Cancelled),
        })
    }
}

impl<T: 'static> Future for JoinHandle<T> {
    type Output = Result<T, JoinError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if !this.task.get().state.load().is_complete() && this.task.set_join_waker(cx.waker()).is_ok()
        {
            return Poll::Pending;
        }
        this.finish()
    }
}

// ---------------------------------------------------------------------------
// spawn / yield_now
// ---------------------------------------------------------------------------

/// 実行中のランタイムにタスクを生成する。`Runtime::block_on` の外から呼ぶと
/// panic する (context が必要)。
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + 'static,
    F::Output: 'static,
{
    crate::current_scheduler().spawn(future)
}

/// 協調的に実行権を譲る。内部では「自分自身を wake して Pending」なので、
/// waker による再スケジュールの一番単純な実例でもある。
pub async fn yield_now() {
    struct YieldNow {
        yielded: bool,
    }
    impl Future for YieldNow {
        type Output = ();

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            let this = self.get_mut();
            if this.yielded {
                Poll::Ready(())
            } else {
                this.yielded = true;
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }
    }
    YieldNow { yielded: false }.await
}

// ---------------------------------------------------------------------------
// unit tests (状態機械)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_has_three_references() {
        let s = State::new(INITIAL_STATE);
        let snap = s.load();
        assert!(snap.is_idle());
        assert!(snap.is_notified());
        assert!(snap.is_join_interested());
        assert!(!snap.is_cancelled());
        assert_eq!(snap.ref_count(), 3);
    }

    #[test]
    fn running_then_idle_releases_the_notification_reference() {
        let s = State::new(INITIAL_STATE);
        assert!(matches!(
            s.transition_to_running(),
            TransitionToRunning::Success
        ));
        assert!(matches!(s.transition_to_idle(), TransitionToIdle::Ok));
        let snap = s.load();
        assert!(snap.is_idle());
        assert_eq!(snap.ref_count(), 2);
    }

    #[test]
    fn notify_of_an_idle_task_creates_a_new_reference() {
        let s = State::new(REF_ONE * 2 | JOIN_INTEREST);
        assert!(s.notify().is_submit());
        let snap = s.load();
        assert!(snap.is_notified());
        assert_eq!(snap.ref_count(), 3);
        // already notified -> DoNothing, no extra reference
        assert!(!s.notify().is_submit());
        assert_eq!(s.load().ref_count(), 3);
    }

    #[test]
    fn notify_of_a_running_task_defers_the_submit() {
        let s = State::new(REF_ONE * 2 | JOIN_INTEREST | RUNNING);
        assert!(!s.notify().is_submit());
        assert!(s.load().is_notified());
        assert_eq!(s.load().ref_count(), 2);
        // the running thread re-submits via transition_to_idle
        assert!(matches!(s.transition_to_idle(), TransitionToIdle::OkNotified));
        assert!(s.load().is_notified());
        assert_eq!(s.load().ref_count(), 2);
    }

    #[test]
    fn completing_swaps_running_for_complete() {
        let s = State::new(REF_ONE * 2 | JOIN_INTEREST | RUNNING);
        let prev = s.transition_to_complete();
        assert!(prev.is_running());
        let snap = s.load();
        assert!(snap.is_complete());
        assert!(!snap.is_running());
        assert_eq!(snap.ref_count(), 2);
    }

    #[test]
    fn abort_queues_an_idle_task_and_only_flags_a_running_one() {
        let idle = State::new(REF_ONE * 2 | JOIN_INTEREST);
        assert!(idle.abort().is_submit());
        let snap = idle.load();
        assert!(snap.is_cancelled());
        assert!(snap.is_notified());
        assert_eq!(snap.ref_count(), 3);

        let running = State::new(REF_ONE * 2 | JOIN_INTEREST | RUNNING);
        assert!(!running.abort().is_submit());
        let snap = running.load();
        assert!(snap.is_cancelled());
        assert!(!snap.is_notified());
        assert_eq!(snap.ref_count(), 2);
    }

    #[test]
    fn cancelled_task_drops_to_idle_without_ref_dec() {
        let s = State::new(REF_ONE * 3 | JOIN_INTEREST | NOTIFIED | CANCELLED);
        assert!(matches!(
            s.transition_to_running(),
            TransitionToRunning::Cancelled
        ));
        // cancelled の transition_to_idle は「書き込みなし」(RUNNING 保持)
        assert!(matches!(
            s.transition_to_idle(),
            TransitionToIdle::Cancelled
        ));
        assert!(s.load().is_running(), "RUNNING must be kept for the cancel");
        assert_eq!(s.load().ref_count(), 3);
        // 呼び出し側がそのまま complete させられる (I3 の前提が保たれる)
        s.transition_to_complete();
        assert!(s.load().is_complete());
        assert!(!s.load().is_running());
        assert!(!s.load().is_notified());
    }

    #[test]
    fn stale_notification_consumes_a_reference() {
        // 既に running なタスクにキュー要素が残っていた場合 (spec F3)
        let s = State::new(REF_ONE * 2 | JOIN_INTEREST | RUNNING | NOTIFIED);
        let outcome = s.transition_to_running();
        assert!(matches!(outcome, TransitionToRunning::Failed));
        assert_eq!(s.load().ref_count(), 1);
    }

    #[test]
    fn join_waker_bit_protocol() {
        let s = State::new(REF_ONE * 2 | JOIN_INTEREST);
        assert!(s.set_join_waker(|| {}).is_ok());
        assert!(s.load().is_join_waker_set());
        // complete 後は登録できない
        let done = State::new(REF_ONE * 2 | JOIN_INTEREST | COMPLETE);
        assert!(done.set_join_waker(|| {}).is_err());
        assert!(!done.load().is_join_waker_set());
        // complete 後の unset は設定済み bit を 1 度だけクリアする
        let done2 = State::new(REF_ONE * 2 | JOIN_INTEREST | COMPLETE | JOIN_WAKER);
        assert!(done2.unset_waker_after_complete());
        assert!(!done2.unset_waker_after_complete());
    }

    #[test]
    fn drop_join_handle_clears_interest_and_drops_output_when_complete() {
        let running = State::new(REF_ONE * 3 | JOIN_INTEREST | RUNNING);
        let drop = running.drop_join_handle();
        assert!(!running.load().is_join_interested());
        assert!(!drop.drop_output);
        assert!(!drop.release_owned);

        let complete = State::new(REF_ONE * 3 | JOIN_INTEREST | COMPLETE);
        let drop = complete.drop_join_handle();
        assert!(drop.drop_output);
        assert!(drop.release_owned);
        assert!(!complete.load().is_join_interested());
    }

    #[test]
    fn ref_dec_reports_the_last_reference() {
        let s = State::new(REF_ONE * 2 | JOIN_INTEREST);
        assert!(!s.ref_dec());
        assert_eq!(s.load().ref_count(), 1);
        assert!(s.ref_dec());
        assert_eq!(s.load().ref_count(), 0);
    }
}

