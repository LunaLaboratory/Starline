//! SharedArrayBuffer / Atomics の基盤ストレージ。
//!
//! このモジュールは「バイト列を共有する」ことだけを担当する。型付き配列 (TypedArray /
//! DataView) は未実装なので、`Atomics` は当面 SharedArrayBuffer を `Uint8` の
//! ビューとして扱う (fn の呼出規約は仕様どおり `Atomics.load(view, index)` のまま)。
//!
//! 将来 TypedArray を追加するときは、そのオブジェクト生成時に
//! `Vm::define_shared_view` を呼んで `SharedView` を登録する。Atomics は
//! 先にこの view 記述子を引き、無ければ SAB 直接 (Uint8) にフォールバックする。
//! これにより Atomics 側の API を変更せずに型付き配列を接続できる。

use std::cell::RefCell;
use std::rc::Rc;

/// SAB の実体。クローンは同じバイト列を指す (共有セマンティクス)。
pub type SharedBytes = Rc<RefCell<Vec<u8>>>;

/// Atomics が扱える要素型。型付き配列が登録する view 記述子でも使う。
///
/// 64bit 型 (BigInt64 / BigUint64) と float 型は Atomics では未対応。
/// 追加するときは `read_bits` / `write_bits` を拡張する。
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
}

impl ElementKind {
    /// 1 要素のバイト数。
    pub fn size(self) -> usize {
        match self {
            ElementKind::Int8 | ElementKind::Uint8 | ElementKind::Uint8Clamped => 1,
            ElementKind::Int16 | ElementKind::Uint16 => 2,
            ElementKind::Int32 | ElementKind::Uint32 => 4,
        }
    }

    /// 符号付きか (読み取り時に符号拡張するか)。
    pub fn is_signed(self) -> bool {
        matches!(self, ElementKind::Int8 | ElementKind::Int16 | ElementKind::Int32)
    }

    /// 型付き配列のコンストラクタ名から対応する型を引く (将来の接続用)。
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Int8" => Some(ElementKind::Int8),
            "Uint8" => Some(ElementKind::Uint8),
            "Uint8Clamped" => Some(ElementKind::Uint8Clamped),
            "Int16" => Some(ElementKind::Int16),
            "Uint16" => Some(ElementKind::Uint16),
            "Int32" => Some(ElementKind::Int32),
            "Uint32" => Some(ElementKind::Uint32),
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
        }
    }
}

/// 型付き配列 (将来) が SAB 上に持つビューの記述子。
/// `buffer` は `Vm` の shared buffer id (SAB の隠しスロットに保持する値)。
#[derive(Clone, Debug)]
pub struct SharedView {
    pub buffer: u32,
    pub byte_offset: usize,
    pub elements: usize,
    pub kind: ElementKind,
}

/// ビット列を符号なしで読み取る (リトルエンディアン)。
pub fn read_bits(bytes: &[u8], offset: usize, kind: ElementKind) -> u64 {
    match kind.size() {
        1 => bytes[offset] as u64,
        2 => u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) as u64,
        4 => u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ]) as u64,
        _ => unreachable!("unsupported element size"),
    }
}

/// ビット列を書き込む (下位 size*8 bit だけを使う)。
pub fn write_bits(bytes: &mut [u8], offset: usize, kind: ElementKind, bits: u64) {
    match kind.size() {
        1 => bytes[offset] = bits as u8,
        2 => bytes[offset..offset + 2].copy_from_slice(&(bits as u16).to_le_bytes()),
        4 => bytes[offset..offset + 4].copy_from_slice(&(bits as u32).to_le_bytes()),
        _ => unreachable!("unsupported element size"),
    }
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
        assert_eq!(decode(0xff, ElementKind::Uint8), 255);
        assert_eq!(decode(0xff, ElementKind::Int8), -1);
        assert_eq!(decode(0xffff, ElementKind::Int16), -1);
        assert_eq!(decode(0xffffffff, ElementKind::Uint32), 4294967295);
    }

    #[test]
    fn read_write_round_trip() {
        let mut bytes = vec![0u8; 8];
        write_bits(&mut bytes, 2, ElementKind::Int32, (-2i32 as u32) as u64);
        assert_eq!(read_bits(&bytes, 2, ElementKind::Int32), (-2i32 as u32) as u64);
        assert_eq!(decode(read_bits(&bytes, 2, ElementKind::Int32), ElementKind::Int32), -2);
    }

    #[test]
    fn shared_bytes_clone_is_aliased() {
        let a: SharedBytes = Rc::new(RefCell::new(vec![0u8; 4]));
        let b = a.clone();
        b.borrow_mut()[0] = 7;
        assert_eq!(a.borrow()[0], 7);
    }
}
