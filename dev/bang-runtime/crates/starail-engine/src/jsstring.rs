//! JS 文字列の内部表現: UTF-16 コードユニット列。
//!
//! Rust の `String` は UTF-8 なので孤立サロゲート (U+D800..=U+DFFF) を
//! 表現できない。ECMAScript の文字列は UTF-16 コードユニット列であるため、
//! VM 内の文字列値はすべてこのラッパーで保持する。
//!
//! Host ABI 境界 (C API / `Host::call` / エラー表示) では
//! [`JsString::to_lossy_string`] で UTF-8 の `String` へ変換する。
//! 変換は境界でのみ行い、VM 内部ではコードユニットをそのまま扱う。

/// UTF-16 コードユニット列で保持する JS 文字列。
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JsString {
    units: Vec<u16>,
}

impl JsString {
    /// 空文字列。
    pub fn new() -> Self {
        Self { units: Vec::new() }
    }

    /// コードユニット列から構築 (孤立サロゲートもそのまま保持する)。
    pub fn from_units(units: Vec<u16>) -> Self {
        Self { units }
    }

    /// コードユニット列のスライスから構築。
    pub fn from_slice(units: &[u16]) -> Self {
        Self { units: units.to_vec() }
    }

    /// Rust の UTF-8 文字列から構築 (Host ABI 境界の入力変換)。
    pub fn from_str(s: &str) -> Self {
        Self { units: s.encode_utf16().collect() }
    }

    /// コードユニット列への参照。
    pub fn units(&self) -> &[u16] {
        &self.units
    }

    /// コードユニット列を取り出す。
    pub fn into_units(self) -> Vec<u16> {
        self.units
    }

    /// 文字列長 (UTF-16 コードユニット数)。Rust の `chars().count()` ではない。
    pub fn len(&self) -> usize {
        self.units.len()
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }

    /// Host ABI 境界向けの UTF-8 文字列 (孤立サロゲートは U+FFFD になる)。
    pub fn to_lossy_string(&self) -> String {
        String::from_utf16_lossy(&self.units)
    }

    pub fn push(&mut self, unit: u16) {
        self.units.push(unit);
    }

    pub fn extend_from_slice(&mut self, units: &[u16]) {
        self.units.extend_from_slice(units);
    }
}

impl From<&str> for JsString {
    fn from(s: &str) -> Self {
        Self::from_str(s)
    }
}

impl From<String> for JsString {
    fn from(s: String) -> Self {
        Self::from_str(&s)
    }
}

impl From<Vec<u16>> for JsString {
    fn from(units: Vec<u16>) -> Self {
        Self::from_units(units)
    }
}

impl std::fmt::Display for JsString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_lossy_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lone_surrogates_are_preserved() {
        let s = JsString::from_units(vec![0xD800, 0x0041, 0xDC00]);
        assert_eq!(s.len(), 3);
        assert_eq!(s.units(), &[0xD800, 0x0041, 0xDC00]);
        assert_eq!(s.to_lossy_string(), "\u{FFFD}A\u{FFFD}");
    }

    #[test]
    fn from_str_counts_code_units_not_scalars() {
        let s = JsString::from_str("😀A");
        assert_eq!(s.len(), 3);
        assert_eq!(s.units(), &[0xD83D, 0xDE00, 0x0041]);
    }
}
