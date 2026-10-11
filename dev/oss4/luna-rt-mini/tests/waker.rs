//! waker: 手書き `RawWakerVTable` と wake による再スケジュール。

use luna_rt_mini::task;
use luna_rt_mini::Runtime;
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

// ---------------------------------------------------------------------------
// ゼロ依存の手書き waker (vtable 呼び出しのカウント)
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Counts {
    clones: Cell<u32>,
    wakes: Cell<u32>,
    drops: Cell<u32>,
}

static COUNT_VTABLE: RawWakerVTable =
    RawWakerVTable::new(count_clone, count_wake, count_wake_by_ref, count_drop);

fn counting_waker(counts: &Rc<Counts>) -> Waker {
    let ptr = Rc::into_raw(Rc::clone(counts)) as *const ();
    // SAFETY: vtable が `*const Counts` の参照規約に従う
    unsafe { Waker::from_raw(RawWaker::new(ptr, &COUNT_VTABLE)) }
}

unsafe fn count_clone(ptr: *const ()) -> RawWaker {
    let counts = std::mem::ManuallyDrop::new(Rc::from_raw(ptr as *const Counts));
    counts.clones.set(counts.clones.get() + 1);
    let cloned = Rc::clone(&counts);
    RawWaker::new(Rc::into_raw(cloned) as *const (), &COUNT_VTABLE)
}

unsafe fn count_wake(ptr: *const ()) {
    let counts = Rc::from_raw(ptr as *const Counts);
    counts.wakes.set(counts.wakes.get() + 1);
    // dropped at the end of this function -> one reference released
}

unsafe fn count_wake_by_ref(ptr: *const ()) {
    let counts = std::mem::ManuallyDrop::new(Rc::from_raw(ptr as *const Counts));
    counts.wakes.set(counts.wakes.get() + 1);
}

unsafe fn count_drop(ptr: *const ()) {
    let counts = Rc::from_raw(ptr as *const Counts);
    counts.drops.set(counts.drops.get() + 1);
}

#[test]
fn a_hand_built_raw_waker_vtable_is_invoked() {
    let counts = Rc::new(Counts::default());
    let waker = counting_waker(&counts);
    let w2 = waker.clone(); // vtable clone
    assert_eq!(counts.clones.get(), 1);
    w2.wake_by_ref();
    assert_eq!(counts.wakes.get(), 1);
    w2.wake(); // wake + consume (vtable の wake が参照の解放責務を持つ)
    assert_eq!(counts.wakes.get(), 2);
    assert_eq!(
        counts.drops.get(),
        0,
        "wake is responsible for consuming its own reference (not the drop fn)"
    );
    drop(waker); // still holds the original reference
    assert_eq!(counts.drops.get(), 1);
    assert_eq!(Rc::strong_count(&counts), 1, "every waker reference was released");
}

// ---------------------------------------------------------------------------
// 自分自身を wake する future (= waker による再スケジュール)
// ---------------------------------------------------------------------------

struct SelfWake {
    polls_left: u32,
    polls: Rc<Cell<u32>>,
}

impl Future for SelfWake {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        let this = self.get_mut();
        this.polls.set(this.polls.get() + 1);
        if this.polls_left == 0 {
            return Poll::Ready(this.polls.get());
        }
        this.polls_left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

#[test]
fn a_self_waking_main_future_is_repolled() {
    let polls = Rc::new(Cell::new(0));
    let mut fut = SelfWake {
        polls_left: 3,
        polls: Rc::clone(&polls),
    };
    let out = Runtime::new().block_on(std::future::poll_fn(move |cx| {
        Pin::new(&mut fut).poll(cx)
    }));
    assert_eq!(out, 4);
    assert_eq!(polls.get(), 4);
}

#[test]
fn self_waking_tasks_are_rescheduled_until_they_finish() {
    let polls = Rc::new(Cell::new(0));
    let rt = Runtime::new();
    let out = rt.block_on({
        let polls = Rc::clone(&polls);
        async move {
            let handle = task::spawn(SelfWake {
                polls_left: 5,
                polls: Rc::clone(&polls),
            });
            handle.await.unwrap()
        }
    });
    assert_eq!(out, 6);
    assert_eq!(polls.get(), 6);
}

#[test]
fn a_waker_stored_by_the_main_future_is_fired_by_a_task() {
    // main future は waker を保存して Pending になり、spawn したタスクが
    // その waker を直接起こす。起こされた main future が再 poll されて完了する。
    let signal = Rc::new(Cell::new(false));
    let slot: Rc<RefCell<Option<Waker>>> = Rc::new(RefCell::new(None));
    let rt = Runtime::new();
    let out = rt.block_on({
        let signal = Rc::clone(&signal);
        let slot = Rc::clone(&slot);
        async move {
            let producer = task::spawn({
                let signal = Rc::clone(&signal);
                let slot = Rc::clone(&slot);
                async move {
                    task::yield_now().await;
                    task::yield_now().await;
                    signal.set(true);
                    slot
                        .borrow()
                        .as_ref()
                        .expect("main future must have registered its waker")
                        .wake_by_ref();
                    "producer-done"
                }
            });
            let parked = std::future::poll_fn({
                let signal = Rc::clone(&signal);
                let slot = Rc::clone(&slot);
                move |cx| {
                    if signal.get() {
                        return Poll::Ready(());
                    }
                    let replace = match slot.borrow().as_ref() {
                        Some(w) => !w.will_wake(cx.waker()),
                        None => true,
                    };
                    if replace {
                        *slot.borrow_mut() = Some(cx.waker().clone());
                    }
                    Poll::Pending
                }
            });
            parked.await;
            producer.await.unwrap()
        }
    });
    assert_eq!(out, "producer-done");
    assert!(signal.get());
}
