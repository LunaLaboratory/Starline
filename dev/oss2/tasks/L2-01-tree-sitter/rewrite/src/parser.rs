//! The parse driver: an LR parser that builds a [`Node`] CST with byte spans,
//! performs simple panic-mode error recovery, and can reuse unchanged subtrees
//! from a previous parse (see [`crate::incremental`]).
//!
//! The parser is driven directly by the LALR(1) [`ParseTable`]. Reduce actions
//! pop `|rhs|` node fragments off the stack, concatenate them into a rule node,
//! and push it after the GOTO edge. On an unexpected token the parser enters a
//! bounded **panic-mode recovery**: it records the error, then skips input tokens
//! until the current stack state can shift again (or EOF), so that the remainder
//! of the input still parses. Skipped regions become `ERROR` nodes spliced back
//! into the tree afterwards by span containment.

use crate::cst::{Node, Span};
use crate::grammar::{Action, Grammar, ParseTable};
use crate::lexer::{Lexer, Token};
use std::collections::HashMap;
use std::rc::Rc;

/// A recovered syntax error with the byte span of the skipped/surprising region.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxError {
    pub span: Span,
    pub message: String,
}

/// Counters describing how a tree was produced.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParseStats {
    pub tokens: usize,
    pub nodes_built: usize,
    pub nodes_reused: usize,
    pub lex_errors: usize,
}

/// The result of a parse.
pub struct ParseOutput {
    pub root: Rc<Node>,
    pub errors: Vec<SyntaxError>,
    pub stats: ParseStats,
}

impl ParseOutput {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
    pub fn sexpr(&self) -> String {
        self.root.to_sexpr()
    }
}

/// A table-driven LR parser bound to a grammar (LALR(1) by default).
pub struct Parser<'g> {
    pub grammar: &'g Grammar,
    pub table: ParseTable,
}

