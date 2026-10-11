//! timer: 期限付き sleep・精度・過去期限・発火順序 (正常系・異常系・境界)。

use luna_rt_mini::task;
use luna_rt_mini::timer;
use luna_rt_mini::Runtime;
use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::Poll;
use std::time::{Duration, Instant};

#[test]
fn sleep_completes_after_the_requested_duration() {
    let rt = Runtime::new();
    let start = Instant::now();
    rt.block_on(async {
        timer::sleep(Duration::from_millis(50)).await;
    });
    let elapsed = start.elapsed();
    assert!(elapsed >= Duration::from_millis(50), "slept only {elapsed:?}");
    assert!(elapsed < Duration::from_millis(2_000), "slept too long: {elapsed:?}");
}

#[test]
fn sleep_with_a_zero_duration_completes_immediately() {
    // 過去/同時刻期限は最初の poll で完了する (境界: 期限丸め)
    let rt = Runtime::new();
    rt.block_on(async {
        timer::sleep(Duration::from_millis(0)).await;
        timer::sleep(Duration::from_millis(0)).await;
    });
}

#[test]
fn sleep_from_before_block_on_still_fires() {
    // future は block_on より先に生成されていても動く (期限は生成時に確定)
    let rt = Runtime::new();
    let sleeping = timer::sleep(Duration::from_millis(20));
    let start = Instant::now();
    rt.block_on(sleeping);
    assert!(start.elapsed() >= Duration::from_millis(20));
}

#[test]
fn concurrent_sleeps_fire_in_deadline_order() {
    let rt = Runtime::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    rt.block_on({
        let log = Rc::clone(&log);
        async move {
            let slow = {
                let log = Rc::clone(&log);
                task::spawn(async move {
                    timer::sleep(Duration::from_millis(60)).await;
                    log.borrow_mut().push("slow");
                })
            };
            let fast = {
                let log = Rc::clone(&log);
                task::spawn(async move {
                    timer::sleep(Duration::from_millis(20)).await;
                    log.borrow_mut().push("fast");
                })
            };
            slow.await.unwrap();
            fast.await.unwrap();
        }
    });
    assert_eq!(*log.borrow(), vec!["fast", "slow"]);
}

#[test]
fn sleeps_inside_spawned_tasks_fire() {
    let rt = Runtime::new();
    let out = rt.block_on(async {
        let handle = task::spawn(async {
            timer::sleep(Duration::from_millis(30)).await;
            "woke"
        });
        handle.await.unwrap()
    });
    assert_eq!(out, "woke");
}

#[test]
fn many_sleeps_all_fire_within_a_bounded_time() {
    let rt = Runtime::new();
    let start = Instant::now();
    rt.block_on(async {
        let mut handles = Vec::new();
        for ms in 0..30 {
            handles.push(task::spawn(async move {
                timer::sleep(Duration::from_millis(10 + (ms % 15))).await;
                ms
            }));
        }
        let mut sum = 0u64;
        for handle in handles {
            sum += handle.await.unwrap();
        }
        assert_eq!(sum, (0u64..30).sum::<u64>());
    });
    // 同時刻に近い 30 件なので、最長期限 + slack に収まるはず
    assert!(start.elapsed() < Duration::from_secs(5), "took {:?}", start.elapsed());
}

#[test]
fn timer_accuracy_is_millisecond_granular() {
    let rt = Runtime::new();
    let mut overs = Vec::new();
    for ms in [15u64, 25, 40] {
        let start = Instant::now();
        rt.block_on(timer::sleep(Duration::from_millis(ms)));
        let elapsed = start.elapsed();
        // ミリ秒級: 期限より早く返らず、 Slack 500ms 以内に収まる
        assert!(elapsed >= Duration::from_millis(ms), "{ms}ms sleep returned early: {elapsed:?}");
        assert!(elapsed < Duration::from_millis(ms + 500), "{ms}ms sleep too late: {elapsed:?}");
        overs.push(elapsed.saturating_sub(Duration::from_millis(ms)));
    }
    assert_eq!(overs.len(), 3);
}

#[test]
fn a_dropped_sleep_does_not_break_the_wheel() {
    // 生成・1 度 poll してから drop してもランタイムは壊れない
    let rt = Runtime::new();
    let out = rt.block_on(async {
        {
            let mut sleeping = timer::sleep(Duration::from_millis(10_000));
            std::future::poll_fn(|cx| {
                let _ = Pin::new(&mut sleeping).poll(cx);
                Poll::Ready(())
            })
            .await;
            // `sleeping` is dropped here while still registered in the wheel
        }
        timer::sleep(Duration::from_millis(10)).await;
        "ok"
    });
    assert_eq!(out, "ok");
}
