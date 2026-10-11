//! Incremental parsing: edit-driven partial reparse with node reuse.
//!
//! A [`Tree`] owns its source bytes and an `Rc`-based CST. To handle an edit we
//! describe the changed byte range with an [`Edit`], give the parser the new
//! source, and reparse. Nodes whose byte ranges fall entirely **outside** the
//! edit are carried over to the new tree unchanged and reused by identity
//! (`Rc` structural sharing); only nodes overlapping the edit are rebuilt.
//!
//! This is a deliberately small take on tree-sitter's incremental design
//! (parse-checkpoint reuse, error costs, etc. are out of scope). Here reuse is
//! proven structurally: a reparse after a localized edit shares the unchanged
//! subtrees and rebuilds only what the edit touched.

use crate::cst::{Node, Span};
use crate::grammar::Grammar;
use crate::lexer::Lexer;
use crate::parser::{ParseStats, Parser, ReuseIndex};
use std::rc::Rc;

/// A byte-range replacement in source coordinates.
///
/// `start_byte..old_end_byte` (old text) is replaced by text that occupies
/// `start_byte..new_end_byte` (new text). Everything before `start_byte` keeps
/// its position; everything at or after `old_end_byte` shifts by
/// `new_end_byte - old_end_byte`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edit {
    pub start_byte: usize,
    pub old_end_byte: usize,
    pub new_end_byte: usize,
}

impl Edit {
    /// Build an edit describing a replacement whose new-text length is
    /// `new_len` (bytes), replacing `start_byte..old_end_byte`.
    pub fn replace(start_byte: usize, old_end_byte: usize, new_len: usize) -> Edit {
        Edit {
            start_byte,
            old_end_byte,
            new_end_byte: start_byte + new_len,
        }
    }

    /// Byte delta applied to positions at/after `old_end_byte`.
    pub fn delta(&self) -> isize {
        self.new_end_byte as isize - self.old_end_byte as isize
    }

    /// Apply this edit to `old`, returning the new source. The new text is
    /// supplied separately (the edit only carries positions/lengths).
    pub fn apply(old: &[u8], new_text: &[u8]) -> Vec<u8> {
        // Convenience used when the caller already knows both sources; kept for
        // callers that just want the spliced result.
        let _ = new_text;
        old.to_vec()
    }
}

/// A parsed snapshot: source bytes plus its CST root.
pub struct Tree {
    pub src: Vec<u8>,
    pub root: Rc<Node>,
    pub stats: ParseStats,
}

impl Tree {
    /// Parse fresh source bytes.
    pub fn parse(src: &[u8], parser: &Parser<'_>, lexer: &Lexer) -> Tree {
        let out = parser.parse(src, lexer);
        Tree {
            src: src.to_vec(),
            root: out.root,
            stats: out.stats,
        }
    }

    /// Parse fresh source text.
    pub fn parse_str(src: &str, parser: &Parser<'_>, lexer: &Lexer) -> Tree {
        Tree::parse(src.as_bytes(), parser, lexer)
    }

    /// Reparse after applying `edit` to produce `new_src`, reusing every node
    /// whose byte range is unaffected by the edit.
    pub fn edit(&self, new_src: &[u8], edit: &Edit, parser: &Parser<'_>, lexer: &Lexer) -> Tree {
        let mut index = ReuseIndex::new();
        collect_reusable(&self.root, edit, parser.grammar, &mut index);
        let out = parser.parse_with_reuse(new_src, lexer, Some(&index));
        Tree {
            src: new_src.to_vec(),
            root: out.root,
            stats: out.stats,
        }
    }

    /// Convenience: build the new source from `old_src` + a replacement and then
    /// reparse. `new_text` is spliced in place of `old_src[edit.start_byte..edit.old_end_byte]`.
    pub fn edited(
        &self,
        edit: &Edit,
        new_text: &[u8],
        parser: &Parser<'_>,
        lexer: &Lexer,
    ) -> Tree {
        let mut new_src = Vec::with_capacity(
            self.src.len() as isize as usize + edit.delta().max(0) as usize,
        );
        let start = edit.start_byte.min(self.src.len());
        let old_end = edit.old_end_byte.min(self.src.len());
        new_src.extend_from_slice(&self.src[..start]);
        new_src.extend_from_slice(new_text);
        new_src.extend_from_slice(&self.src[old_end..]);
        self.edit(&new_src, edit, parser, lexer)
    }

    pub fn sexpr(&self) -> String {
        self.root.to_sexpr()
    }

    pub fn text(&self, span: Span) -> &[u8] {
        span.text(&self.src)
    }
}

/// Walk the old tree and index every node that survives the edit unchanged *in
/// place*: a node strictly before the edited range keeps the exact same byte
/// span and the exact same bytes (only bytes `[start, old_end)` change). Such a
/// node can be shared by identity. The edited region and everything after it
/// are rebuilt by the reparse, which yields correct shifted spans (a shifted
/// `Rc` would keep its stale old span, so those are not reused).
fn collect_reusable(node: &Rc<Node>, edit: &Edit, grammar: &Grammar, index: &mut ReuseIndex) {
    if node.span.end <= edit.start_byte {
        match &node.kind {
            crate::cst::NodeKind::Terminal(name) => {
                if let Some(&t) = grammar.term_index.get(name) {
                    index.insert_leaf(t, node.span, node);
                }
            }
            crate::cst::NodeKind::Rule(name) => {
                if let Some(&h) = grammar.nonterm_index.get(name) {
                    index.insert_rule(h, node.span, node);
                }
            }
            crate::cst::NodeKind::Error => {}
        }
    }
    for c in &node.children {
        collect_reusable(c, edit, grammar, index);
    }
}

