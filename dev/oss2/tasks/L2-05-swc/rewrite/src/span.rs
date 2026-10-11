//! Source positions and spans.
//!
//! A [`Pos`] is a byte offset plus a 1-based line number and a 1-based
//! **character** column (columns count Unicode scalar values, not bytes and
//! not UTF-16 code units). A [`Span`] is a half-open `start..end` pair of
//! [`Pos`] whose byte offsets address the original source string.

use std::fmt;

/// A source position: byte offset + 1-based line + 1-based character column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos {
    pub byte: usize,
    pub line: u32,
    pub col: u32,
}

impl Pos {
    pub const fn new(byte: usize, line: u32, col: u32) -> Self {
        Pos { byte, line, col }
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// A half-open span `[start, end)` over the original source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: Pos,
    pub end: Pos,
}

impl Span {
    pub const fn new(start: Pos, end: Pos) -> Self {
        Span { start, end }
    }

    /// The source text covered by this span.
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        // Spans only ever cut at token boundaries produced by the lexer, so
        // these offsets are guaranteed to sit on `char` boundaries. Be
        // defensive anyway: a panic in a compiler is never acceptable.
        let lo = clamp_boundary(src, self.start.byte);
        let hi = clamp_boundary(src, self.end.byte);
        src.get(lo..hi).unwrap_or("")
    }

    pub fn len(&self) -> usize {
        self.end.byte.saturating_sub(self.start.byte)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn clamp_boundary(src: &str, byte: usize) -> usize {
    if byte >= src.len() {
        return src.len();
    }
    let mut b = byte;
    while !src.is_char_boundary(b) {
        b += 1;
    }
    b
}

/// Byte-offset → [`Pos`] index over one source string.
///
/// Line/column computation lives here (rather than ad hoc in the lexer) so
/// that every span in the crate carries consistent positions.
#[derive(Clone, Copy, Debug)]
pub struct LineIndex<'a> {
    src: &'a str,
}

impl<'a> LineIndex<'a> {
    pub fn new(src: &'a str) -> Self {
        LineIndex { src }
    }

    /// 1-based line number of `byte`; `None` when out of range.
    pub fn line_of(&self, byte: usize) -> Option<u32> {
        if byte > self.src.len() {
            return None;
        }
        let mut line = 1u32;
        for (off, ch) in self.src.char_indices() {
            if off >= byte {
                break;
            }
            if ch == '\n' {
                line += 1;
            }
        }
        Some(line)
    }

    /// Position of `byte`.
    pub fn pos(&self, byte: usize) -> Pos {
        let byte = byte.min(self.src.len());
        let mut line = 1u32;
        let mut line_start = 0usize;
        for (off, ch) in self.src.char_indices() {
            if off >= byte {
                break;
            }
            if ch == '\n' {
                line += 1;
                line_start = off + ch.len_utf8();
            }
        }
        let col = self.src[line_start..byte].chars().count() as u32 + 1;
        Pos { byte, line, col }
    }

    /// The 1-based line `n` of the source (without its terminator).
    pub fn line_text(&self, n: u32) -> &'a str {
        self.src
            .split('\n')
            .nth((n as usize).saturating_sub(1))
            .unwrap_or("")
            .trim_end_matches('\r')
    }
}
