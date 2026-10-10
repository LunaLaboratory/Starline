//! A small, dependency-free regular-expression engine used by the lexer.
//!
//! Supported syntax (a pragmatic subset sufficient for token regexes):
//!
//! - literals, `.` (any single byte), escaped metacharacters
//! - character classes `[...]`, `[^...]`, ranges `a-z`, and shorthands
//!   `\d \D \w \W \s \S`, plus `\xHH`
//! - grouping `( ... )`, alternation `|`, and postfix `*`, `+`, `?`
//! - anchors `^` (start of input) and `$` (end of input)
//!
//! Matching is done by Thompson NFA simulation that records the **longest**
//! match starting at a given byte offset (POSIX leftmost-longest), which is
//! what a lexer wants. There is no backtracking, so matching is linear in the
//! input length for a fixed pattern.
//!
//! The engine operates on bytes, not `char`s. That keeps byte offsets and node
//! spans exact and still handles UTF-8 inside character classes such as
//! `"[^"]*"` (every UTF-8 byte other than `"`).

use std::fmt;
use std::rc::Rc;

/// A regex-compilation error with a byte offset into the pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegexError {
    pub msg: String,
    pub pos: usize,
}

impl fmt::Display for RegexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "regex error at byte {}: {}", self.pos, self.msg)
    }
}

impl std::error::Error for RegexError {}

type PResult<T> = Result<T, RegexError>;

