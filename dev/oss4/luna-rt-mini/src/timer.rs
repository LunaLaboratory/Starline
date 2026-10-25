//! timer.rs - hashed timing wheel (6 level x 64 slot) と `sleep`。
//!
//! 設計は仕様の正本 (`projects/software/oss4/reports/06-tokio-analysis.md` §4.5, 提案 3):
//! * 6 level x 64 slot。level 0 の 1 slot = 1 ms、level n の 1 slot は
//!   level (n-1) の全域 (= 64^n ms)。
//! * 各 level は `occupied: u64` bitfield で占有スロットを管理 (空スロットの
//!   ポインタ走査を避ける)。
//! * 上位 level の slot の時間窓が開いたら (その slot の開始時刻に達したら)
//!   下位 level へ再配分 (cascade)。期限が過ぎていれば発火。
//! * 分解能 1 ms。ミリ秒未満は切り上げない (ms に丸めた時刻で比較する)。

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::OnceLock;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

/// プロセス共通の時刻原点。`sleep` が**生成時**に期限を確定できるようにするため
/// (tokio の `sleep` と同様、期限は future を poner た瞬間に決まる)。
fn origin() -> Instant {
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    *ORIGIN.get_or_init(Instant::now)
}

/// 時刻原点からの経過ミリ秒 (分解能 1 ms)。全 Runtime で共通。
pub(crate) fn now_ms() -> u64 {
    origin().elapsed().as_millis() as u64
}

const LEVELS: usize = 6;
const SLOTS: usize = 64;
/// level n の 1 slot が表すミリ秒数 (Varghese & Lauck の hashed wheel)。
const SPANS_MS: [u64; LEVELS] = [1, 64, 4_096, 262_144, 16_777_216, 1_073_741_824];

/// wheel が管理する 1 件の sleep 登録。`Sleep` future と共有する。
pub(crate) struct SleepState {
    /// 起動からの経過ミリ秒で表した絶対期限。
    pub deadline: u64,
    pub fired: bool,
    pub waker: Option<Waker>,
    in_wheel: bool,
}

impl SleepState {
    /// 発火させる。保持していた waker を返す (呼び出し側が wake する)。
    pub(crate) fn fire(&mut self) -> Option<Waker> {
        self.fired = true;
        self.waker.take()
    }
}

struct Entry {
    deadline: u64,
    state: Rc<RefCell<SleepState>>,
}

struct Level {
    slots: [Vec<Entry>; SLOTS],
    /// 占有スロットの bitfield。bit i = slot i が非空。
    occupied: u64,
}

impl Level {
    fn new() -> Self {
        Level {
            slots: std::array::from_fn(|_| Vec::new()),
            occupied: 0,
        }
    }
}

pub(crate) struct Wheel {
    levels: [Level; LEVELS],
    /// wheel の論理クロック (最後に advance した時刻)。insert の level 選択に使う。
    now: u64,
}

impl Wheel {
    pub(crate) fn new() -> Self {
        Wheel {
            levels: std::array::from_fn(|_| Level::new()),
            now: 0,
        }
    }

    /// ランタイム起動からの経過ミリ秒 (分解能 1 ms)。
    pub(crate) fn now_ms(&self) -> u64 {
        now_ms()
    }

    fn insert_at(&mut self, level: usize, deadline: u64, state: Rc<RefCell<SleepState>>) {
        let span = SPANS_MS[level];
        let idx = ((deadline / span) % SLOTS as u64) as usize;
        self.levels[level].slots[idx].push(Entry { deadline, state });
        self.levels[level].occupied |= 1 << idx;
    }

    fn pick_level(dt: u64) -> usize {
        let mut level = 0;
        // level L が受けられるのは dt < SPANS_MS[L + 1] (level L の全域) まで。
        while level + 1 < LEVELS && dt >= SPANS_MS[level + 1] {
            level += 1;
        }
        level
    }

    pub(crate) fn insert(&mut self, deadline: u64, state: Rc<RefCell<SleepState>>) {
        let dt = deadline.saturating_sub(self.now);
        let level = Self::pick_level(dt);
        self.insert_at(level, deadline, state);
    }

