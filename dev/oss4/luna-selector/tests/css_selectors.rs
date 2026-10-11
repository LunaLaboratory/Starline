//! Normal cases for the CSS subset: tags, ids, classes, attributes,
//! combinators, compound selectors, lists and the `css=` engine prefix.

mod common;

use common::{labels, sample, Sample};
use luna_selector::dom::Document;
use luna_selector::{matches, query};

fn ids(sample: &Sample, selector: &str) -> Vec<luna_selector::NodeId> {
    query(&sample.doc, selector).unwrap_or_else(|error| panic!("{}: {}", selector, error))
}

#[test]
fn selects_by_tag_name() {
    let s = sample();
    assert_eq!(
        labels(&s.doc, &ids(&s, "p")),
        vec!["p.first", "p.second", "p.deep"]
    );
    assert_eq!(labels(&s.doc, &ids(&s, "h1")), vec!["h1#title"]);
    assert_eq!(labels(&s.doc, &ids(&s, "section")), vec!["section"]);
}

#[test]
fn tag_names_are_case_insensitive() {
    let s = sample();
    assert_eq!(ids(&s, "P"), ids(&s, "p"));
    assert_eq!(ids(&s, "DIV"), ids(&s, "div"));
}

#[test]
fn universal_selector_matches_every_element() {
    let s = sample();
    assert_eq!(ids(&s, "*"), s.doc.elements_in_document_order());
    assert_eq!(ids(&s, "*").len(), 12);
}

#[test]
fn selects_by_id() {
    let s = sample();
    assert_eq!(labels(&s.doc, &ids(&s, "#title")), vec!["h1#title"]);
    assert_eq!(labels(&s.doc, &ids(&s, "#box")), vec!["div#box.list"]);
    assert!(ids(&s, "#nope").is_empty());
}

#[test]
fn selects_by_class() {
    let s = sample();
    assert_eq!(labels(&s.doc, &ids(&s, ".first")), vec!["p.first"]);
    assert_eq!(labels(&s.doc, &ids(&s, ".second")), vec!["p.second"]);
    assert_eq!(labels(&s.doc, &ids(&s, ".deep")), vec!["p.deep"]);
    assert!(ids(&s, ".missing").is_empty());
}

#[test]
fn selects_by_attribute_presence_and_equality() {
    let s = sample();
    assert_eq!(labels(&s.doc, &ids(&s, "[data-count]")), vec!["div#box.list"]);
    assert_eq!(labels(&s.doc, &ids(&s, "[data-count=2]")), vec!["div#box.list"]);
    assert_eq!(
        labels(&s.doc, &ids(&s, "[data-count=\"2\"]")),
        vec!["div#box.list"]
    );
    assert_eq!(
        labels(&s.doc, &ids(&s, "[data-count='2']")),
        vec!["div#box.list"]
    );
    assert!(ids(&s, "[data-count]").len() == 1);
    assert!(ids(&s, "[data-count=3]").is_empty());
    assert!(ids(&s, "[title]").len() == 1);
    assert_eq!(
        labels(&s.doc, &ids(&s, "[href]")),
        vec!["a"]
    );
}

#[test]
fn supports_attribute_operator_subset() {
    let s = sample();
    // href="https://example.com/x"
    assert_eq!(ids(&s, "[href^=https]").len(), 1);
    assert_eq!(ids(&s, "[href^=\"https\"]").len(), 1);
    assert_eq!(ids(&s, "[href$='x']").len(), 1);
    assert_eq!(ids(&s, "[href$=y]").len(), 0);
    assert_eq!(ids(&s, "[href*=example]").len(), 1);
    assert_eq!(ids(&s, "[href*=\"example.com\"]").len(), 1);
    // class="list", "item": word match
    assert_eq!(labels(&s.doc, &ids(&s, "[class~=list]")), vec!["div#box.list"]);
    assert_eq!(ids(&s, "[class~=lis]").len(), 0);
    // title="a b"
    assert_eq!(ids(&s, "[title='a b']").len(), 1);
    assert_eq!(ids(&s, "[title~=b]").len(), 1);
    assert_eq!(ids(&s, "[title~=a]").len(), 1);
}

#[test]
fn descendant_combinator_skips_intermediate_levels() {
    let s = sample();
    // Every <p> is below body, but only two are below div.
    assert_eq!(ids(&s, "body p").len(), 3);
    assert_eq!(labels(&s.doc, &ids(&s, "div p")), vec!["p.first", "p.second"]);
    assert_eq!(labels(&s.doc, &ids(&s, "div span")), vec!["span"]);
    assert_eq!(labels(&s.doc, &ids(&s, "html section p")), vec!["p.deep"]);
    assert!(ids(&s, "section a").is_empty());
}

#[test]
fn child_combinator_requires_direct_parent() {
    let s = sample();
    assert_eq!(labels(&s.doc, &ids(&s, "body > section")), vec!["section"]);
    assert_eq!(labels(&s.doc, &ids(&s, "div > p")), vec!["p.first", "p.second"]);
    assert_eq!(labels(&s.doc, &ids(&s, "ul > li")), vec!["li.item"]);
    assert_eq!(labels(&s.doc, &ids(&s, "li > a")), vec!["a"]);
    assert_eq!(ids(&s, "section > p").len(), 1);
    // "body > p" has no direct <p> children, only descendants.
    assert!(ids(&s, "body > p").is_empty());
    assert!(ids(&s, "section a").is_empty());
}

