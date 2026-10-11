//! Normal cases for the `text=` engine: substring, exact, white-space
//! normalisation, case handling and innermost-element selection.

mod common;

use common::{labels, sample};
use luna_selector::query;

fn ids(s: &common::Sample, selector: &str) -> Vec<luna_selector::NodeId> {
    query(&s.doc, selector).unwrap_or_else(|error| panic!("{}: {}", selector, error))
}

#[test]
fn bare_text_is_a_case_insensitive_substring_match() {
    let s = sample();
    assert_eq!(labels(&s.doc, &ids(&s, "text=Hello")), vec!["h1#title"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text=hello")), vec!["h1#title"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text=HELLO")), vec!["h1#title"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text=ell")), vec!["h1#title"]);
}

#[test]
fn quoted_text_is_a_case_sensitive_exact_match() {
    let s = sample();
    assert_eq!(labels(&s.doc, &ids(&s, "text=\"Hello\"")), vec!["h1#title"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text='Hello'")), vec!["h1#title"]);
    // Not a substring match any more.
    assert!(ids(&s, "text=\"ell\"").is_empty());
    // And case sensitive.
    assert!(ids(&s, "text=\"hello\"").is_empty());
}

#[test]
fn text_matches_use_normalized_subtree_text() {
    let s = sample();
    // p.first contains "one " + "two" === "one two" after normalisation.
    assert_eq!(labels(&s.doc, &ids(&s, "text=\"one two\"")), vec!["p.first"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text=one two")), vec!["p.first"]);
    // Extra / inner white space in the selector value is normalised too.
    assert_eq!(labels(&s.doc, &ids(&s, "text=one  two")), vec!["p.first"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text=\" one two \"")), vec!["p.first"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text=\"one  two\"")), vec!["p.first"]);
    // The innermost <span> carries the exact "two".
    assert_eq!(labels(&s.doc, &ids(&s, "text=two")), vec!["span"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text=\"two\"")), vec!["span"]);
}

#[test]
fn only_innermost_matches_are_returned() {
    let s = sample();
    // Every ancestor of <span> also contains "two"; they must be filtered out.
    let ancestors = [s.p_first, s.box_, s.body, s.html];
    let hits = ids(&s, "text=two");
    for ancestor in ancestors {
        assert!(!hits.contains(&ancestor), "ancestor should be filtered out");
    }
    assert_eq!(hits, vec![s.span]);

    // Same for a value that lives directly on p.first.
    let hits = ids(&s, "text=one ");
    assert_eq!(hits, vec![s.p_first]);
}

#[test]
fn text_selector_ignores_elements_without_text() {
    let s = sample();
    assert!(ids(&s, "text=ul").is_empty());
    assert_eq!(labels(&s.doc, &ids(&s, "text=link")), vec!["a"]);
    assert_eq!(labels(&s.doc, &ids(&s, "text=deep text")), vec!["p.deep"]);
}

#[test]
fn text_values_may_contain_punctuation() {
    let s = sample();
    // A comma belongs to the value, not to a selector list.
    assert_eq!(query(&s.doc, "text=one, two").unwrap(), Vec::new());
    // A stray leading quote starts a quoted value that is never closed.
    assert!(query(&s.doc, "text='link").is_err());
    // An empty quoted value is rejected rather than matching everything.
    assert!(query(&s.doc, "text=\"\"").is_err());
}

#[test]
fn matching_a_single_node_with_text() {
    let s = sample();
    assert!(luna_selector::matches(&s.doc, "text=Hello", s.title).unwrap());
    assert!(luna_selector::matches(&s.doc, "text=\"Hello\"", s.title).unwrap());
    assert!(!luna_selector::matches(&s.doc, "text=\"hello\"", s.title).unwrap());
    // A wrapper that only matches through a descendant is not a match.
    assert!(!luna_selector::matches(&s.doc, "text=two", s.p_first).unwrap());
    assert!(!luna_selector::matches(&s.doc, "text=whatever", s.body).unwrap());
}