    /// 時刻を `now` まで進め、発火した登録を返す。wake は呼び出し側が行う。
    pub(crate) fn advance(&mut self, now: u64) -> Vec<Rc<RefCell<SleepState>>> {
        if now > self.now {
            self.now = now;
        }
        let mut fired: Vec<Rc<RefCell<SleepState>>> = Vec::new();

        // 上位 level から下位 level へ cascade。slot の時間窓が開いた
        // (now がその slot の開始時刻に達した) エントリを下位 level に移す。
        for level in (1..LEVELS).rev() {
            let span = SPANS_MS[level];
            for idx in 0..SLOTS {
                let bit = 1u64 << idx;
                if self.levels[level].occupied & bit == 0 {
                    continue;
                }
                let entries = std::mem::take(&mut self.levels[level].slots[idx]);
                let mut kept: Vec<Entry> = Vec::new();
                for entry in entries {
                    // slot の窓 [k*span, (k+1)*span) が開いたか = now/span >= deadline/span
                    if now / span >= entry.deadline / span {
                        if entry.deadline <= now {
                            fired.push(entry.state);
                        } else {
                            self.insert_at(level - 1, entry.deadline, entry.state);
                        }
                    } else {
                        kept.push(entry);
                    }
                }
                if kept.is_empty() {
                    self.levels[level].occupied &= !bit;
                } else {
                    self.levels[level].slots[idx] = kept;
                }
            }
        }

        // level 0: 期限が来たものを発火。slot 位置に関係なく実期限で判定する。
        for idx in 0..SLOTS {
            let bit = 1u64 << idx;
            if self.levels[0].occupied & bit == 0 {
                continue;
            }
            let entries = std::mem::take(&mut self.levels[0].slots[idx]);
            let mut kept: Vec<Entry> = Vec::new();
            for entry in entries {
                if entry.deadline <= now {
                    fired.push(entry.state);
                } else {
                    kept.push(entry);
                }
            }
            if kept.is_empty() {
                self.levels[0].occupied &= !bit;
            } else {
                self.levels[0].slots[idx] = kept;
            }
        }

        // 同時刻の判定で複数エントリが期限到来した場合、slot のハッシュ位置順ではなく
        // **期限順**に発火させる (wake されるタスクの実行順が決まる的)。
        fired.sort_by_key(|state| state.borrow().deadline);
        fired
    }

    /// 次の発火までの待ち時間。発火予定が無ければ `None`。
    pub(crate) fn next_delay(&self, now: u64) -> Option<Duration> {
        let mut min: Option<u64> = None;
        for level in 0..LEVELS {
            for idx in 0..SLOTS {
                if self.levels[level].occupied & (1 << idx) == 0 {
                    continue;
                }
                for entry in &self.levels[level].slots[idx] {
                    min = Some(match min {
                        Some(current) if current <= entry.deadline => current,
                        _ => entry.deadline,
                    });
                }
            }
        }
        min.map(|deadline| Duration::from_millis(deadline.saturating_sub(now).max(1)))
    }

    /// 全ての登録を捨てる (runtime shutdown 時)。保持していた waker は
    /// ここで drop され、task の参照を解放する。
    pub(crate) fn clear(&mut self) {
        for level in 0..LEVELS {
            self.levels[level].occupied = 0;
            for slot in &mut self.levels[level].slots {
                slot.clear();
            }
        }
    }
}

/// 期限付き sleep。`timer::sleep(d)` で生成する。
pub struct Sleep {
    state: Rc<RefCell<SleepState>>,
}

/// `duration` 後の sleep future。期限は**生成時**に確定する (tokio 同様)。
/// ランタイムコンテクストは不要 (poll 時に現在のランタイムの wheel へ登録する)。
pub fn sleep(duration: Duration) -> Sleep {
    let deadline = now_ms().saturating_add(duration.as_millis() as u64);
    Sleep {
        state: Rc::new(RefCell::new(SleepState {
            deadline,
            fired: false,
            waker: None,
            in_wheel: false,
        })),
    }
}

