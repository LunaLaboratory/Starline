//! Matching engine: turns a parsed selector into a list of node ids.
//!
//! The data flow mirrors the reference implementation's pipeline
//! (`parse -> query -> match`):
//!
//! 1. the selector string is parsed into parts ([`crate::parser`]),
//! 2. every candidate element of the document is walked **in document order**,
//! 3. each candidate is tested right-to-left against the compound chain,
//!    walking ancestors for the descendant combinator and the single parent
//!    for the child combinator,
//! 4. results are de-duplicated while preserving document order.
//!
//! `text=` handling additionally keeps only the innermost matching elements,
//! so `text=Hello` on `<div>Hello <b>Hello</b></div>` returns the `<b>` and
//! not its wrapper.

use crate::dom::{Document, NodeId};
use crate::parser::{
    parse_selector, AttrOp, ComplexSelector, Combinator, Condition, ParsedSelector, SelectorError,
    SelectorPart,
};

/// Resolves a selector against a whole document, in document order.
///
/// ```
/// use luna_selector::engine::query;
/// use luna_selector::dom::Document;
///
/// let mut doc = Document::new();
/// let html = doc.element(None, "html", &[]).unwrap();
/// let body = doc.element(Some(html), "body", &[]).unwrap();
/// let div = doc.element(Some(body), "div", &[("class", "a b")]).unwrap();
/// doc.text_node(div, "Hello").unwrap();
///
/// assert_eq!(query(&doc, "css=div.a").unwrap(), vec![div]);
/// assert_eq!(query(&doc, "text=ell").unwrap(), vec![div]);
/// assert_eq!(query(&doc, "text=\"Hello\"").unwrap(), vec![div]);
/// assert!(query(&doc, "p").unwrap().is_empty());
/// ```
pub fn query(doc: &Document, selector: &str) -> Result<Vec<NodeId>, SelectorError> {
    let parsed = parse_selector(selector)?;
    Ok(query_parsed(doc, &parsed))
}

/// Resolves an already parsed selector against a whole document.
///
/// Candidates are walked in document order on the *outer* loop and the parts
/// of the selector on the inner one, so a list such as `span, h1` is still
/// returned in document order (`h1` first) instead of selector order.
pub fn query_parsed(doc: &Document, parsed: &ParsedSelector) -> Vec<NodeId> {
    let mut out: Vec<NodeId> = Vec::new();
    for id in doc.elements_in_document_order() {
        for part in &parsed.parts {
            let hit = match part {
                SelectorPart::Css(complex) => matches_complex(doc, id, complex),
                SelectorPart::Text { exact, value } => {
                    text_matches(doc, id, *exact, value)
                        && !has_matching_descendant(doc, id, *exact, value)
                }
            };
            if hit {
                push_once(&mut out, id);
                break;
            }
        }
    }
    out
}

/// Tests whether a single node satisfies a selector.
///
/// `id` does not have to be an element; anything else returns `false` (unless
/// the selector list has no parts, which cannot happen).
///
/// ```
/// use luna_selector::engine::matches;
/// use luna_selector::dom::Document;
///
/// let mut doc = Document::new();
/// let html = doc.element(None, "html", &[]).unwrap();
/// let body = doc.element(Some(html), "body", &[]).unwrap();
///
/// assert!(matches(&doc, "html > body", body).unwrap());
/// assert!(!matches(&doc, "div", body).unwrap());
/// ```
pub fn matches(doc: &Document, selector: &str, id: NodeId) -> Result<bool, SelectorError> {
    let parsed = parse_selector(selector)?;
    Ok(matches_parsed(doc, &parsed, id))
}

/// Tests an already parsed selector against a single node.
pub fn matches_parsed(doc: &Document, parsed: &ParsedSelector, id: NodeId) -> bool {
    if doc.get(id).and_then(|node| node.element()).is_none() {
        return false;
    }
    parsed.parts.iter().any(|part| match part {
        SelectorPart::Css(complex) => matches_complex(doc, id, complex),
        SelectorPart::Text { exact, value } => {
            text_matches(doc, id, *exact, value) && !has_matching_descendant(doc, id, *exact, value)
        }
    })
}

/// Tests a complex selector (`div.foo > p`) against one element.
///
/// This is the core of the matcher and is deliberately kept free of any
/// document-wide state so it can be reused by [`matches`].
pub fn matches_complex(doc: &Document, id: NodeId, complex: &ComplexSelector) -> bool {
    if doc.get(id).and_then(|node| node.element()).is_none() {
        return false;
    }
    let last = complex.compounds.len() - 1;
    if !matches_compound(doc, id, &complex.compounds[last]) {
        return false;
    }
    matches_tail(doc, id, complex, last)
}

fn matches_tail(doc: &Document, id: NodeId, complex: &ComplexSelector, index: usize) -> bool {
    if index == 0 {
        return true;
    }
    match complex.combinators[index - 1] {
        Combinator::Child => match doc.parent_element(id) {
            Some(parent) => {
                matches_compound(doc, parent, &complex.compounds[index - 1])
                    && matches_tail(doc, parent, complex, index - 1)
            }
            None => false,
        },
        Combinator::Descendant => {
            let mut ancestor = doc.parent_element(id);
            while let Some(current) = ancestor {
                if matches_compound(doc, current, &complex.compounds[index - 1])
                    && matches_tail(doc, current, complex, index - 1)
                {
                    return true;
                }
                ancestor = doc.parent_element(current);
            }
            false
        }
    }
}

