//! Lexer unit tests: the happy path, comments, and every rejected byte.

use llvmmini::lexer::{lex, Tok};

fn toks(s: &str) -> Vec<Tok> {
    lex(s)
        .unwrap()
        .into_iter()
        .map(|t| t.tok)
        .filter(|t| *t != Tok::Eof)
        .collect()
}

#[test]
fn operators_and_numbers() {
    assert_eq!(toks("1+2*3"), vec![
        Tok::Number(1),
        Tok::Sym('+'),
        Tok::Number(2),
        Tok::Sym('*'),
        Tok::Number(3)
    ]);
}

#[test]
fn identifiers_and_keywords() {
    let t = toks("def fib(n) if n < 2 then n");
    assert_eq!(t[0], Tok::Ident("def".into()));
    assert_eq!(t[1], Tok::Ident("fib".into()));
    assert_eq!(t[2], Tok::Sym('('));
    assert!(matches!(t[3], Tok::Ident(_)));
}

#[test]
fn punctuation_all_round_trips() {
    assert_eq!(toks("( ) , ; = <"), vec![
        Tok::Sym('('),
        Tok::Sym(')'),
        Tok::Sym(','),
        Tok::Sym(';'),
        Tok::Sym('='),
        Tok::Sym('<')
    ]);
}

#[test]
fn underscore_in_identifiers() {
    assert_eq!(toks("a_1 __x"), vec![
        Tok::Ident("a_1".into()),
        Tok::Ident("__x".into())
    ]);
}

#[test]
fn comments_run_to_end_of_line() {
    assert_eq!(toks("# a comment\n1 # trailing\n2"), vec![
        Tok::Number(1),
        Tok::Number(2)
    ]);
}

#[test]
fn line_numbers_are_1_based() {
    let t = lex("1\n\n  2").unwrap();
    assert_eq!(t[0].line, 1);
    assert_eq!(t[1].line, 3);
}

#[test]
fn eof_reports_the_last_line() {
    let t = lex("1\n2\n3").unwrap();
    assert_eq!(t.last().unwrap().line, 3);
    assert_eq!(t.last().unwrap().tok, Tok::Eof);
}

#[test]
fn non_ascii_is_rejected() {
    // U+03B1 GREEK SMALL LETTER ALPHA is written as an escape so the source
    // stays pure ASCII while still exercising the rejection.
    const ALPHA: &str = "\u{03B1}";
    let e = lex(&format!("1 + {ALPHA}")).unwrap_err();
    assert_eq!(e.line, 1);
    assert_eq!(e.message, format!("unexpected character `{ALPHA}`"));
}

#[test]
fn percent_is_rejected() {
    assert!(lex("10 % 3").is_err());
}

#[test]
fn unsupported_symbols_are_rejected() {
    assert!(lex("a & b").is_err());
    assert!(lex("a | b").is_err());
    assert!(lex("a # b").is_ok(), "`#` starts a comment, not an operator");
}

#[test]
fn i64_literal_overflow_is_rejected() {
    let e = lex("99999999999999999999").unwrap_err();
    assert!(e.message.contains("does not fit in i64"), "{}", e.message);
}

#[test]
fn empty_source_lexes_to_eof_only() {
    let t = lex("").unwrap();
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].tok, Tok::Eof);
}
