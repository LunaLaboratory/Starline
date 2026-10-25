//! mpsc.rs - multi-producer single-consumer channel (FIFO 意味論)。
//!
//! 仕様の正本 (`projects/software/oss4/reports/06-tokio-analysis.md` §5.1) からは
//! **意味論のみ**を写し取る:
//! * 厳密な FIFO 順序 (送られた順に届く)。
//! * bounded は backpressure (容量で送り手を止める)、unbounded は即時完了。
//! * close 後の動作: close 後もバッファ済みの値は受信でき、空になったら
//!   `None`。close 後の send はエラー。
//! * Receiver が drop されると送信側は切断エラーになる。
//! ロックフリーな block list (レポートの提案 2) は**実装しない**。単一スレッド
//! ランタイム向けなので `Mutex` + `VecDeque` で意味論を満たす。

use std::collections::VecDeque;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

/// `try_recv` の失敗。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TryRecvError {
    /// バッファは空だが開いている。
    Empty,
    /// 全 sender が drop されたか close された。
    Disconnected,
}

impl fmt::Display for TryRecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TryRecvError::Empty => write!(f, "receiving on an empty channel"),
            TryRecvError::Disconnected => write!(f, "channel is disconnected"),
        }
    }
}

impl std::error::Error for TryRecvError {}

/// `try_send` の失敗。`Full` は bounded の容量不足。
#[derive(Debug, PartialEq, Eq)]
pub enum TrySendError<T> {
    Full(T),
    Closed(T),
}

impl<T> fmt::Display for TrySendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TrySendError::Full(_) => write!(f, "sending on a full channel"),
            TrySendError::Closed(_) => write!(f, "sending on a closed channel"),
        }
    }
}

impl<T> std::error::Error for TrySendError<T> where T: std::fmt::Debug {}

/// `send` の失敗 (切断)。値はエラーから戻せる。
#[derive(Debug, PartialEq, Eq)]
pub struct SendError<T>(pub T);

impl<T> fmt::Display for SendError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sending on a closed channel")
    }
}

impl<T> std::error::Error for SendError<T> where T: std::fmt::Debug {}

struct State<T> {
    queue: VecDeque<T>,
    /// 0 = unbounded。
    capacity: usize,
    senders: usize,
    /// close 済み = これ以上の send は受け付けない。
    closed: bool,
    recv_waker: Option<Waker>,
    /// 容量待ちの sender 群。容量が空いたら全員起こす (簡易 fair 実装)。
    send_wakers: Vec<Waker>,
}

struct Inner<T> {
    state: Mutex<State<T>>,
}

/// 送信側。`Clone` で multi-producer になる。
pub struct Sender<T> {
    inner: Arc<Inner<T>>,
}

/// 受信側 (single consumer)。
pub struct Receiver<T> {
    inner: Arc<Inner<T>>,
}

fn register(list: &mut Vec<Waker>, waker: &Waker) {
    if !list.iter().any(|w| w.will_wake(waker)) {
        list.push(waker.clone());
    }
}

fn channel_with<T>(capacity: usize) -> (Sender<T>, Receiver<T>) {
    let inner = Arc::new(Inner {
        state: Mutex::new(State {
            queue: VecDeque::new(),
            capacity,
            senders: 1,
            closed: false,
            recv_waker: None,
            send_wakers: Vec::new(),
        }),
    });
    (Sender { inner: inner.clone() }, Receiver { inner })
}

/// bounded channel を生成する (容量 1 以上)。
pub fn bounded<T>(buffer: usize) -> (Sender<T>, Receiver<T>) {
    assert!(buffer > 0, "bounded channel needs a capacity >= 1");
    channel_with(buffer)
}