/// Tests a compound selector (`tag`, `#id`, `.class`, `[attr]`) against an
/// element node. Every condition must hold (logical AND).
pub fn matches_compound(doc: &Document, id: NodeId, compound: &crate::parser::Compound) -> bool {
    let element = match doc.element_at(id) {
        Some(element) => element,
        None => return false,
    };
    if let Some(tag) = &compound.tag {
        if !element.tag.eq_ignore_ascii_case(tag) {
            return false;
        }
    }
    compound.conditions.iter().all(|condition| match condition {
        Condition::Id(expected) => element.id() == Some(expected.as_str()),
        Condition::Class(expected) => element.has_class(expected),
        Condition::Attr { name, op, value } => match op {
            AttrOp::Exists => element.has_attr(name),
            AttrOp::Eq => element.attr(name) == Some(value.as_str()),
            AttrOp::StartsWith => element
                .attr(name)
                .map(|actual| actual.starts_with(value.as_str()))
                .unwrap_or(false),
            AttrOp::EndsWith => element
                .attr(name)
                .map(|actual| actual.ends_with(value.as_str()))
                .unwrap_or(false),
            AttrOp::Contains => element
                .attr(name)
                .map(|actual| actual.contains(value.as_str()))
                .unwrap_or(false),
            AttrOp::WordMatch => element
                .attr(name)
                .map(|actual| {
                    actual
                        .split_ascii_whitespace()
                        .any(|word| word == value.as_str())
                })
                .unwrap_or(false),
        },
    })
}

/// `text=` comparison against the normalised subtree text of `id`.
///
/// * unquoted (`text=Hello`) - case-insensitive **substring** match,
/// * quoted (`text="Hello"`) - case-sensitive **exact** match.
pub fn text_matches(doc: &Document, id: NodeId, exact: bool, value: &str) -> bool {
    if doc.element_at(id).is_none() {
        return false;
    }
    let text = doc.text_of(id).unwrap_or_default();
    if exact {
        text == value
    } else {
        text.to_lowercase().contains(&value.to_lowercase())
    }
}

fn has_matching_descendant(doc: &Document, id: NodeId, exact: bool, value: &str) -> bool {
    doc.descendants(id)
        .into_iter()
        .skip(1)
        .filter(|candidate| doc.element_at(*candidate).is_some())
        .any(|candidate| text_matches(doc, candidate, exact, value))
}

/// `text=` matching keeps only the innermost elements: an element whose
/// *descendant* also matches is treated as a wrapper and excluded (that is
/// what `has_matching_descendant` encodes above), so the value a user sees is
/// the smallest element holding the text - the one a real browser engine
/// would report as the best match.

fn push_once(out: &mut Vec<NodeId>, id: NodeId) {
    if !out.contains(&id) {
        out.push(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::Document;

    /// Parses a single-part CSS selector and returns its complex selector.
    fn complex(input: &str) -> ComplexSelector {
        let parsed = parse_selector(input).unwrap();
        match parsed.parts.into_iter().next().unwrap() {
            SelectorPart::Css(complex) => complex,
            part => panic!("expected a css part, got {:?}", part),
        }
    }

    fn sample() -> (Document, NodeId, NodeId, NodeId) {
        let mut doc = Document::new();
        let html = doc.element(None, "html", &[]).unwrap();
        let body = doc.element(Some(html), "body", &[]).unwrap();
        let p = doc
            .element(
                Some(body),
                "p",
                &[("class", "lead"), ("id", "first"), ("title", "a b")],
            )
            .unwrap();
        let _ = doc.text_node(p, "Hello ");
        let span = doc.element(Some(p), "span", &[]).unwrap();
        doc.text_node(span, "world").unwrap();
        (doc, html, body, p)
    }

    #[test]
    fn matches_tag_id_and_class() {
        let (doc, _html, _body, p) = sample();
        assert!(matches_complex(&doc, p, &complex("p")));
        assert!(matches_complex(&doc, p, &complex("#first.lead")));
        assert!(!matches_complex(&doc, p, &complex("#other")));
        assert!(matches_complex(&doc, p, &complex("[title~=b]")));
        assert!(!matches_complex(&doc, p, &complex("[title~=ab]")));
        assert!(matches_complex(&doc, p, &complex("[title^=a]")));
        assert!(matches_complex(&doc, p, &complex("[title*= b]")));
        assert!(matches_complex(&doc, p, &complex("[title$=b]")));
        assert!(matches_complex(&doc, p, &complex("[title]")));
        assert!(!matches_complex(&doc, p, &complex("[lang]")));
    }

    #[test]
    fn keeps_only_innermost_text_matches() {
        let (doc, _html, _body, p) = sample();
        let hits = query(&doc, "text=Hello world").unwrap();
        assert_eq!(hits, vec![p]);
        let hits = query(&doc, "text=world").unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(doc.element_at(hits[0]).unwrap().tag, "span");
    }
}
