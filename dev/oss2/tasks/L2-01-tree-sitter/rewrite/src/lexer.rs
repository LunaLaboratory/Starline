//! The lexer: turn source bytes into a stream of tokens.
//!
//! Each grammar terminal carries a regular expression. At every source position
//! the lexer tries every rule and picks the **longest** match; ties are broken in
//! favour of the earliest-declared rule (flex-style). Tokens listed in the
//! grammar's `extras` (e.g. whitespace, comments) are recognised but dropped from
//! the output stream.
//!
//! Spans are byte offsets, and the whole pipeline operates on `&[u8]`, which
//! keeps spans exact and still admits UTF-8 inside character classes such as
//! `"[^"]*"`.

use crate::grammar::Grammar;
use crate::regex::Regex;
use std::fmt;

/// A single rule: which terminal it produces and how to recognise it.
struct Rule {
    terminal: usize,
    re: Regex,
}

/// A recognised token: its terminal index and its byte span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub terminal: usize,
    pub span: crate::cst::Span,
}

/// A lexical error: a byte that no rule could consume.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexError {
    pub pos: usize,
    pub msg: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "lex error at byte {}: {}", self.pos, self.msg)
    }
}

impl std::error::Error for LexError {}

/// A compiled lexer bound to a grammar.
pub struct Lexer {
    grammar_name: String,
    terminal_names: Vec<String>,
    terminal_named: Vec<bool>,
    is_extra: Vec<bool>,
    rules: Vec<Rule>,
}

impl Lexer {
    /// Build a lexer from a grammar, compiling every terminal regex.
    pub fn new(grammar: &Grammar) -> Result<Lexer, LexError> {
        let mut rules = Vec::new();
        for (i, t) in grammar.terminals.iter().enumerate() {
            let re = Regex::compile(&t.regex).map_err(|e| LexError {
                pos: e.pos,
                msg: format!("token '{}': {}", t.name, e.msg),
            })?;
            rules.push(Rule {
                terminal: i,
                re,
            });
        }
        let mut is_extra = vec![false; grammar.terminals.len()];
        for &e in &grammar.extras {
            is_extra[e] = true;
        }
        Ok(Lexer {
            grammar_name: grammar.name.clone(),
            terminal_names: grammar.terminals.iter().map(|t| t.name.clone()).collect(),
            terminal_named: grammar.named_tokens.clone(),
            is_extra,
            rules,
        })
    }

    pub fn grammar_name(&self) -> &str {
        &self.grammar_name
    }
    pub fn terminal_name(&self, i: usize) -> &str {
        &self.terminal_names[i]
    }
    pub fn is_named_terminal(&self, i: usize) -> bool {
        self.terminal_named[i]
    }
    pub fn is_extra(&self, i: usize) -> bool {
        self.is_extra[i]
    }

    /// The longest token starting at `pos`. Returns `(end_byte, terminal_index)`
    /// or `None` if no rule matches. Ties are broken towards the earliest rule.
    /// The result may be an "extra" token (e.g. whitespace); callers skip it.
    pub fn next(&self, src: &[u8], pos: usize) -> Option<(usize, usize)> {
        let mut best: Option<(usize, usize)> = None; // (end, terminal)
        for rule in &self.rules {
            if let Some(end) = rule.re.longest_match(src, pos) {
                if end > pos {
                    match best {
                        None => best = Some((end, rule.terminal)),
                        Some((be, _)) if end > be => best = Some((end, rule.terminal)),
                        _ => {}
                    }
                }
            }
        }
        best
    }

    /// Tokenize `src`. `extras` are skipped. Returns an error at the first
    /// position no rule can match.
    pub fn tokenize(&self, src: &[u8]) -> Result<Vec<Token>, LexError> {
        let mut out = Vec::new();
        let mut pos = 0;
        while pos < src.len() {
            match self.next(src, pos) {
                None => {
                    return Err(LexError {
                        pos,
                        msg: format!("no token matches byte 0x{:02x}", src[pos]),
                    });
                }
                Some((end, terminal)) => {
                    if !self.is_extra[terminal] {
                        out.push(Token {
                            terminal,
                            span: crate::cst::Span::new(pos, end),
                        });
                    }
                    pos = end;
                }
            }
        }
        Ok(out)
    }

    /// The synthetic end-of-input token at `src.len()`.
    pub fn end_token(&self, src_len: usize) -> Token {
        Token {
            terminal: self.end_marker(),
            span: crate::cst::Span::new(src_len, src_len),
        }
    }

    /// Terminal index used to denote end-of-input in the parse table.
    pub fn end_marker(&self) -> usize {
        self.terminal_names.len()
    }
}
