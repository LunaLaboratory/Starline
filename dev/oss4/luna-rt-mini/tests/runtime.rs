//! 正常系・異常系・境界: Runtime / spawn / JoinHandle / cancellation。

use luna_rt_mini::task;
use luna_rt_mini::Runtime;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// drop された回数を数える番兵。タスク解放・output drop の漏れ検出に使う。
struct DropCounter(Rc<Cell<usize>>);

impl Drop for DropCounter {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

fn counter() -> Rc<Cell<usize>> {
    Rc::new(Cell::new(0))
}

#[test]
fn block_on_drives_a_future_to_completion() {
    let rt = Runtime::new();
    let out = rt.block_on(async {
        let mut sum = 0;
        for i in 1..=5 {
            sum += i;
        }
        sum
    });
    assert_eq!(out, 15);
}

#[test]
fn spawn_and_join_handle_return_the_output() {
    let rt = Runtime::new();
    let out = rt.block_on(async {
        let handle = task::spawn(async { 7 });
        handle.await.unwrap()
    });
    assert_eq!(out, 7);
}

#[test]
fn join_handles_carry_arbitrary_output_types() {
    let rt = Runtime::new();
    let (number, text) = rt.block_on(async {
        let a = task::spawn(async { 42u32 });
        let b = task::spawn(async { String::from("luna") });
        (a.await.unwrap(), b.await.unwrap())
    });
    assert_eq!(number, 42);
    assert_eq!(text, "luna");
}

#[test]
fn tasks_are_run_in_fifo_order() {
    let rt = Runtime::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut handles = Vec::new();
    for i in 0..10 {
        let log = Rc::clone(&log);
        handles.push(rt.spawn(async move { log.borrow_mut().push(i); }));
    }
    let results: Vec<usize> = rt.block_on(async {
        let mut results = Vec::new();
        for (i, handle) in handles.into_iter().enumerate() {
            handle.await.unwrap();
            results.push(i);
        }
        results
    });
    assert_eq!(results, (0..10).collect::<Vec<_>>());
    assert_eq!(*log.borrow(), (0..10).collect::<Vec<_>>());
}

#[test]
fn spawn_from_outside_block_on_runs_when_it_starts() {
    let rt = Runtime::new();
    let ran = Rc::new(Cell::new(false));
    let handle = {
        let ran = Rc::clone(&ran);
        rt.spawn(async move {
            ran.set(true);
            99
        })
    };
    assert_eq!(rt.block_on(handle).unwrap(), 99);
    assert!(ran.get());
}

#[test]
fn nested_spawn_from_inside_a_task() {
    let rt = Runtime::new();
    let out = rt.block_on(async {
        let parent = task::spawn(async {
            let child = task::spawn(async { 21 * 2 });
            child.await.unwrap()
        });
        parent.await.unwrap()
    });
    assert_eq!(out, 42);
}

#[test]
fn yield_now_interleaves_tasks() {
    let rt = Runtime::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    let a = {
        let log = Rc::clone(&log);
        rt.spawn(async move {
            for _ in 0..3 {
                log.borrow_mut().push('a');
                task::yield_now().await;
            }
        })
    };
    let b = {
        let log = Rc::clone(&log);
        rt.spawn(async move {
            for _ in 0..3 {
                log.borrow_mut().push('b');
                task::yield_now().await;
            }
        })
    };
    rt.block_on(async {
        a.await.unwrap();
        b.await.unwrap();
    });
    assert_eq!(*log.borrow(), vec!['a', 'b', 'a', 'b', 'a', 'b']);
}

#[test]
fn abort_reports_cancelled_and_drops_the_future() {
    let rt = Runtime::new();
    let drops = counter();
    let outcome = rt.block_on({
        let drops = Rc::clone(&drops);
        async move {
            let handle = task::spawn({
                let drops = Rc::clone(&drops);
                async move {
                    let _guard = DropCounter(drops);
                    std::future::pending::<()>().await;
                }
            });
            // タスクを 1 度走らせて pending 状態にしてから abort する
            task::yield_now().await;
            handle.abort();
            handle.await
        }
    });
    assert_eq!(outcome, Err(task::JoinError::Cancelled));
    assert_eq!(drops.get(), 1, "cancelled future must be dropped exactly once");
}

#[test]
fn abort_before_the_first_poll_never_runs_the_body() {
    let rt = Runtime::new();
    let ran = Rc::new(Cell::new(false));
    let outcome = rt.block_on({
        let ran = Rc::clone(&ran);
        async move {
            let handle = task::spawn({
                let ran = Rc::clone(&ran);
                async move {
                    ran.set(true);
                }
            });
            handle.abort();
            handle.await
        }
    });
    assert_eq!(outcome, Err(task::JoinError::Cancelled));
    assert!(!ran.get(), "an aborted task must not run its body");
}

#[test]
fn dropping_the_join_handle_detaches_but_the_task_finishes() {
    let rt = Runtime::new();
    let done = Rc::new(Cell::new(false));
    rt.block_on({
        let done = Rc::clone(&done);
        async move {
            let handle = task::spawn({
                let done = Rc::clone(&done);
                async move {
                    task::yield_now().await;
                    done.set(true);
                }
            });
            drop(handle); // detach
            while !done.get() {
                task::yield_now().await;
            }
            "done"
        }
    });
    assert!(done.get());
}

#[test]
fn dropping_the_join_handle_drops_the_unread_output() {
    // 完了済みタスクの output が未読のまま JoinHandle が drop されたら、
    // output は drop される (spec: transition_to_join_handle_dropped / drop_output)。
    let drops = counter();
    {
        let rt = Runtime::new();
        rt.block_on({
            let drops = Rc::clone(&drops);
            async move {
                let handle = task::spawn({
                    let drops = Rc::clone(&drops);
                    async move { DropCounter(drops) }
                });
                task::yield_now().await;
                assert!(handle.is_finished());
                drop(handle);
                "done"
            }
        });
    }
    assert_eq!(drops.get(), 1);
}

#[test]
fn shutdown_drops_unfinished_task_futures_exactly_once() {
    let drops = counter();
    {
        let rt = Runtime::new();
        rt.block_on({
            let drops = Rc::clone(&drops);
            async move {
                let (tx, mut rx) = luna_rt_mini::mpsc::unbounded::<u32>();
                // sender を main future が保持し続けるので channel は閉じない
                let _keep_open = tx.clone();
                let _handle = task::spawn({
                    let drops = Rc::clone(&drops);
                    async move {
                        let _guard = DropCounter(drops);
                        rx.recv().await
                    }
                });
                task::yield_now().await;
                "exit block_on"
            }
        });
        // rt is dropped here -> shutdown must free the still-pending task
    }
    assert_eq!(drops.get(), 1);
}

#[test]
fn a_task_that_sends_to_a_starved_task_wakes_it() {
    // 重い (yield を挟む) producer の結果を consumer が受け取る。
    let rt = Runtime::new();
    let total = rt.block_on(async {
        let (tx, mut rx) = luna_rt_mini::mpsc::unbounded::<u32>();
        let producer = task::spawn(async move {
            for i in 0..5 {
                task::yield_now().await;
                tx.send(i * i).await.unwrap();
            }
        });
        let mut sum = 0;
        for _ in 0..5 {
            sum += rx.recv().await.unwrap();
        }
        producer.await.unwrap();
        sum
    });
    assert_eq!(total, 0 + 1 + 4 + 9 + 16);
}

#[test]
#[should_panic(expected = "re-entrant block_on")]
fn block_on_rejects_entrancy_on_the_same_runtime() {
    let rt = Runtime::new();
    rt.block_on(async {
        rt.block_on(async { 1 })
    });
}

#[test]
#[should_panic(expected = "stalled")]
fn block_on_detects_deadlock_instead_of_hanging() {
    let rt = Runtime::new();
    rt.block_on(std::future::pending::<()>());
}

#[test]
#[should_panic(expected = "polled after it already completed")]
fn join_handle_cannot_be_polled_twice() {
    use std::future::Future;
    use std::pin::Pin;
    let rt = Runtime::new();
    rt.block_on(async {
        let mut handle = task::spawn(async { 1 });
        // 1 回目: output を取って Ready
        let first = std::future::poll_fn(|cx| Pin::new(&mut handle).poll(cx)).await;
        assert_eq!(first, Ok(1));
        // 2 回目: 二重 poll なので panic する
        let _ = std::future::poll_fn(|cx| Pin::new(&mut handle).poll(cx)).await;
    });
}
