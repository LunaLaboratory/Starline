//! Concrete Syntax Tree (CST) node types.
//!
//! tsmini produces an **immutable**, byte-span-addressed tree. Leaves are
//! terminals (tokens); interior nodes are grammar rules; `ERROR` nodes are
//! synthesized by the error-recovery pass. Nodes are reference counted (`Rc`)
//! so that an incremental reparse can *structurally share* subtrees whose source
//! bytes did not change.
//!
//! This is a genuine concrete tree (every token appears), not an abstract one.
//! We mirror tree-sitter's named/anonymous distinction: grammar rules are always
//! "named", tokens like `STRING`/`NUMBER` are "named", and structural tokens like
//! `[` or `,` are "anonymous" leaves.

use std::fmt;
use std::rc::Rc;

/// A half-open byte range `[start, end)` into the source bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Span {
        Span { start, end }
    }
    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }
    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }
    /// Smallest span that covers both `self` and `other`.
    pub fn cover(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
    /// The source bytes this span covers (clamped to `src.len()`).
    pub fn text<'a>(&self, src: &'a [u8]) -> &'a [u8] {
        &src[self.start..self.end.min(src.len())]
    }
    /// Whether `self` fully contains `inner`.
    pub fn contains(&self, inner: Span) -> bool {
        self.start <= inner.start && inner.end <= self.end
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

/// The label of a CST node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// A grammar rule / nonterminal, e.g. `array`.
    Rule(String),
    /// A terminal token, e.g. `NUMBER` or `[`.
    Terminal(String),
    /// A synthesized error node wrapping skipped/unexpected tokens.
    Error,
}

impl NodeKind {
    pub fn name(&self) -> &str {
        match self {
            NodeKind::Rule(n) => n,
            NodeKind::Terminal(n) => n,
            NodeKind::Error => "ERROR",
        }
    }
}

/// A CST node. Leaves have no children.
#[derive(Clone, Debug)]
pub struct Node {
    pub kind: NodeKind,
    pub span: Span,
    /// `true` for grammar rules and "named" tokens; `false` for anonymous
    /// structural tokens (e.g. `[`, `,`).
    pub named: bool,
    pub children: Vec<Rc<Node>>,
}

impl Node {
    pub fn rule(name: impl Into<String>, span: Span, children: Vec<Rc<Node>>) -> Rc<Node> {
        Rc::new(Node {
            kind: NodeKind::Rule(name.into()),
            span,
            named: true,
            children,
        })
    }

    pub fn terminal_named(name: impl Into<String>, span: Span) -> Rc<Node> {
        Rc::new(Node {
            kind: NodeKind::Terminal(name.into()),
            span,
            named: true,
            children: Vec::new(),
        })
    }

    pub fn terminal_anon(name: impl Into<String>, span: Span) -> Rc<Node> {
        Rc::new(Node {
            kind: NodeKind::Terminal(name.into()),
            span,
            named: false,
            children: Vec::new(),
        })
    }

    pub fn error(span: Span, children: Vec<Rc<Node>>) -> Rc<Node> {
        Rc::new(Node {
            kind: NodeKind::Error,
            span,
            named: false,
            children,
        })
    }

    pub fn is_named(&self) -> bool {
        self.named
    }
    pub fn is_error(&self) -> bool {
        matches!(self.kind, NodeKind::Error)
    }
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
    pub fn name(&self) -> &str {
        self.kind.name()
    }

    /// The source bytes this node covers.
    pub fn text<'a>(&self, src: &'a [u8]) -> &'a [u8] {
        self.span.text(src)
    }

    /// Named children only (skips anonymous structural tokens).
    pub fn named_children(&self) -> impl Iterator<Item = &Rc<Node>> {
        self.children.iter().filter(|c| c.named)
    }

    /// First *named* child bearing the rule `name`.
    pub fn named_child<'a>(&'a self, name: &str) -> Option<&'a Rc<Node>> {
        self.children.iter().find(|c| c.named && c.name() == name)
    }

    /// Depth-first iterator over `self` and all descendants (pre-order).
    pub fn descend(&self) -> Descend<'_> {
        Descend { stack: vec![self] }
    }

    /// S-expression representation, e.g. `(array (value (NUMBER)) (value (NUMBER)))`.
    /// Used in tests and debugging.
    pub fn to_sexpr(&self) -> String {
        let mut s = String::new();
        self.write_sexpr(&mut s);
        s
    }

    fn write_sexpr(&self, s: &mut String) {
        if self.children.is_empty() {
            s.push_str(self.name());
            return;
        }
        s.push('(');
        s.push_str(self.name());
        for c in &self.children {
            s.push(' ');
            c.write_sexpr(s);
        }
        s.push(')');
    }
}

/// Pre-order DFS iterator over a subtree.
pub struct Descend<'a> {
    stack: Vec<&'a Node>,
}

impl<'a> Iterator for Descend<'a> {
    type Item = &'a Node;
    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        // Push children in reverse so the first child is visited first.
        for c in node.children.iter().rev() {
            self.stack.push(c.as_ref());
        }
        Some(node)
    }
}
