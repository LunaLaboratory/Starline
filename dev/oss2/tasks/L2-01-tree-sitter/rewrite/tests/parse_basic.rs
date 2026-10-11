//! Tests for CST construction: byte spans, tree shape, named/anonymous nodes.

use tsmini::*;

fn parser_and_lexer() -> (&'static Grammar, Parser<'static>, Lexer) {
    // Leak the grammar into a 'static reference for ergonomic test helpers.
    let grammar: &'static Grammar = Box::leak(Box::new(json_subset()));
    (grammar, Parser::new(grammar), Lexer::new(grammar).expect("lexer"))
}

#[test]
fn parses_scalar_numbers() {
    let (_grammar, parser, lexer) = parser_and_lexer();
    let out = parser.parse_str("5", &lexer);
    assert!(out.ok(), "errors: {:?}", out.errors);
    assert_eq!(out.sexpr(), "(document (value NUMBER))");

    let root = &out.root;
    assert_eq!(root.name(), "document");
    let value = root.named_child("value").expect("value child");
    assert_eq!(value.span, tsmini::Span::new(0, 1));
    let num = value.named_child("NUMBER").expect("NUMBER leaf");
    assert!(num.is_leaf());
    assert_eq!(num.text(b"5"), b"5");
}

#[test]
fn parses_array_with_exact_spans() {
    let (_grammar, parser, lexer) = parser_and_lexer();
    let src = "[1, 2, 3]";
    let out = parser.parse_str(src, &lexer);
    assert!(out.ok(), "errors: {:?}", out.errors);
    assert_eq!(
        out.sexpr(),
        "(document (value (array LBRACK \
         (elements (elements (elements (value NUMBER)) COMMA (value NUMBER)) COMMA (value NUMBER)) \
         RBRACK)))"
    );

    let array = out.root.named_child("value").unwrap().named_child("array").unwrap();
    assert_eq!(array.span, tsmini::Span::new(0, src.len()));
    assert_eq!(array.text(src.as_bytes()), src.as_bytes());
}

#[test]
fn parses_object_and_empty_containers() {
    let (_grammar, parser, lexer) = parser_and_lexer();

    let out = parser.parse_str("{\"a\": 1}", &lexer);
    assert!(out.ok(), "errors: {:?}", out.errors);
    assert_eq!(
        out.sexpr(),
        "(document (value (object LBRACE (members (pair STRING COLON (value NUMBER))) RBRACE)))"
    );

    let empty_obj = parser.parse_str("{}", &lexer);
    assert!(empty_obj.ok());
    assert_eq!(empty_obj.sexpr(), "(document (value (object LBRACE RBRACE)))");

    let empty_arr = parser.parse_str("[]", &lexer);
    assert!(empty_arr.ok());
    assert_eq!(empty_arr.sexpr(), "(document (value (array LBRACK RBRACK)))");
}

#[test]
fn parses_nested_structures() {
    let (_grammar, parser, lexer) = parser_and_lexer();
    let out = parser.parse_str("{\"a\": [true, null], \"b\": {}}", &lexer);
    assert!(out.ok(), "errors: {:?}", out.errors);
    assert_eq!(
        out.sexpr(),
        "(document (value (object LBRACE \
         (members (members (pair STRING COLON (value (array LBRACK \
           (elements (elements (value TRUE)) COMMA (value NULL)) RBRACK)))) \
           COMMA (pair STRING COLON (value (object LBRACE RBRACE)))) RBRACE)))"
    );
}

#[test]
fn named_children_skips_anonymous_tokens() {
    let (_grammar, parser, lexer) = parser_and_lexer();
    let out = parser.parse_str("[1, 2]", &lexer);
    let array = out.root.named_child("value").unwrap().named_child("array").unwrap();
    let names: Vec<&str> = array.named_children().map(|c| c.name()).collect();
    assert_eq!(names, vec!["elements"]);
    let all: Vec<&str> = array.children.iter().map(|c| c.name()).collect();
    assert_eq!(all, vec!["LBRACK", "elements", "RBRACK"]);
}
