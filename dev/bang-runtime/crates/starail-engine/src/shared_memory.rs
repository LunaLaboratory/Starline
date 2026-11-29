//! SharedArrayBuffer / Atomics の基盤ストレージ。
//!
//! このモジュールは「バイト列を共有する」ことだけを担当する。型付き配列 (TypedArray /
//! DataView) は SAB に対しても接続可能で、`Vm::define_shared_view` が view 記述子を
//! 登録する。Atomics は先にこの view 記述子を引き、無ければ SAB 直接 (Uint8) に
//! フォールバックする。
//!
//! ## メモリオーダリング (近似)
//!
//! ECMA-262 の Atomics 操作はすべて sequentially consistent (SeqCst) である。
//! 本 VM は単一スレッド・単一エージェントなので、実際の並行性は存在しない。
//! したがって `read_bits` / `write_bits` の前後で `atomic_fence()` を呼ぶことは
//! 実質的に no-op だが、「SeqCst として扱う」という意図を明示し、将来マルチスレッド
//! 化したときに差し替えるための境界として残す (詳細は `docs/atomics-full.md`)。

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{fence, Ordering};

/// SAB の実体。クローンは同じバイト列を指す (共有セマンティクス)。
pub type SharedBytes = Rc<RefCell<Vec<u8>>>;

/// Atomics が扱える要素型。型付き配列が登録する view 記述子でも使う。
///
/// `BigInt64` / `BigUint64` は 8 バイト幅で、Atomics の値は `Value::BigInt`
/// (Number へ変換しない) として往復する。float 型は Atomics では禁止
/// (仕様どおり `TypeError`) なのでここには含まれない。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementKind {
    Int8,
    Uint8,
    /// Uint8ClampedArray 用。Atomics の算術は Uint8 と同じ (格納時に丸め)。
    Uint8Clamped,
    Int16,
    Uint16,
    Int32,
    Uint32,
    BigInt64,
    BigUint64,
    /// Float32/Float64 は SAB 上のビューとしては保持するが、Atomics では禁止
    /// (`is_atomic() == false`)。ビット列としては u32/u64 と同じに扱う。
    Float32,
    Float64,
}

impl ElementKind {
    /// 1 要素のバイト数。
    pub fn size(self) -> usize {
        match self {
            ElementKind::Int8 | ElementKind::Uint8 | ElementKind::Uint8Clamped => 1,
            ElementKind::Int16 | ElementKind::Uint16 => 2,
            ElementKind::Int32 | ElementKind::Uint32 => 4,
            ElementKind::BigInt64 | ElementKind::BigUint64 | ElementKind::Float64 => 8,
            ElementKind::Float32 => 4,
        }
    }

    /// 符号付きか (読み取り時に符号拡張するか)。
    pub fn is_signed(self) -> bool {
        matches!(
            self,
            ElementKind::Int8 | ElementKind::Int16 | ElementKind::Int32 | ElementKind::BigInt64
        )
    }

    /// BigInt として読み書きする型か。Atomics の値変換を分岐させる。
    pub fn is_bigint(self) -> bool {
        matches!(self, ElementKind::BigInt64 | ElementKind::BigUint64)
    }

    /// Atomics 操作が許可される型か (仕様では float は不可)。
    pub fn is_atomic(self) -> bool {
        !matches!(self, ElementKind::Float32 | ElementKind::Float64)
    }

    /// 型付き配列のコンストラクタ名から対応する型を引く。
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Int8" => Some(ElementKind::Int8),
            "Uint8" => Some(ElementKind::Uint8),
            "Uint8Clamped" => Some(ElementKind::Uint8Clamped),
            "Int16" => Some(ElementKind::Int16),
            "Uint16" => Some(ElementKind::Uint16),
            "Int32" => Some(ElementKind::Int32),
            "Uint32" => Some(ElementKind::Uint32),
            "BigInt64" => Some(ElementKind::BigInt64),
            "BigUint64" => Some(ElementKind::BigUint64),
            "Float32" => Some(ElementKind::Float32),
            "Float64" => Some(ElementKind::Float64),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ElementKind::Int8 => "Int8",
            ElementKind::Uint8 => "Uint8",
            ElementKind::Uint8Clamped => "Uint8Clamped",
            ElementKind::Int16 => "Int16",
            ElementKind::Uint16 => "Uint16",
            ElementKind::Int32 => "Int32",
            ElementKind::Uint32 => "Uint32",
            ElementKind::BigInt64 => "BigInt64",
            ElementKind::BigUint64 => "BigUint64",
            ElementKind::Float32 => "Float32",
            ElementKind::Float64 => "Float64",
        }
    }
}

/// 型付き配列 (SAB 上) が持つビューの記述子。
/// `buffer` は `Vm` の shared buffer id (SAB の隠しスロットに保持する値)。
#[derive(Clone, Debug)]
pub struct SharedView {
    pub buffer: u32,
    pub byte_offset: usize,
    pub elements: usize,
    pub kind: ElementKind,
}