/// unbounded channel を生成する。
pub fn unbounded<T>() -> (Sender<T>, Receiver<T>) {
    channel_with(0)
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.inner.state.lock().unwrap().senders += 1;
        Sender {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T> Sender<T> {
    fn wake_receiver(state: &mut State<T>) -> Option<Waker> {
        state.recv_waker.take()
    }

    /// 値を送る。bounded で容量が満杯なら空くまで待つ。
    pub async fn send(&self, value: T) -> Result<(), SendError<T>> {
        let mut value = Some(value);
        std::future::poll_fn(|cx| {
            let mut state = self.inner.state.lock().unwrap();
            if state.closed {
                let value = value.take().expect("polled after completion");
                drop(state);
                return Poll::Ready(Err(SendError(value)));
            }
            if state.capacity == 0 || state.queue.len() < state.capacity {
                let value = value.take().expect("polled after completion");
                state.queue.push_back(value);
                let waker = Self::wake_receiver(&mut state);
                drop(state);
                if let Some(waker) = waker {
                    waker.wake();
                }
                return Poll::Ready(Ok(()));
            }
            register(&mut state.send_wakers, cx.waker());
            Poll::Pending
        })
        .await
    }

    /// ブロックせずに送る。bounded で満杯なら `Full`。
    pub fn try_send(&self, value: T) -> Result<(), TrySendError<T>> {
        let mut state = self.inner.state.lock().unwrap();
        if state.closed {
            return Err(TrySendError::Closed(value));
        }
        if state.capacity != 0 && state.queue.len() >= state.capacity {
            return Err(TrySendError::Full(value));
        }
        state.queue.push_back(value);
        let waker = Self::wake_receiver(&mut state);
        drop(state);
        if let Some(waker) = waker {
            waker.wake();
        }
        Ok(())
    }

    /// 容量 (`None` = unbounded)。
    pub fn capacity(&self) -> Option<usize> {
        let state = self.inner.state.lock().unwrap();
        if state.capacity == 0 {
            None
        } else {
            Some(state.capacity)
        }
    }

    /// close 済み (receiver が drop されたか `close` された) か。
    pub fn is_closed(&self) -> bool {
        self.inner.state.lock().unwrap().closed
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut state = self.inner.state.lock().unwrap();
        state.senders -= 1;
        if state.senders == 0 {
            state.closed = true;
            let waker = state.recv_waker.take();
            drop(state);
            if let Some(waker) = waker {
                waker.wake();
            }
        }
    }
}

impl<T> Receiver<T> {
    /// 値を受信する。空で開いていれば待つ。close かつ空なら `None`。
    pub async fn recv(&mut self) -> Option<T> {
        std::future::poll_fn(|cx| {
            let mut state = self.inner.state.lock().unwrap();
            if let Some(value) = state.queue.pop_front() {
                // 容量が空いたので待ち中の sender を起こす
                let waiters = std::mem::take(&mut state.send_wakers);
                drop(state);
                for waker in waiters {
                    waker.wake();
                }
                return Poll::Ready(Some(value));
            }
            if state.closed {
                return Poll::Ready(None);
            }
            let replace = match &state.recv_waker {
                Some(w) => !w.will_wake(cx.waker()),
                None => true,
            };
            if replace {
                state.recv_waker = Some(cx.waker().clone());
            }
            Poll::Pending
        })
        .await
    }

    /// ブロックせずに受信する。
    pub fn try_recv(&self) -> Result<T, TryRecvError> {
        let mut state = self.inner.state.lock().unwrap();
        if let Some(value) = state.queue.pop_front() {
            let waiters = std::mem::take(&mut state.send_wakers);
            drop(state);
            for waker in waiters {
                waker.wake();
            }
            return Ok(value);
        }
        if state.closed {
            Err(TryRecvError::Disconnected)
        } else {
            Err(TryRecvError::Empty)
        }
    }

    /// channel を閉じる。バッファ済みの値は引き続き受信できる。
    pub fn close(&self) {
        let mut state = self.inner.state.lock().unwrap();
        state.closed = true;
        let waiters = std::mem::take(&mut state.send_wakers);
        drop(state);
        for waker in waiters {
            waker.wake();
        }
    }

    /// バッファ内の値数。
    pub fn len(&self) -> usize {
        self.inner.state.lock().unwrap().queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// close 済みか。
    pub fn is_closed(&self) -> bool {
        self.inner.state.lock().unwrap().closed
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let mut state = self.inner.state.lock().unwrap();
        state.closed = true;
        state.recv_waker = None;
        let waiters = std::mem::take(&mut state.send_wakers);
        drop(state);
        for waker in waiters {
            waker.wake();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unbounded_send_and_fifo_order_without_a_runtime() {
        // mpsc はランタイム外でも同期 API だけで使える (spec §5.1)
        let (tx, rx) = unbounded::<u32>();
        assert!(tx.try_send(1).is_ok());
        tx.try_send(2).unwrap();
        tx.try_send(3).unwrap();
        assert_eq!(rx.len(), 3);
        assert_eq!(rx.try_recv(), Ok(1));
        assert_eq!(rx.try_recv(), Ok(2));
        assert_eq!(rx.try_recv(), Ok(3));
        assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
    }

    #[test]
    fn dropping_all_senders_disconnects() {
        let (tx, rx) = unbounded::<u32>();
        let tx2 = tx.clone();
        tx.try_send(1).unwrap();
        drop(tx);
        // tx2 が残っているので切断しない。バッファ済みの値も読める。
        assert_eq!(rx.len(), 1);
        assert_eq!(rx.try_recv(), Ok(1));
        drop(tx2);
        assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
    }

    #[test]
    fn sending_after_the_receiver_is_dropped_fails() {
        let (tx, rx) = unbounded::<u32>();
        tx.try_send(7).unwrap();
        drop(rx);
        assert_eq!(tx.try_send(8), Err(TrySendError::Closed(8)));
    }

    #[test]
    fn close_keeps_buffered_values_but_rejects_new_sends() {
        let (tx, rx) = unbounded::<u32>();
        tx.try_send(41).unwrap();
        rx.close();
        assert_eq!(tx.try_send(42), Err(TrySendError::Closed(42)));
        assert!(rx.is_closed());
        assert_eq!(rx.try_recv(), Ok(41));
        assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
    }

    #[test]
    fn bounded_backpressure_is_visible_through_try_send() {
        let (tx, rx) = bounded::<u32>(2);
        assert_eq!(tx.capacity(), Some(2));
        tx.try_send(1).unwrap();
        tx.try_send(2).unwrap();
        assert_eq!(tx.try_send(3), Err(TrySendError::Full(3)));
        assert_eq!(rx.try_recv(), Ok(1));
        tx.try_send(3).unwrap(); // 容量が空いた
        drop(rx);
        assert_eq!(tx.try_send(4), Err(TrySendError::Closed(4)));
    }
}
