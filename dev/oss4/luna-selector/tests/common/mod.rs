//! Shared fixture builder for the integration tests.
//!
//! The document stack:
//!
//! ```text
//! html
//!  └ body
//!     ├ h1#title                     text: "Hello"
//!     ├ div.list#box[data-count=2]
//!     │   ├ p.first                  text: "one "
//!     │   │   └ span                 text: "two"
//!     │   └ p.second[title="a b"]    text: "three"
//!     ├ ul
//!     │   └ li.item[role=option]
//!     │       └ a[href="https://example.com/x"]   text: "link"
//!     └ section
//!         └ p.deep                   text: "deep text"
//! ```

#![allow(dead_code)]

use luna_selector::dom::{Document, NodeId};

/// A handle for every element of interest in the fixture document.
pub struct Sample {
    pub doc: Document,
    pub html: NodeId,
    pub body: NodeId,
    pub title: NodeId,
    pub box_: NodeId,
    pub p_first: NodeId,
    pub span: NodeId,
    pub p_second: NodeId,
    pub ul: NodeId,
    pub li: NodeId,
    pub a: NodeId,
    pub section: NodeId,
    pub p_deep: NodeId,
}

/// Builds the fixture document shown above.
pub fn sample() -> Sample {
    let mut doc = Document::new();
    let html = doc.element(None, "html", &[]).unwrap();
    let body = doc.element(Some(html), "body", &[]).unwrap();

    let title = doc.element(Some(body), "h1", &[("id", "title")]).unwrap();
    doc.text_node(title, "Hello").unwrap();

    let box_ = doc
        .element(Some(body), "div", &[("class", "list"), ("id", "box"), ("data-count", "2")])
        .unwrap();

    let p_first = doc
        .element(Some(box_), "p", &[("class", "first")])
        .unwrap();
    doc.text_node(p_first, "one ").unwrap();
    let span = doc.element(Some(p_first), "span", &[]).unwrap();
    doc.text_node(span, "two").unwrap();

    let p_second = doc
        .element(Some(box_), "p", &[("class", "second"), ("title", "a b")])
        .unwrap();
    doc.text_node(p_second, "three").unwrap();

    let ul = doc.element(Some(body), "ul", &[]).unwrap();
    let li = doc
        .element(Some(ul), "li", &[("class", "item"), ("role", "option")])
        .unwrap();
    let a = doc
        .element(
            Some(li),
            "a",
            &[("href", "https://example.com/x"), ("target", "_blank")],
        )
        .unwrap();
    doc.text_node(a, "link").unwrap();

    let section = doc.element(Some(body), "section", &[]).unwrap();
    let p_deep = doc.element(Some(section), "p", &[("class", "deep")]).unwrap();
    doc.text_node(p_deep, "deep text").unwrap();

    Sample {
        doc,
        html,
        body,
        title,
        box_: box_,
        p_first,
        span,
        p_second,
        ul,
        li,
        a,
        section,
        p_deep,
    }
}

/// Maps node ids to `tag#id.class` labels so assertions stay readable.
pub fn labels(doc: &Document, ids: &[NodeId]) -> Vec<String> {
    ids.iter()
        .map(|id| {
            let element = doc.element_at(*id).expect("id is not an element");
            let mut label = element.tag.clone();
            if let Some(id_attr) = element.id() {
                label.push('#');
                label.push_str(id_attr);
            }
            if let Some(classes) = element.attr("class") {
                label.push('.');
                label.push_str(classes);
            }
            label
        })
        .collect()
}

/// Document order of the fixture as a `Vec<String>` of labels.
pub fn document_order_labels(sample: &Sample) -> Vec<String> {
    labels(&sample.doc, &sample.doc.elements_in_document_order())
}
