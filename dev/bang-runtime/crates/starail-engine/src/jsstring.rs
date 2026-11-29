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

    /// Rust の `&str` との等価比較 (コードユニット列で比較する)。
    pub fn eq_str(&self, s: &str) -> bool {
        self.units == s.encode_utf16().collect::<Vec<u16>>()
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

/// oxc が `StringLiteral` / `TemplateElement` に埋め込む孤立サロゲート符号を復号する。
///
/// oxc は Rust の `String` に孤立サロゲートを直接保持できないため、
/// `lone_surrogates` フラグを立てたうえで値を次のように符号化する:
///
/// - 孤立サロゲート `XXXX` (16bit) → `U+FFFD` + 4桁の16進数
/// - 元々の `U+FFFD` → `U+FFFD` + `fffd`
///
/// ここではその印 (`U+FFFD` + 4桁の16進数) を走査して UTF-16 コードユニットへ戻す。
/// oxc 自身の ESTree デシリアライザ (`value.replace(/\\uFFFD(.{4})/g, ...)`) と同一の規則。
pub fn from_oxc_string(value: &str, lone_surrogates: bool) -> JsString {
    if !lone_surrogates {
        return JsString::from_str(value);
    }

    let mut units = Vec::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{FFFD}' {
            // 4文字先までを先読みし、16進数4桁なら孤立サロゲートの印として消費する。
            let mut hex = String::with_capacity(4);
            let mut lookahead = chars.clone();
            for _ in 0..4 {
                match lookahead.next() {
                    Some(c) if c.is_ascii_hexdigit() => hex.push(c),
                    _ => break,
                }
            }
            if hex.len() == 4 {
                for _ in 0..4 {
                    chars.next();
                }
                // oxc の符号化は 16bit のコードユニットなので u16 に収まる。
                let unit = u16::from_str_radix(&hex, 16).unwrap_or(0xFFFD);
                units.push(unit);
                continue;
            }
        }
        let mut buf = [0u16; 2];
        units.extend(ch.encode_utf16(&mut buf).iter().copied());
    }
    JsString::from_units(units)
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

    #[test]
    fn decode_oxc_lone_surrogate_marker() {
        // oxc の `"\uD800"` は U+FFFD + "d800" として保持される。
        let s = from_oxc_string("\u{FFFD}d800", true);
        assert_eq!(s.units(), &[0xD800]);

        let s = from_oxc_string("\u{FFFD}d800A\u{FFFD}dc00", true);
        assert_eq!(s.units(), &[0xD800, 0x0041, 0xDC00]);

        let s = from_oxc_string("\u{FFFD}d83d\u{FFFD}de00", true);
        assert_eq!(s.units(), &[0xD83D, 0xDE00]);
    }

    #[test]
    fn decode_oxc_escaped_replacement_char() {
        // 実在の U+FFFD は U+FFFD + "fffd" と符号化されるため 1 文字へ戻る。
        let s = from_oxc_string("\u{FFFD}fffd\u{FFFD}d800", true);
        assert_eq!(s.units(), &[0xFFFD, 0xD800]);
    }

    #[test]
    fn decode_oxc_without_flag_is_lossless_utf16() {
        let s = from_oxc_string("😀A", false);
        assert_eq!(s.units(), &[0xD83D, 0xDE00, 0x0041]);
    }
}
