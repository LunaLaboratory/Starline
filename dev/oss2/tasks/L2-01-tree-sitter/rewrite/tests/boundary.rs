//! Boundary-condition tests: empty input, whitespace-only, deep nesting, large
//! flat inputs, and pathological regexes.

use tsmini::*;

fn p() -> (Parser<'static>, Lexer) {
    let grammar: &'static Grammar = Box::leak(Box::new(json_subset()));
    (Parser::new(grammar), Lexer::new(grammar).expect("lexer"))
}

#[test]
fn empty_input_reports_error_but_terminates() {
    let (parser, lexer) = p();
    let out = parser.parse_str("", &lexer);
    assert!(!out.ok());
    assert_eq!(out.root.name(), "document");
    assert!(out.root.children.is_empty());
}

#[test]
fn whitespace_only_is_empty_after_extras() {
    let (parser, lexer) = p();
    let out = parser.parse_str("   \n\t  ", &lexer);
    assert!(!out.ok());
    assert_eq!(out.root.name(), "document");
}

#[test]
fn deep_nesting_does_not_overflow() {
    let (parser, lexer) = p();
    let depth = 200usize;
    let mut src = String::new();
    for _ in 0..depth {
        src.push('[');
    }
    for _ in 0..depth {
        src.push(']');
    }
    let out = parser.parse_str(&src, &lexer);
    assert!(out.ok(), "errors: {}", out.errors.len());
    // Count array nodes: exactly `depth` nested arrays.
    let arrays = out.root.descend().filter(|n| n.name() == "array").count();
    assert_eq!(arrays, depth);
}

#[test]
fn large_flat_array_parses() {
    let (parser, lexer) = p();
    let mut src = String::from("[");
    let n = 500usize;
    for i in 0..n {
        if i > 0 {
            src.push(',');
        }
        src.push_str(&i.to_string());
    }
    src.push(']');
    let out = parser.parse_str(&src, &lexer);
    assert!(out.ok());
    let numbers = out.root.descend().filter(|x| x.name() == "NUMBER").count();
    assert_eq!(numbers, n);
}

#[test]
fn deeply_nested_objects_parse() {
    let (parser, lexer) = p();
    let depth = 60usize;
    let mut src = String::new();
    for _ in 0..depth {
        src.push_str("{\"k\":");
    }
    src.push('0');
    for _ in 0..depth {
        src.push('}');
    }
    let out = parser.parse_str(&src, &lexer);
    assert!(out.ok(), "errors: {}", out.errors.len());
    assert_eq!(out.root.name(), "document");
}

#[test]
fn regex_is_linear_under_ambiguous_repetition() {
    // Backtracking engines blow up here; the NFA simulator does not.
    let re = tsmini::regex::Regex::compile("(a+)+$").unwrap();
    let input: Vec<u8> = vec![b'a'; 64];
    // No trailing content after the a's, and the `$` matches, so this returns
    // the full length; the point is that it returns promptly.
    assert_eq!(re.longest_match(&input, 0), Some(64));
}

#[test]
fn min_and_max_boundaries_of_numbers() {
    let (parser, lexer) = p();
    // Negative and decimal handled by the NUMBER regex.
    assert!(parser.parse_str("-42", &lexer).ok());
    assert!(parser.parse_str("3.14", &lexer).ok());
    assert!(parser.parse_str("-0.5", &lexer).ok());
}
