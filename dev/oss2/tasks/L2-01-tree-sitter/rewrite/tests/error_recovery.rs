//! Tests for error recovery: parse errors are reported, parsing resynchronises
//! so the remainder of the input still parses, and `ERROR` nodes appear in the
//! CST at the recovered position.

use tsmini::*;

fn p() -> (Parser<'static>, Lexer) {
    let grammar: &'static Grammar = Box::leak(Box::new(json_subset()));
    (Parser::new(grammar), Lexer::new(grammar).expect("lexer"))
}

fn has_error_node(n: &tsmini::Node) -> bool {
    n.descend().any(|d| d.is_error())
}

#[test]
fn valid_input_has_no_errors() {
    let (parser, lexer) = p();
    for src in ["5", "[1, 2, 3]", "{}", "[]", "{\"a\": [true, null]}"] {
        let out = parser.parse_str(src, &lexer);
        assert!(out.ok(), "expected no errors for {:?}, got {:?}", src, out.errors);
    }
}

#[test]
fn stray_token_is_recovered_and_reported() {
    let (parser, lexer) = p();
    let out = parser.parse_str("[1, @ 2]", &lexer);
    assert!(!out.ok());
    assert_eq!(out.errors.len(), 1);
    assert_eq!(out.errors[0].span, tsmini::Span::new(4, 5)); // the '@'

    // The tree still parses as an array and contains a spliced ERROR node.
    let array = out.root.named_child("value").unwrap().named_child("array").unwrap();
    let numbers: Vec<&str> = array
        .descend()
        .filter(|n| n.name() == "NUMBER")
        .map(|n| n.name())
        .collect();
    assert_eq!(numbers.len(), 2, "both surrounding numbers survive recovery");
    assert!(has_error_node(&out.root), "tree contains an ERROR node");
}

#[test]
fn missing_closing_bracket_is_reported() {
    let (parser, lexer) = p();
    let out = parser.parse_str("[1, 2", &lexer);
    assert!(!out.ok());
    assert!(!out.errors.is_empty());
    // The valid prefix still yields a NUMBER node.
    assert!(out.root.descend().any(|n| n.name() == "NUMBER"));
}

#[test]
fn missing_value_in_object_is_reported() {
    let (parser, lexer) = p();
    let out = parser.parse_str("{\"a\": }", &lexer);
    assert!(!out.ok());
    assert!(has_error_node(&out.root));
}

#[test]
fn trailing_garbage_is_reported_but_prefix_survives() {
    let (parser, lexer) = p();
    let out = parser.parse_str("[1,2] 3", &lexer);
    assert!(!out.ok());
    assert_eq!(out.errors.len(), 1);
    assert_eq!(out.errors[0].span, tsmini::Span::new(6, 7)); // the trailing '3'
    // The array is complete and intact.
    let array = out.root.named_child("value").unwrap().named_child("array").unwrap();
    assert_eq!(array.name(), "array");
    assert_eq!(out.root.name(), "document");
}

#[test]
fn lexical_garbage_is_bounded() {
    let (parser, lexer) = p();
    // '@' cannot be lexed at all; recovery must still terminate and report.
    let out = parser.parse_str("@@@", &lexer);
    assert!(!out.ok());
    assert!(out.errors.len() >= 3);
    // Terminates (this returns at all) and the tree is well-formed enough.
    assert_eq!(out.root.name(), "document");
}
