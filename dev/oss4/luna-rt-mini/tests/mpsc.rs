//! mpsc: FIFO 順序・backpressure・close 後の挙動 (正常系・異常系)。

use luna_rt_mini::mpsc;
use luna_rt_mini::task;
use luna_rt_mini::Runtime;

#[test]
fn unbounded_channel_preserves_fifo_order() {
    let rt = Runtime::new();
    rt.block_on(async {
        let (tx, mut rx) = mpsc::unbounded::<u32>();
        for i in 0..5 {
            tx.send(i).await.unwrap();
        }
        assert_eq!(rx.len(), 5);
        let mut got = Vec::new();
        for _ in 0..5 {
            got.push(rx.recv().await.unwrap());
        }
        assert_eq!(got, vec![0, 1, 2, 3, 4]);
        assert!(rx.is_empty());
    });
}

#[test]
fn cloned_senders_all_deliver_in_order() {
    let rt = Runtime::new();
    rt.block_on(async {
        let (tx, mut rx) = mpsc::unbounded::<u32>();
        let tx2 = tx.clone();
        tx.send(1).await.unwrap();
        tx2.send(2).await.unwrap();
        tx.send(3).await.unwrap();
        drop(tx2);
        drop(tx);
        assert_eq!(rx.recv().await, Some(1));
        assert_eq!(rx.recv().await, Some(2));
        assert_eq!(rx.recv().await, Some(3));
        assert_eq!(rx.recv().await, None);
    });
}

#[test]
fn recv_after_all_senders_dropped_returns_none() {
    let rt = Runtime::new();
    rt.block_on(async {
        let (tx, mut rx) = mpsc::unbounded::<u32>();
        tx.send(10).await.unwrap();
        tx.send(20).await.unwrap();
        drop(tx);
        // バッファ済みの値が先に届き、空になってから None
        assert_eq!(rx.recv().await, Some(10));
        assert_eq!(rx.recv().await, Some(20));
        assert_eq!(rx.recv().await, None);
    });
}

#[test]
fn send_after_the_receiver_is_dropped_fails_with_the_value() {
    let rt = Runtime::new();
    let err = rt.block_on(async {
        let (tx, rx) = mpsc::unbounded::<u32>();
        drop(rx);
        tx.send(99).await.unwrap_err()
    });
    assert_eq!(err, mpsc::SendError(99));
}

#[test]
fn explicit_close_keeps_buffered_values_and_rejects_sends() {
    let rt = Runtime::new();
    rt.block_on(async {
        let (tx, mut rx) = mpsc::bounded::<u32>(4);
        tx.send(7).await.unwrap();
        rx.close();
        assert!(tx.send(8).await.is_err(), "close 後の send はエラー");
        assert!(rx.is_closed());
        assert_eq!(rx.recv().await, Some(7));
        assert_eq!(rx.recv().await, None);
    });
}

#[test]
fn bounded_channel_reports_full_through_try_send() {
    let rt = Runtime::new();
    rt.block_on(async {
        let (tx, mut rx) = mpsc::bounded::<u32>(2);
        assert_eq!(tx.capacity(), Some(2));
        tx.send(1).await.unwrap();
        tx.send(2).await.unwrap();
        assert_eq!(tx.try_send(3), Err(mpsc::TrySendError::Full(3)));
        assert_eq!(rx.try_recv(), Ok(1));
        tx.try_send(3).unwrap(); // 容量が空いた
        drop(tx); // close: バッファを吐き切ったら recv は None
        let got = vec![rx.recv().await, rx.recv().await, rx.recv().await];
        assert_eq!(got, vec![Some(2), Some(3), None]);
    });
}

#[test]
fn sending_blocks_until_a_consumer_frees_capacity() {
    // producer は容量 1 の channel に 4 件送る。consumer が受け取るたびに
    // 送信が再開される。FIFO 順序と wake 経由の再スケジュールの両方を確認する。
    let rt = Runtime::new();
    let got = rt.block_on(async {
        let (tx, mut rx) = mpsc::bounded::<u32>(1);
        let producer = task::spawn(async move {
            for i in 0..4 {
                tx.send(i).await.unwrap();
            }
        });
        let mut got = Vec::new();
        for _ in 0..4 {
            got.push(rx.recv().await.unwrap());
        }
        producer.await.unwrap();
        got
    });
    assert_eq!(got, vec![0, 1, 2, 3]);
}

#[test]
fn recv_waits_until_a_producer_sends() {
    let rt = Runtime::new();
    let got = rt.block_on(async {
        let (tx, mut rx) = mpsc::unbounded::<u32>();
        let producer = task::spawn(async move {
            task::yield_now().await;
            task::yield_now().await;
            tx.send(99).await.unwrap();
        });
        let got = rx.recv().await;
        producer.await.unwrap();
        got
    });
    assert_eq!(got, Some(99));
}

#[test]
fn a_disconnected_channel_wakes_a_blocked_receiver() {
    // receiver が producer の完了を待つ。producer が send せずに終了して
    // sender が drop されると、receiver は None で起きる。
    let rt = Runtime::new();
    let got = rt.block_on(async {
        let (tx, mut rx) = mpsc::unbounded::<u32>();
        let producer = task::spawn(async move {
            let _tx = tx; // send しないまま drop される
            task::yield_now().await;
        });
        let got = rx.recv().await; // None で起きる
        producer.await.unwrap();
        got
    });
    assert_eq!(got, None);
}