impl Sleep {
    /// 起動からの経過ミリ秒で表した絶対期限。
    pub fn deadline(&self) -> u64 {
        self.state.borrow().deadline
    }
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();
        let mut st = this.state.borrow_mut();
        if st.fired {
            return Poll::Ready(());
        }
        let sched = crate::current_scheduler();
        let now = sched.now_ms();
        // 過去期限 (0ms や丸め) は即座に完了。
        if st.deadline <= now {
            st.fired = true;
            return Poll::Ready(());
        }
        if !st.in_wheel {
            let handle = Rc::clone(&this.state);
            sched.wheel.borrow_mut().insert(st.deadline, handle);
            st.in_wheel = true;
        }
        let replace = match &st.waker {
            Some(w) => !w.will_wake(cx.waker()),
            None => true,
        };
        if replace {
            st.waker = Some(cx.waker().clone());
        }
        Poll::Pending
    }
}

// ---------------------------------------------------------------------------
// unit tests (wheel)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn state(deadline: u64) -> Rc<RefCell<SleepState>> {
        Rc::new(RefCell::new(SleepState {
            deadline,
            fired: false,
            waker: None,
            in_wheel: true,
        }))
    }

    #[test]
    fn pick_level_follows_slot_spans() {
        assert_eq!(Wheel::pick_level(0), 0);
        assert_eq!(Wheel::pick_level(63), 0);
        assert_eq!(Wheel::pick_level(64), 1);
        assert_eq!(Wheel::pick_level(4_095), 1);
        assert_eq!(Wheel::pick_level(4_096), 2);
        assert_eq!(Wheel::pick_level(262_143), 2);
        assert_eq!(Wheel::pick_level(262_144), 3);
        assert_eq!(Wheel::pick_level(16_777_215), 3);
        assert_eq!(Wheel::pick_level(16_777_216), 4);
        assert_eq!(Wheel::pick_level(u64::MAX), 5);
    }

    #[test]
    fn short_sleep_fires_at_its_deadline() {
        let mut wheel = Wheel::new();
        let st = state(wheel.now_ms() + 30);
        wheel.insert(st.borrow().deadline, st.clone());
        let early = wheel.advance(wheel.now_ms() + 10);
        assert!(early.is_empty());
        assert!(!st.borrow().fired);
        let late = wheel.advance(wheel.now_ms() + 29);
        assert!(late.is_empty());
        let fired = wheel.advance(wheel.now_ms() + 30);
        assert_eq!(fired.len(), 1);
    }

    #[test]
    fn high_level_entries_cascade_and_fire_on_time() {
        // 300 s 先 -> insert 時 level 3 (span 262144 ms)
        let mut wheel = Wheel::new();
        let deadline = wheel.now_ms() + 300_000;
        let st = state(deadline);
        wheel.insert(deadline, st.clone());

        // まだ窓が開いていない途中経過では発火しない
        let before = wheel.advance(wheel.now_ms() + 250_000);
        assert!(before.is_empty());

        // 期限ちょうどでは必ず発火する (cascade 後に level 0 で実期限判定)
        let fired = wheel.advance(wheel.now_ms() + 300_000);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].borrow().deadline, deadline);
    }

    #[test]
    fn past_deadline_fires_on_the_next_advance() {
        let mut wheel = Wheel::new();
        let st = state(wheel.now_ms()); // 過去/同時刻
        wheel.insert(st.borrow().deadline, st.clone());
        let fired = wheel.advance(wheel.now_ms() + 1);
        assert_eq!(fired.len(), 1);
    }

    #[test]
    fn next_delay_reports_the_earliest_deadline() {
        let mut wheel = Wheel::new();
        assert_eq!(wheel.next_delay(wheel.now_ms()), None);
        let far = wheel.now_ms() + 5_000;
        let near = wheel.now_ms() + 25;
        wheel.insert(far, state(far));
        wheel.insert(near, state(near));
        let delay = wheel.next_delay(wheel.now_ms()).expect("a delay");
        // 最少 1ms に切り上げるので、近い方の期限までであることを確認
        assert!(delay <= Duration::from_millis(25));
        assert!(delay >= Duration::from_millis(1));
    }

    #[test]
    fn entries_are_removed_once_fired() {
        let mut wheel = Wheel::new();
        let st = state(wheel.now_ms() + 5);
        wheel.insert(st.borrow().deadline, st.clone());
        assert!(wheel.next_delay(wheel.now_ms()).is_some());
        let _ = wheel.advance(wheel.now_ms() + 5);
        assert_eq!(wheel.next_delay(wheel.now_ms()), None);
    }
}
