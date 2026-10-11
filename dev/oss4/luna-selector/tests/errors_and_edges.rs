//! Abnormal input and boundary conditions:
//! invalid selector syntax (must return `Err`), selectors that match nothing
//! (must return an empty list), and boundary shapes of the document.

mod common;

use common::sample;
use luna_selector::dom::{Document, DomError, NodeType};
use luna_selector::parser::{
    parse_selector, AttrOp, Combinator, Condition, SelectorError, SelectorPart,
};
use luna_selector::{query, query_nodes, text_matches};

#[test]
fn empty_or_blank_selector_is_an_error() {
    assert_eq!(parse_selector(""), Err(SelectorError::Empty));
    assert_eq!(parse_selector("   "), Err(SelectorError::Empty));
    assert_eq!(parse_selector("\t\n"), Err(SelectorError::Empty));
    assert!(parse_selector("css=").is_err());
    assert!(query(&sample().doc, "").is_err());
}

#[test]
fn broken_combinators_are_errors() {
    for input in [
        ">", "> div", "div >", "div > ", "div > > p", "div,", ",div", "div,,p", ",", "a > > b",
    ] {
        assert!(
            parse_selector(input).is_err(),
            "expected an error for {:?}",
            input
        );
    }
}

#[test]
fn unsupported_sibling_combinators_are_errors() {
    for input in ["div + p", "div ~ p", "ul li + li"] {
        let error = parse_selector(input).unwrap_err();
        assert!(matches!(error, SelectorError::Unsupported { .. }));
        assert!(format!("{}", error).contains("subset"));
    }
}

#[test]
fn broken_compounds_are_errors() {
    for input in [
        "#", ".", "[", "[attr", "[attr=", "[attr=]", "[attr~]", "div!", "!!", "div[", "div#",
        "div.", "[a=b",
    ] {
        assert!(
            parse_selector(input).is_err(),
            "expected an error for {:?}",
            input
        );
    }
}

#[test]
fn unterminated_quotes_are_errors() {
    for input in ["[attr=\"value]", "[attr='value]", "text=\"unterminated", "text='x", "text=\"\""] {
        let error = parse_selector(input).unwrap_err();
        assert!(
            matches!(
                error,
                SelectorError::UnterminatedString | SelectorError::EmptyTextValue
            ),
            "unexpected error for {:?}: {}",
            input,
            error
        );
    }
}

#[test]
fn unknown_engines_are_errors() {
    for input in ["xpath=//div", "id=foo", "role=button", "nth=0", "data-testid=foo", "_react=foo"] {
        let error = parse_selector(input).unwrap_err();
        assert!(
            matches!(&error, SelectorError::UnknownEngine { name } if name != "css" && name != "text"),
            "unexpected error for {:?}: {}",
            input,
            error
        );
    }
    // The unsupported engines must not accidentally match the supported ones.
    assert!(query(&sample().doc, "xpath=//p").is_err());
}

#[test]
fn trailing_garbage_is_an_error() {
    for input in ["p!", "p span!", "css=p!", "[a=b]!", "p, p!"] {
        assert!(
            parse_selector(input).is_err(),
            "expected an error for {:?}",
            input
        );
    }
}

#[test]
fn text_engine_without_value_is_an_error() {
    for input in ["text=", "text= ", "text=\"\"", "text=''"] {
        assert!(
            parse_selector(input).is_err(),
            "expected an error for {:?}",
            input
        );
    }
}

#[test]
fn errors_carry_a_position_or_a_reason() {
    let error = parse_selector("div > ").unwrap_err();
    assert!(format!("{}", error).starts_with("unexpected"));
    let error = parse_selector("xpath=//div").unwrap_err();
    assert!(format!("{}", error).contains("xpath"));
    let error = parse_selector("div ~ p").unwrap_err();
    assert!(format!("{}", error).contains('~'));
    // SelectorError implements std::error::Error.
    let _boxed: Box<dyn std::error::Error> = Box::new(error);
}

#[test]
fn non_matching_selectors_return_an_empty_list() {
    let s = sample();
    for selector in [
        "table", "div > table", "#missing", ".missing", "[data-missing]", "[data-count=999]",
        "[href^=\"ftp\"]", "[class~=\"nope\"]", "p span a", "body > p", "text=nothing here",
        "text=\"exact nope\"", "css=div > div > div",
    ] {
        assert!(
            query(&s.doc, selector).unwrap().is_empty(),
            "expected no match for {:?}",
            selector
        );
    }
    // But structurally similar selectors do match, so the misses are real.
    assert_eq!(query(&s.doc, "p span").unwrap().len(), 1);
    assert_eq!(query(&s.doc, "[data-count=2]").unwrap().len(), 1);
}