impl<'g> Parser<'g> {
    /// Build a parser using the grammar's LALR(1) table.
    pub fn new(grammar: &'g Grammar) -> Parser<'g> {
        let table = grammar.lalr_table();
        Parser { grammar, table }
    }

    /// Build a parser from an explicit table (e.g. the SLR(1) table).
    pub fn with_table(grammar: &'g Grammar, table: ParseTable) -> Parser<'g> {
        Parser { grammar, table }
    }

    /// Parse source bytes with the given lexer.
    pub fn parse(&self, src: &[u8], lexer: &Lexer) -> ParseOutput {
        self.parse_with_reuse(src, lexer, None)
    }

    /// Parse a UTF-8 string.
    pub fn parse_str(&self, src: &str, lexer: &Lexer) -> ParseOutput {
        self.parse(src.as_bytes(), lexer)
    }

    /// Parse while optionally reusing nodes from a previous parse.
    pub fn parse_with_reuse(
        &self,
        src: &[u8],
        lexer: &Lexer,
        reuse: Option<&ReuseIndex>,
    ) -> ParseOutput {
        let (tokens, lex_errors) = lex_best_effort(lexer, src);
        let mut stats = ParseStats::default();
        stats.tokens = tokens.len();
        stats.lex_errors = lex_errors.len();

        let end_marker = lexer.end_marker();
        let nt = self.grammar.n_terminals();

        let mut toks: Vec<Token> = tokens;
        toks.push(Token {
            terminal: end_marker,
            span: Span::new(src.len(), src.len()),
        });

        let mut errors: Vec<SyntaxError> = lex_errors;
        let mut sink = ParseStats::default();

        let mut stack: Vec<Entry> = vec![Entry {
            state: self.table.start_state,
            frag: Vec::new(),
        }];
        let mut ip = 0usize;
        let mut accepted = false;

        while ip < toks.len() {
            let tok = toks[ip];
            let state = stack.last().unwrap().state;
            let col = tok.terminal.min(nt); // End token uses column `nt`
            let action = self.table.action[state][col];

            match action {
                Action::Shift(next) => {
                    let leaf = self.make_leaf(lexer, tok, reuse, &mut stats);
                    stack.push(Entry {
                        state: next,
                        frag: vec![leaf],
                    });
                    ip += 1;
                }
                Action::Reduce(prod) => {
                    let p = &self.grammar.productions[prod];
                    let n = p.rhs.len();
                    let mut children: Vec<Rc<Node>> = Vec::with_capacity(n);
                    for _ in 0..n {
                        let e = stack.pop().unwrap();
                        let mut frag = e.frag;
                        frag.extend(children);
                        children = frag;
                    }
                    let node = self.build_rule(prod, &children, toks.get(ip).copied(), reuse, &mut stats);
                    let goto_state = self.table.goto[stack.last().unwrap().state][p.lhs];
                    stack.push(Entry {
                        state: goto_state,
                        frag: vec![node],
                    });
                }
                Action::Accept => {
                    accepted = true;
                    break;
                }
                Action::Error => {
                    let first_span = tok.span;
                    let start_ip = ip;
                    let mut skipped_leaves: Vec<Rc<Node>> = Vec::new();

                    // Skip tokens this state cannot act on (never the End token).
                    while ip + 1 < toks.len() && toks[ip].terminal.min(nt) < nt {
                        let t = toks[ip];
                        if self.table.action[state][t.terminal] != Action::Error {
                            break;
                        }
                        skipped_leaves.push(self.make_leaf(lexer, t, None, &mut sink));
                        ip += 1;
                    }

                    let span = match (skipped_leaves.first(), skipped_leaves.last()) {
                        (Some(f), Some(l)) => f.span.cover(l.span),
                        _ => first_span,
                    };
                    errors.push(SyntaxError {
                        span,
                        message: "unexpected input".to_string(),
                    });

                    if ip == start_ip {
                        // Could not consume anything and cannot shift: stop.
                        break;
                    }
                    // Re-evaluate at the (possibly shiftable) current token.
                }
            }
        }

        // On a clean Accept the root is the start symbol's node. If we stopped
        // early (recovery dead-end), wrap the pending fragments into a partial
        // `document` node spanning the whole input so that error splicing can
        // attach ERROR nodes anywhere in the source.
        let start_name = self.grammar.nonterminal_name(self.grammar.start).to_string();
        let root = if accepted {
            stack
                .last()
                .and_then(|e| e.frag.first())
                .cloned()
                .unwrap_or_else(|| Node::rule(&start_name, Span::new(0, src.len()), Vec::new()))
        } else {
            let mut kids: Vec<Rc<Node>> = Vec::new();
            for e in &stack[1..] {
                kids.extend(e.frag.iter().cloned());
            }
            Node::rule(&start_name, Span::new(0, src.len()), kids)
        };

        // Splice recorded errors into the tree as ERROR nodes.
        let mut root = root;
        for err in &errors {
            root = splice_one(&root, err.span);
        }

        ParseOutput { root, errors, stats }
    }

    fn make_leaf(
        &self,
        lexer: &Lexer,
        tok: Token,
        reuse: Option<&ReuseIndex>,
        stats: &mut ParseStats,
    ) -> Rc<Node> {
        let name = lexer.terminal_name(tok.terminal);
        if let Some(idx) = reuse {
            if let Some(n) = idx.leaf(tok.terminal, tok.span) {
                stats.nodes_reused += 1;
                return n;
            }
        }
        stats.nodes_built += 1;
        if lexer.is_named_terminal(tok.terminal) {
            Node::terminal_named(name, tok.span)
        } else {
            Node::terminal_anon(name, tok.span)
        }
    }

    fn build_rule(
        &self,
        prod: usize,
        children: &[Rc<Node>],
        next_tok: Option<Token>,
        reuse: Option<&ReuseIndex>,
        stats: &mut ParseStats,
    ) -> Rc<Node> {
        let lhs = self.grammar.productions[prod].lhs;
        let span = if children.is_empty() {
            next_tok
                .map(|t| Span::new(t.span.start, t.span.start))
                .unwrap_or(Span::new(0, 0))
        } else {
            children.first().unwrap().span.cover(children.last().unwrap().span)
        };
        if let Some(idx) = reuse {
            if let Some(n) = idx.rule(lhs, span) {
                stats.nodes_reused += 1;
                return n;
            }
        }
        stats.nodes_built += 1;
        let name = self.grammar.nonterminal_name(lhs);
        Node::rule(name, span, children.to_vec())
    }
}

/// One parse-stack slot: the LR state and the node fragment it contributed.
struct Entry {
    state: usize,
    frag: Vec<Rc<Node>>,
}

/// A reuse index: maps node identities to previously built, still-valid nodes.
/// Used by [`crate::incremental`] to structurally share unchanged subtrees.
///
/// Rule nodes are keyed by `(lhs nonterminal index, start, end)` and leaves by
/// `(terminal index, start, end)`, both in the **new** (post-edit) coordinates.
#[derive(Default)]
pub struct ReuseIndex {
    rules: HashMap<(usize, usize, usize), Rc<Node>>, // (lhs, start, end)
    leaves: HashMap<(usize, usize, usize), Rc<Node>>, // (terminal, start, end)
}

impl ReuseIndex {
    pub fn new() -> ReuseIndex {
        ReuseIndex::default()
    }

    /// Index a single leaf by terminal and its (new) span.
    pub fn insert_leaf(&mut self, terminal: usize, span: Span, node: &Rc<Node>) {
        self.leaves
            .entry((terminal, span.start, span.end))
            .or_insert_with(|| node.clone());
    }

    /// Index a single rule node by LHS nonterminal and its (new) span.
    pub fn insert_rule(&mut self, lhs: usize, span: Span, node: &Rc<Node>) {
        self.rules
            .entry((lhs, span.start, span.end))
            .or_insert_with(|| node.clone());
    }

    pub fn leaf(&self, terminal: usize, span: Span) -> Option<Rc<Node>> {
        self.leaves.get(&(terminal, span.start, span.end)).cloned()
    }
    pub fn rule(&self, lhs: usize, span: Span) -> Option<Rc<Node>> {
        self.rules.get(&(lhs, span.start, span.end)).cloned()
    }
}

/// Tokenize best-effort: on a lexical error, record it and skip one byte so the
/// parser can still produce a (partial) tree for the rest of the input.
fn lex_best_effort(lexer: &Lexer, src: &[u8]) -> (Vec<Token>, Vec<SyntaxError>) {
    let mut tokens = Vec::new();
    let mut errors = Vec::new();
    let mut pos = 0;
    while pos < src.len() {
        match lexer.next(src, pos) {
            None => {
                errors.push(SyntaxError {
                    span: Span::new(pos, pos + 1),
                    message: "lexical error".to_string(),
                });
                pos += 1;
            }
            Some((end, terminal)) => {
                if !lexer.is_extra(terminal) {
                    tokens.push(Token {
                        terminal,
                        span: Span::new(pos, end),
                    });
                }
                pos = end;
            }
        }
    }
    (tokens, errors)
}

/// Splice a single error span into the tree as an `ERROR` node. Returns a new
/// tree (the spine is rebuilt; unchanged subtrees are shared via `Rc`).
fn splice_one(node: &Rc<Node>, errspan: Span) -> Rc<Node> {
    if !node.span.contains(errspan) {
        return node.clone();
    }
    if let Some(i) = node
        .children
        .iter()
        .position(|c| c.span.contains(errspan))
    {
        let mut kids = node.children.clone();
        kids[i] = splice_one(&kids[i], errspan);
        return rebuild(node, kids);
    }
    if node.children.is_empty() {
        // A leaf cannot meaningfully contain a gap; leave it untouched.
        return node.clone();
    }
    let mut kids = node.children.clone();
    let err_leaf = Node::error(errspan, Vec::new());
    let pos = kids
        .iter()
        .position(|c| c.span.start >= errspan.end)
        .unwrap_or(kids.len());
    kids.insert(pos, err_leaf);
    rebuild(node, kids)
}

fn rebuild(node: &Rc<Node>, children: Vec<Rc<Node>>) -> Rc<Node> {
    Rc::new(Node {
        kind: node.kind.clone(),
        span: node.span,
        named: node.named,
        children,
    })
}