// ---------------------------------------------------------------------------
// AST
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Ast {
    Empty,
    Byte(u8),
    Any,
    Class(Rc<ClassSet>),
    AssertStart,
    AssertEnd,
    Concat(Vec<Ast>),
    Alt(Vec<Ast>),
    /// A parenthesised group. Transparent once compiled; it exists so that
    /// postfix operators (`*`, `+`, `?`) applied to a group wrap the whole
    /// group rather than just its last atom.
    Group(Box<Ast>),
    Star(Box<Ast>),
    Plus(Box<Ast>),
    Quest(Box<Ast>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pred {
    Digit,
    NotDigit,
    Word,
    NotWord,
    Space,
    NotSpace,
}

impl Pred {
    fn matches(self, b: u8) -> bool {
        match self {
            Pred::Digit => b.is_ascii_digit(),
            Pred::NotDigit => !b.is_ascii_digit(),
            Pred::Word => b.is_ascii_alphanumeric() || b == b'_',
            Pred::NotWord => !(b.is_ascii_alphanumeric() || b == b'_'),
            Pred::Space => b.is_ascii_whitespace(),
            Pred::NotSpace => !b.is_ascii_whitespace(),
        }
    }
}

#[derive(Debug, Clone)]
struct ClassSet {
    negated: bool,
    ranges: Vec<(u8, u8)>,
    preds: Vec<Pred>,
}

impl ClassSet {
    fn matches(&self, b: u8) -> bool {
        let mut hit = self.ranges.iter().any(|&(lo, hi)| b >= lo && b <= hi);
        if self.preds.iter().any(|p| p.matches(b)) {
            hit = true;
        }
        if self.negated {
            !hit
        } else {
            hit
        }
    }
}

// ---------------------------------------------------------------------------
// NFA program
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Inst {
    Byte(u8),
    Any,
    Class(Rc<ClassSet>),
    Split(usize, usize),
    Jump(usize),
    Match,
    AssertStart,
    AssertEnd,
}

/// A compiled regular expression.
#[derive(Clone, Debug)]
pub struct Regex {
    prog: Vec<Inst>,
}

impl Regex {
    /// Compile a pattern. Returns the compiled regex or a positional error.
    pub fn compile(pattern: &str) -> PResult<Regex> {
        let bytes = pattern.as_bytes();
        let mut parser = PatternParser {
            bytes,
            pos: 0,
        };
        let ast = parser.parse_alt()?;
        if parser.pos != bytes.len() {
            return Err(parser.err("unexpected trailing characters in pattern"));
        }
        let mut c = Compiler { prog: Vec::new() };
        c.compile(&ast);
        c.prog.push(Inst::Match);
        Ok(Regex { prog: c.prog })
    }

    /// Length in bytes of the **longest** match that starts exactly at
    /// `input[start]`. Returns `None` if nothing matches there.
    pub fn longest_match(&self, input: &[u8], start: usize) -> Option<usize> {
        if start > input.len() || self.prog.is_empty() {
            return None;
        }

        // Dense-set based NFA simulation. `gen`/`stamp` implement a fast
        // "already on this step's list" test without clearing arrays each step.
        let n = self.prog.len();
        let mut gen = vec![0u32; n];
        let mut stamp: u32 = 0;
        let mut clist: Vec<usize> = Vec::with_capacity(n);
        let mut nlist: Vec<usize> = Vec::with_capacity(n);
        let mut matched: Option<usize> = None;

        let mut sp = start;

        stamp += 1;
        self.addthread(&mut clist, &mut gen, stamp, 0, input, sp, &mut matched);

        loop {
            if clist.is_empty() {
                break;
            }
            if sp == input.len() {
                break;
            }
            let c = input[sp];
            nlist.clear();
            stamp += 1;
            // We must snapshot clist because addthread mutates nlist with a
            // different stamp; take the pcs by cloning the small vector.
            let cur = clist.clone();
            for &pc in &cur {
                match &self.prog[pc] {
                    Inst::Byte(b) => {
                        if c == *b {
                            self.addthread(&mut nlist, &mut gen, stamp, pc + 1, input, sp + 1, &mut matched);
                        }
                    }
                    Inst::Any => {
                        self.addthread(&mut nlist, &mut gen, stamp, pc + 1, input, sp + 1, &mut matched);
                    }
                    Inst::Class(cs) => {
                        if cs.matches(c) {
                            self.addthread(&mut nlist, &mut gen, stamp, pc + 1, input, sp + 1, &mut matched);
                        }
                    }
                    // Non-consuming instructions never survive in the list.
                    _ => {}
                }
            }
            std::mem::swap(&mut clist, &mut nlist);
            sp += 1;
        }

        // A zero-width match (matched == start) is reported as Some(start);
        // callers decide whether to treat it as "no match".
        matched
    }

    /// Epsilon-closure worker. Descends through `Split`/`Jump`/assertions,
    /// records matches (updating `matched` to the longest end offset) and
    /// collects consuming instructions into `list`.
    fn addthread(
        &self,
        list: &mut Vec<usize>,
        gen: &mut [u32],
        stamp: u32,
        pc: usize,
        input: &[u8],
        pos: usize,
        matched: &mut Option<usize>,
    ) {
        if gen[pc] == stamp {
            return;
        }
        gen[pc] = stamp;
        match &self.prog[pc] {
            Inst::Jump(x) => self.addthread(list, gen, stamp, *x, input, pos, matched),
            Inst::Split(x, y) => {
                self.addthread(list, gen, stamp, *x, input, pos, matched);
                self.addthread(list, gen, stamp, *y, input, pos, matched);
            }
            Inst::AssertStart => {
                if pos == 0 {
                    self.addthread(list, gen, stamp, pc + 1, input, pos, matched);
                }
            }
            Inst::AssertEnd => {
                if pos == input.len() {
                    self.addthread(list, gen, stamp, pc + 1, input, pos, matched);
                }
            }
            Inst::Match => {
                // Record the longest end position seen; a longer match may yet
                // be produced by sibling threads, so we keep simulating.
                match *matched {
                    None => *matched = Some(pos),
                    Some(m) if pos > m => *matched = Some(pos),
                    _ => {}
                }
            }
            // Byte/Any/Class are consuming: keep this thread on the list.
            Inst::Byte(_) | Inst::Any | Inst::Class(_) => list.push(pc),
        }
    }
}

// ---------------------------------------------------------------------------
// Thompson compiler
// ---------------------------------------------------------------------------

struct Compiler {
    prog: Vec<Inst>,
}

impl Compiler {
    fn compile(&mut self, ast: &Ast) {
        match ast {
            Ast::Empty => {}
            Ast::Byte(b) => self.prog.push(Inst::Byte(*b)),
            Ast::Any => self.prog.push(Inst::Any),
            Ast::Class(cs) => self.prog.push(Inst::Class(cs.clone())),
            Ast::AssertStart => self.prog.push(Inst::AssertStart),
            Ast::AssertEnd => self.prog.push(Inst::AssertEnd),
            Ast::Concat(parts) => {
                for p in parts {
                    self.compile(p);
                }
            }
            Ast::Group(inner) => self.compile(inner),
            Ast::Alt(alts) => self.compile_alt(alts),
            Ast::Star(inner) => {
                let l0 = self.prog.len();
                self.prog.push(Inst::Split(0, 0)); // patched below
                let l1 = self.prog.len();
                self.compile(inner);
                self.prog.push(Inst::Jump(l0));
                let end = self.prog.len();
                self.prog[l0] = Inst::Split(l1, end);
            }
            Ast::Plus(inner) => {
                let l0 = self.prog.len();
                self.compile(inner);
                self.prog.push(Inst::Split(l0, 0));
                let end = self.prog.len();
                let last = self.prog.len() - 1;
                self.prog[last] = Inst::Split(l0, end);
            }
            Ast::Quest(inner) => {
                let split = self.prog.len();
                self.prog.push(Inst::Split(0, 0));
                let l1 = self.prog.len();
                self.compile(inner);
                let end = self.prog.len();
                self.prog[split] = Inst::Split(l1, end);
            }
        }
    }

    fn compile_alt(&mut self, alts: &[Ast]) {
        if alts.len() == 1 {
            self.compile(&alts[0]);
            return;
        }
        let split = self.prog.len();
        self.prog.push(Inst::Split(0, 0)); // patched below
        let l1 = self.prog.len();
        self.compile(&alts[0]);
        let j = self.prog.len();
        self.prog.push(Inst::Jump(0)); // patched below
        let l2 = self.prog.len();
        self.compile_alt(&alts[1..]);
        let end = self.prog.len();
        self.prog[split] = Inst::Split(l1, l2);
        self.prog[j] = Inst::Jump(end);
    }
}

// ---------------------------------------------------------------------------
// Pattern parser
// ---------------------------------------------------------------------------

struct PatternParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> PatternParser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
    fn bump(&mut self) -> Option<u8> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }
    fn err(&self, msg: &str) -> RegexError {
        RegexError {
            msg: msg.to_string(),
            pos: self.pos,
        }
    }

    // alt := concat ('|' concat)*
    fn parse_alt(&mut self) -> PResult<Ast> {
        let mut alts = vec![self.parse_concat()?];
        while self.peek() == Some(b'|') {
            self.pos += 1;
            alts.push(self.parse_concat()?);
        }
        if alts.len() == 1 {
            Ok(alts.pop().unwrap())
        } else {
            Ok(Ast::Alt(alts))
        }
    }

    // concat := repeat*   (stops at '|' or ')')
    fn parse_concat(&mut self) -> PResult<Ast> {
        let mut parts = Vec::new();
        loop {
            match self.peek() {
                None | Some(b'|') | Some(b')') => break,
                _ => parts.push(self.parse_repeat()?),
            }
        }
        if parts.is_empty() {
            Ok(Ast::Empty)
        } else if parts.len() == 1 {
            Ok(parts.pop().unwrap())
        } else {
            Ok(Ast::Concat(parts))
        }
    }

    // repeat := atom ('*' | '+' | '?')*
    fn parse_repeat(&mut self) -> PResult<Ast> {
        let mut atom = self.parse_atom()?;
        loop {
            match self.peek() {
                Some(b'*') => {
                    self.pos += 1;
                    atom = Ast::Star(Box::new(atom));
                }
                Some(b'+') => {
                    self.pos += 1;
                    atom = Ast::Plus(Box::new(atom));
                }
                Some(b'?') => {
                    self.pos += 1;
                    atom = Ast::Quest(Box::new(atom));
                }
                _ => break,
            }
        }
        Ok(atom)
    }

    fn parse_atom(&mut self) -> PResult<Ast> {
        match self.peek() {
            None => Err(self.err("unexpected end of pattern")),
            Some(b'(') => {
                self.pos += 1;
                let inner = self.parse_alt()?;
                if self.bump() != Some(b')') {
                    return Err(self.err("expected ')'"));
                }
                // Postfix operators wrap the (group); parse_repeat will apply
                // them after we return, so the group itself is transparent.
                let _ = inner;
                Ok(Ast::Group(Box::new(inner)))
            }
            Some(b'[') => self.parse_class(),
            Some(b'.') => {
                self.pos += 1;
                Ok(Ast::Any)
            }
            Some(b'^') => {
                self.pos += 1;
                Ok(Ast::AssertStart)
            }
            Some(b'$') => {
                self.pos += 1;
                Ok(Ast::AssertEnd)
            }
            Some(b'\\') => self.parse_escape_group(),
            Some(b'*') | Some(b'+') | Some(b'?') => Err(self.err("repetition with no preceding atom")),
            Some(b')') => Err(self.err("unbalanced ')'")),
            Some(b']') => Err(self.err("unmatched ']'")),
            Some(c) => {
                self.pos += 1;
                Ok(Ast::Byte(c))
            }
        }
    }

    // A `\`-escape that produces a whole-class shorthand (`\d`) or `\xHH`.
    fn parse_escape_group(&mut self) -> PResult<Ast> {
        // Peek after the backslash.
        self.pos += 1; // consume '\'
        let c = self.peek().ok_or_else(|| self.err("dangling escape"))?;
        match c {
            b'd' | b'D' | b'w' | b'W' | b's' | b'S' => {
                self.pos += 1;
                let pred = match c {
                    b'd' => Pred::Digit,
                    b'D' => Pred::NotDigit,
                    b'w' => Pred::Word,
                    b'W' => Pred::NotWord,
                    b's' => Pred::Space,
                    _ => Pred::NotSpace,
                };
                let cs = ClassSet {
                    negated: false,
                    ranges: Vec::new(),
                    preds: vec![pred],
                };
                Ok(Ast::Class(Rc::new(cs)))
            }
            _ => self.parse_escape_byte(),
        }
    }

    fn parse_escape_byte(&mut self) -> PResult<Ast> {
        let c = self.bump().ok_or_else(|| self.err("dangling escape"))?;
        let byte = match c {
            b'n' => b'\n',
            b't' => b'\t',
            b'r' => b'\r',
            b'0' => 0,
            b'x' => {
                let hi = self.hex_digit()?;
                let lo = self.hex_digit()?;
                hi * 16 + lo
            }
            // Any escaped punctuation matches that literal byte.
            other => other,
        };
        Ok(Ast::Byte(byte))
    }

    fn hex_digit(&mut self) -> PResult<u8> {
        let c = self.bump().ok_or_else(|| self.err("truncated \\x escape"))?;
        let d = (c as char)
            .to_digit(16)
            .ok_or_else(|| self.err("bad hex digit"))?;
        Ok(d as u8)
    }

    // class := '[' '^'? item+ ']'
    fn parse_class(&mut self) -> PResult<Ast> {
        self.pos += 1; // consume '['
        let mut negated = false;
        if self.peek() == Some(b'^') {
            negated = true;
            self.pos += 1;
        }
        let mut ranges: Vec<(u8, u8)> = Vec::new();
        let mut preds: Vec<Pred> = Vec::new();
        // A leading ']' is a literal in many flavours; support the common case
        // where the first char is not ']'.
        loop {
            match self.peek() {
                None => return Err(self.err("unterminated character class")),
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                Some(b'\\') => {
                    self.pos += 1; // backslash
                    let c = self.peek().ok_or_else(|| self.err("dangling escape in class"))?;
                    match c {
                        b'd' | b'D' | b'w' | b'W' | b's' | b'S' => {
                            self.pos += 1;
                            preds.push(match c {
                                b'd' => Pred::Digit,
                                b'D' => Pred::NotDigit,
                                b'w' => Pred::Word,
                                b'W' => Pred::NotWord,
                                b's' => Pred::Space,
                                _ => Pred::NotSpace,
                            });
                        }
                        b'x' => {
                            self.pos += 1;
                            let hi = self.hex_digit()?;
                            let lo = self.hex_digit()?;
                            let byte = hi * 16 + lo;
                            self.push_class_item(byte, &mut ranges);
                        }
                        b'n' => {
                            self.pos += 1;
                            self.push_class_item(b'\n', &mut ranges);
                        }
                        b't' => {
                            self.pos += 1;
                            self.push_class_item(b'\t', &mut ranges);
                        }
                        b'r' => {
                            self.pos += 1;
                            self.push_class_item(b'\r', &mut ranges);
                        }
                        other => {
                            self.pos += 1;
                            self.push_class_item(other, &mut ranges);
                        }
                    }
                }
                Some(lo) => {
                    self.pos += 1;
                    // Possible range: lo '-' hi
                    if self.peek() == Some(b'-') && self.bytes.get(self.pos + 1).map_or(false, |&x| x != b']') {
                        self.pos += 1; // '-'
                        let hi = self.parse_class_end()?;
                        if hi < lo {
                            return Err(self.err("invalid range in character class"));
                        }
                        ranges.push((lo, hi));
                    } else {
                        ranges.push((lo, lo));
                    }
                }
            }
        }
        Ok(Ast::Class(Rc::new(ClassSet {
            negated,
            ranges,
            preds,
        })))
    }

    fn push_class_item(&mut self, byte: u8, ranges: &mut Vec<(u8, u8)>) {
        // If the next two bytes are '-' and not ']', this byte is a range lo.
        if self.peek() == Some(b'-') && self.bytes.get(self.pos + 1).map_or(false, |&x| x != b']') {
            self.pos += 1; // '-'
            let hi = self.parse_class_end().expect("range end");
            if hi >= byte {
                ranges.push((byte, hi));
            }
        } else {
            ranges.push((byte, byte));
        }
    }

    fn parse_class_end(&mut self) -> PResult<u8> {
        match self.peek() {
            None => Err(self.err("unterminated character class")),
            Some(b'\\') => {
                self.pos += 1;
                let c = self.bump().ok_or_else(|| self.err("dangling escape"))?;
                Ok(match c {
                    b'n' => b'\n',
                    b't' => b'\t',
                    b'r' => b'\r',
                    b'x' => {
                        let hi = self.hex_digit()?;
                        let lo = self.hex_digit()?;
                        hi * 16 + lo
                    }
                    other => other,
                })
            }
            Some(c) => {
                self.pos += 1;
                Ok(c)
            }
        }
    }
}