/// 同一アドレスへの待機をまとめるキー。`notify` はこのキーで待機キューを引く。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WaitLocation {
    pub buffer: u32,
    pub byte_offset: usize,
}

/// 1 つの保留中 wait。シングルスレッド VM では実スリープしないが、
/// `waitAsync` の Promise を `notify` が解決するための状態として保持する。
#[derive(Clone, Debug)]
pub struct Waiter {
    pub id: u64,
    pub location: WaitLocation,
    /// 監視している値の生ビット列 (要素型に依存しない比較用)。
    pub expected_bits: u64,
    pub kind: ElementKind,
    /// `None` = 無限待ち。`Some(ms)` はタイムアウト (ms)。
    /// タイマーが無い VM では満了を自動検出できない (制約 F)。
    pub timeout_ms: Option<u128>,
    /// `waitAsync` の結果 Promise id。`wait` (同期) は None。
    pub promise: Option<u32>,
}

/// 待機キューの状態遷移をまとめた構造体。
#[derive(Default, Debug)]
pub struct WaitQueues {
    pub by_location: HashMap<WaitLocation, Vec<Waiter>>,
    /// waiter id -> 場所 (登録解除を O(1) で行うための逆引き)。
    pub by_id: HashMap<u64, WaitLocation>,
}

impl WaitQueues {
    /// 待機を登録する。FIFO 順 (spec の notify は待機順序を指定しないが、
    /// 決定論的テストのため先入れ先出しを採用する)。
    pub fn register(&mut self, waiter: Waiter) {
        self.by_id.insert(waiter.id, waiter.location);
        self.by_location.entry(waiter.location).or_default().push(waiter);
    }

    /// `count` 件まで起床させ、キューから取り除いて返す。
    /// `count == usize::MAX` は `+∞` (全件) を表す。
    pub fn wake(&mut self, location: WaitLocation, count: usize) -> Vec<Waiter> {
        let Some(queue) = self.by_location.get_mut(&location) else {
            return Vec::new();
        };
        let n = count.min(queue.len());
        let woken: Vec<Waiter> = queue.drain(..n).collect();
        for w in &woken {
            self.by_id.remove(&w.id);
        }
        if queue.is_empty() {
            self.by_location.remove(&location);
        }
        woken
    }

    /// id で登録を取り消す (Promise を破棄するとき)。
    pub fn cancel(&mut self, id: u64) -> Option<Waiter> {
        let location = self.by_id.remove(&id)?;
        let queue = self.by_location.get_mut(&location)?;
        let pos = queue.iter().position(|w| w.id == id)?;
        let waiter = queue.remove(pos);
        if queue.is_empty() {
            self.by_location.remove(&location);
        }
        Some(waiter)
    }

    pub fn pending(&self, location: WaitLocation) -> usize {
        self.by_location.get(&location).map(|q| q.len()).unwrap_or(0)
    }
}

/// SeqCst の境界としての fence。単一スレッドでは可観測な効果は無い。
pub fn atomic_fence() {
    fence(Ordering::SeqCst);
}

/// ビット列を符号なしで読み取る (リトルエンディアン)。
pub fn read_bits(bytes: &[u8], offset: usize, kind: ElementKind) -> u64 {
    atomic_fence();
    let out = match kind.size() {
        1 => bytes[offset] as u64,
        2 => u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) as u64,
        4 => u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ]) as u64,
        8 => u64::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]),
        _ => unreachable!("unsupported element size"),
    };
    atomic_fence();
    out
}

/// ビット列を書き込む (下位 size*8 bit だけを使う)。
pub fn write_bits(bytes: &mut [u8], offset: usize, kind: ElementKind, bits: u64) {
    atomic_fence();
    match kind.size() {
        1 => bytes[offset] = bits as u8,
        2 => bytes[offset..offset + 2].copy_from_slice(&(bits as u16).to_le_bytes()),
        4 => bytes[offset..offset + 4].copy_from_slice(&(bits as u32).to_le_bytes()),
        8 => bytes[offset..offset + 8].copy_from_slice(&bits.to_le_bytes()),
        _ => unreachable!("unsupported element size"),
    }
    atomic_fence();
}

/// 要素幅のマスク。
pub fn mask(kind: ElementKind) -> u64 {
    let width = kind.size() * 8;
    if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    }
}