#[test]
fn nodes_can_be_matched_without_document_wide_context() {
    let s = sample();
    let parsed = parse_selector("div#box.list[data-count=2] > p.first span").unwrap();
    match &parsed.parts[0] {
        SelectorPart::Css(complex) => {
            assert_eq!(complex.compounds.len(), 3);
            assert_eq!(
                complex.combinators,
                vec![Combinator::Child, Combinator::Descendant]
            );
            assert!(luna_selector::matches_complex(&s.doc, s.span, complex));
            assert!(!luna_selector::matches_complex(&s.doc, s.p_second, complex));
        }
        other => panic!("unexpected part: {:?}", other),
    }
}

#[test]
fn attribute_conditions_expose_their_operators() {
    let parsed = parse_selector("[a][b=c][d^=e][f$=g][h*=i][j~=k]").unwrap();
    let complex = match &parsed.parts[0] {
        SelectorPart::Css(complex) => complex,
        other => panic!("unexpected part: {:?}", other),
    };
    let ops: Vec<AttrOp> = complex.compounds[0]
        .conditions
        .iter()
        .map(|condition| match condition {
            Condition::Attr { op, .. } => *op,
            other => panic!("unexpected condition: {:?}", other),
        })
        .collect();
    assert_eq!(
        ops,
        vec![
            AttrOp::Exists,
            AttrOp::Eq,
            AttrOp::StartsWith,
            AttrOp::EndsWith,
            AttrOp::Contains,
            AttrOp::WordMatch,
        ]
    );
}

#[test]
fn empty_attribute_values_are_allowed() {
    let mut doc = Document::new();
    let root = doc.element(None, "div", &[("data-empty", "")]).unwrap();
    assert_eq!(query(&doc, "[data-empty=\"\"]").unwrap(), vec![root]);
    assert_eq!(query(&doc, "[data-empty]").unwrap(), vec![root]);
    assert!(query(&doc, "[data-empty=x]").unwrap().is_empty());
}

#[test]
fn attribute_values_with_whitespace_need_quotes() {
    let mut doc = Document::new();
    let root = doc.element(None, "input", &[("value", "a b")]).unwrap();
    // An unquoted value stops at white space, so the trailing "b" is garbage.
    assert!(matches!(
        query(&doc, "[value=a b]"),
        Err(SelectorError::UnterminatedAttr { .. })
    ));
    // Quoting keeps it a single attribute value.
    assert_eq!(query(&doc, "[value='a b']").unwrap(), vec![root]);
    assert_eq!(query(&doc, "[value=\"a b\"]").unwrap(), vec![root]);
    assert_eq!(query(&doc, "[value^=a]").unwrap(), vec![root]);
}

#[test]
fn dom_builder_reports_invalid_parents() {
    let mut doc = Document::new();
    assert_eq!(doc.element(Some(7), "div", &[]), Err(DomError::NoSuchNode(7)));
    assert_eq!(doc.text_node(0, "orphan"), Err(DomError::NoSuchNode(0)));
    let root = doc.element(None, "div", &[]).unwrap();
    let child = doc.element(Some(root), "span", &[]).unwrap();
    assert_eq!(doc.set_attr(root, "id", "ok"), Ok(()));
    assert_eq!(doc.element(Some(root), "div", &[]).unwrap(), child + 1);
    assert_eq!(doc.get(child).unwrap().parent, Some(root));
    assert_eq!(doc.get(root).unwrap().parent, None);
    assert_eq!(doc.parent_element(root), None);
    assert_eq!(doc.parent_element(child), Some(root));
    assert_eq!(doc.text_of(child).unwrap(), "");
    assert_eq!(doc.text_of(999), None);
    assert_eq!(doc.root(), Some(root));
    assert_eq!(doc.len(), 3);
    assert!(!doc.is_empty());
    // A text node cannot become a parent.
    let text = doc.text_node(root, "t").unwrap();
    assert_eq!(doc.element(Some(text), "div", &[]), Err(DomError::NotAnElement(text)));
    assert_eq!(doc.set_attr(text, "id", "x"), Err(DomError::NotAnElement(text)));
    assert_eq!(doc.element_mut(text).unwrap_err(), DomError::NotAnElement(text));
    assert_eq!(doc.element_at(text), None);
}

#[test]
fn text_nodes_are_never_matched() {
    let s = sample();
    let text_id = s.doc.descendants(s.title)[1];
    assert_eq!(s.doc.get(text_id).unwrap().ty(), NodeType::Text);
    assert!(!luna_selector::matches(&s.doc, "*", text_id).unwrap());
    assert!(!text_matches(&s.doc, text_id, false, "Hello"));
    assert!(query(&s.doc, "*").unwrap().iter().all(|id| s.doc.element_at(*id).is_some()));
}

#[test]
fn query_nodes_returns_only_known_nodes() {
    let s = sample();
    let nodes = query_nodes(&s.doc, "p").unwrap();
    assert_eq!(nodes.len(), 3);
    assert!(nodes.iter().all(|node| node.ty() == NodeType::Element));
    let empty = query_nodes(&s.doc, "table").unwrap();
    assert!(empty.is_empty());
    assert!(query_nodes(&s.doc, "nope!").is_err());
}