#[test]
fn child_and_descendant_can_be_chained() {
    let s = sample();
    assert_eq!(labels(&s.doc, &ids(&s, "html > body > ul > li > a")), vec!["a"]);
    assert_eq!(
        labels(&s.doc, &ids(&s, "html > body ul li.item a")),
        vec!["a"]
    );
    assert_eq!(
        labels(&s.doc, &ids(&s, "body div > p.first span")),
        vec!["span"]
    );
}

#[test]
fn compound_selectors_combine_conditions() {
    let s = sample();
    assert_eq!(labels(&s.doc, &ids(&s, "div#box.list[data-count=2]")), vec!["div#box.list"]);
    assert_eq!(labels(&s.doc, &ids(&s, "p.first[class~=first]")), vec!["p.first"]);
    assert!(ids(&s, "p.first.second").is_empty());
    assert!(ids(&s, "p#first").is_empty());
    assert!(ids(&s, "span[id]").is_empty());
    // tag-less compound (the box carries class "list", not "first")
    assert_eq!(labels(&s.doc, &ids(&s, "#box.list")), vec!["div#box.list"]);
    assert!(ids(&s, "#box.first").is_empty());
    assert_eq!(ids(&s, "#box[data-count] > p").len(), 2);
}

#[test]
fn selector_lists_union_in_document_order() {
    let s = sample();
    assert_eq!(
        labels(&s.doc, &ids(&s, "p.first, p.second")),
        vec!["p.first", "p.second"]
    );
    // Union is re-ordered by document order, not by selector order.
    assert_eq!(
        labels(&s.doc, &ids(&s, "span, h1")),
        vec!["h1#title", "span"]
    );
    // Overlapping lists are de-duplicated.
    assert_eq!(ids(&s, "p, p.first"), ids(&s, "p"));
    assert_eq!(ids(&s, "div, [data-count]").len(), 1);
}

#[test]
fn css_engine_prefix_is_equivalent_to_plain_css() {
    let s = sample();
    assert_eq!(ids(&s, "css=div > p.second"), ids(&s, "div > p.second"));
    assert_eq!(ids(&s, "css=li a[href^=https]"), ids(&s, "li a[href^=https]"));
    assert_eq!(ids(&s, "css=*[title]"), ids(&s, "[title]"));
}

#[test]
fn results_are_in_document_order() {
    let s = sample();
    let order = s.doc.elements_in_document_order();
    for selector in ["p", "div p", "body > *", "*", "[class]", "h1, p, a"] {
        let hits = ids(&s, selector);
        let positions: Vec<usize> = hits.iter().map(|id| order.iter().position(|x| x == id).unwrap()).collect();
        let mut sorted = positions.clone();
        sorted.sort_unstable();
        assert_eq!(positions, sorted, "selector {} is not in document order", selector);
    }
}

#[test]
fn matches_node_reports_scope_correctly() {
    let s = sample();
    assert!(matches(&s.doc, "div p", s.p_first).unwrap());
    assert!(matches(&s.doc, "div > p.first", s.p_first).unwrap());
    assert!(!matches(&s.doc, "section p", s.p_first).unwrap());
    assert!(!matches(&s.doc, "body > p", s.p_first).unwrap());
    assert!(matches(&s.doc, "body p", s.p_deep).unwrap());
    assert!(!matches(&s.doc, "p", s.span).unwrap());
    assert!(matches(&s.doc, "span", s.span).unwrap());
    assert!(!matches(&s.doc, "*", 9999).unwrap());
}

#[test]
fn query_nodes_returns_node_clones() {
    let s = sample();
    let nodes = luna_selector::query_nodes(&s.doc, "#title").unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].element().unwrap().tag, "h1");
}

#[test]
fn empty_document_yields_no_results() {
    let doc = Document::new();
    assert!(query(&doc, "*").unwrap().is_empty());
    assert!(query(&doc, "div").unwrap().is_empty());
    assert!(query(&doc, "text=anything").unwrap().is_empty());
    assert!(doc.elements_in_document_order().is_empty());
    assert!(doc.text_of(0).is_none());
}

#[test]
fn multiple_roots_are_walked_in_insertion_order() {
    let mut doc = Document::new();
    let first = doc.element(None, "div", &[("class", "root")]).unwrap();
    let _first_child = doc.element(Some(first), "p", &[]).unwrap();
    let second = doc.element(None, "div", &[("class", "root")]).unwrap();
    let second_child = doc.element(Some(second), "p", &[]).unwrap();

    let hits = query(&doc, "p").unwrap();
    assert_eq!(hits, vec![_first_child, second_child]);
    assert_eq!(query(&doc, ".root").unwrap(), vec![first, second]);
    assert_eq!(query(&doc, "div > p").unwrap(), vec![_first_child, second_child]);
}
