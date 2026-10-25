//! `luna-selector` - a clean-room Rust subset of the Playwright selector engine.
//!
//! The crate resolves a selector string against an in-memory DOM:
//!
//! ```text
//! selector string --parse--> SelectorPart[] --query--> [NodeId] --match--> bool
//! ```
//!
//! Supported syntax:
//!
//! * tag names (`div`), `*`, `#id`, `.class`, `[attr]`, `[attr=value]`
//!   (with `^=`, `$=`, `*=`, `~=` variants, quoted or bare values)
//! * descendant (space) and direct child (`>`) combinators, plus `,` lists
//! * compound selectors such as `div.foo[data-x=1]`
//! * the `css=` engine prefix and the `text=` engine (see below)
//!
//! ```text
//! text=Hello        -> innermost elements whose text *contains* "Hello"
//! text="Hello"      -> innermost elements whose text *equals* "Hello"
//! ```
//!
//! Text is compared after white-space normalisation (trim + collapse).
//!
//! The semantics were derived from the design analysis in
//! `projects/software/oss4/reports/01-playwright-analysis.md` (section 6 and 15.1). This is
//! an independent implementation: none of the reference source code was read,
//! cloned or copied. See `README.md` for the scope and known limitations.

pub mod dom;
pub mod engine;
pub mod parser;

pub use dom::{Document, DomError, Element, Node, NodeData, NodeId, NodeType};
pub use engine::{matches, matches_compound, matches_complex, query, query_parsed, text_matches};
pub use parser::{
    parse_css, parse_selector, parse_text_engine, AttrOp, Combinator, ComplexSelector, Compound,
    Condition, ParsedSelector, SelectorError, SelectorPart,
};

/// Resolves a selector against a document and returns the matched node ids in
/// document order.
pub use engine::query as query_all;

/// Convenience wrapper around [`engine::matches`].
pub use engine::matches as matches_node;

/// Resolves a selector and returns clones of the matched nodes, in document
/// order.
pub fn query_nodes(doc: &Document, selector: &str) -> Result<Vec<Node>, SelectorError> {
    let ids = query(doc, selector)?;
    Ok(ids
        .into_iter()
        .filter_map(|id| doc.get(id).cloned())
        .collect())
}