/// 符号なしビット列を JS の Number (i64 で表現) へデコードする。
/// BigInt 型では生の u64 ビット列がそのまま返る (呼出側が BigInt を組み立てる)。
pub fn decode(bits: u64, kind: ElementKind) -> i64 {
    let bits = bits & mask(kind);
    let width = kind.size() * 8;
    if kind.is_signed() && width < 64 {
        // 符号拡張: 上位 (64 - width) bit を埋めてから i64 として解釈。
        ((bits << (64 - width)) as i64) >> (64 - width)
    } else {
        bits as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_sizes_and_decode() {
        assert_eq!(ElementKind::Int8.size(), 1);
        assert_eq!(ElementKind::Uint16.size(), 2);
        assert_eq!(ElementKind::Int32.size(), 4);
        assert_eq!(ElementKind::BigInt64.size(), 8);
        assert_eq!(ElementKind::BigUint64.size(), 8);
        assert!(ElementKind::BigInt64.is_bigint());
        assert!(ElementKind::BigUint64.is_bigint());
        assert!(!ElementKind::Uint8.is_bigint());
        assert_eq!(ElementKind::from_name("BigInt64"), Some(ElementKind::BigInt64));
        assert_eq!(ElementKind::BigUint64.name(), "BigUint64");
        assert_eq!(decode(0xff, ElementKind::Uint8), 255);
        assert_eq!(decode(0xff, ElementKind::Int8), -1);
        assert_eq!(decode(0xffff, ElementKind::Int16), -1);
        assert_eq!(decode(0xffffffff, ElementKind::Uint32), 4294967295);
        assert_eq!(decode(u64::MAX, ElementKind::BigInt64), -1);
        assert_eq!(decode(u64::MAX, ElementKind::BigUint64), -1); // 生ビット as i64
    }

    #[test]
    fn read_write_round_trip() {
        let mut bytes = vec![0u8; 16];
        write_bits(&mut bytes, 2, ElementKind::Int32, (-2i32 as u32) as u64);
        assert_eq!(read_bits(&bytes, 2, ElementKind::Int32), (-2i32 as u32) as u64);
        assert_eq!(decode(read_bits(&bytes, 2, ElementKind::Int32), ElementKind::Int32), -2);

        write_bits(&mut bytes, 4, ElementKind::BigUint64, u64::MAX - 1);
        assert_eq!(read_bits(&bytes, 4, ElementKind::BigUint64), u64::MAX - 1);
    }

    #[test]
    fn shared_bytes_clone_is_aliased() {
        let a: SharedBytes = Rc::new(RefCell::new(vec![0u8; 4]));
        let b = a.clone();
        b.borrow_mut()[0] = 7;
        assert_eq!(a.borrow()[0], 7);
    }

    #[test]
    fn wait_queue_fifo_and_wake_count() {
        let mut q = WaitQueues::default();
        let loc = WaitLocation { buffer: 1, byte_offset: 2 };
        for i in 0..3 {
            q.register(Waiter {
                id: i,
                location: loc,
                expected_bits: 0,
                kind: ElementKind::Int32,
                timeout_ms: None,
                promise: None,
            });
        }
        assert_eq!(q.pending(loc), 3);
        let woken = q.wake(loc, 2);
        assert_eq!(woken.iter().map(|w| w.id).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!(q.pending(loc), 1);
        let rest = q.wake(loc, usize::MAX);
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].id, 2);
        assert_eq!(q.pending(loc), 0);
    }

    #[test]
    fn wait_queue_cancel() {
        let mut q = WaitQueues::default();
        let loc = WaitLocation { buffer: 0, byte_offset: 0 };
        q.register(Waiter {
            id: 7,
            location: loc,
            expected_bits: 0,
            kind: ElementKind::Int32,
            timeout_ms: Some(0),
            promise: Some(3),
        });
        assert_eq!(q.cancel(7).unwrap().promise, Some(3));
        assert_eq!(q.pending(loc), 0);
    }

    // ---- 許容逸脱マニフェスト (docs/atomics-deviations.md) の回帰テスト ----

    #[test]
    fn deviation_d_shared_bytes_alias_single_vm() {
        // 複数エージェントの代わりに、同一 VM 内で Rc をクローンして共有する。
        let bytes: SharedBytes = Rc::new(RefCell::new(vec![0u8; 8]));
        let alias = bytes.clone();
        {
            let mut b = bytes.borrow_mut();
            write_bits(&mut b[..], 0, ElementKind::Int32, 0x0102_0304);
        }
        assert_eq!(read_bits(&alias.borrow()[..], 0, ElementKind::Int32), 0x0102_0304);
    }

    #[test]
    fn deviation_e_seqcst_fence_approximation() {
        // fence はバイト列を変更せず、単一スレッドでは観測差を生まない。
        let mut bytes = vec![0u8; 8];
        atomic_fence();
        write_bits(&mut bytes, 0, ElementKind::Int32, 0x1122_3344);
        atomic_fence();
        assert_eq!(read_bits(&bytes, 0, ElementKind::Int32), 0x1122_3344);
        let before = bytes.clone();
        atomic_fence();
        assert_eq!(bytes, before);
    }
}
