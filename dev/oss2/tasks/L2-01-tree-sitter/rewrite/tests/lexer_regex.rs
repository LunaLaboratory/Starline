//! Tests for the byte-based regex engine and the JSON-subset lexer.

use tsmini::regex::Regex;
use tsmini::*;

#[test]
fn regex_literals_and_anchors() {
    let re = Regex::compile("abc").unwrap();
    assert_eq!(re.longest_match(b"abcdef", 0), Some(3));
    assert_eq!(re.longest_match(b"abd", 0), None);
    // matches only when starting exactly at `start`
    assert_eq!(re.longest_match(b"xabc", 0), None);
    assert_eq!(re.longest_match(b"xabc", 1), Some(4));

    // End anchor `$`: must match at end-of-input.
    let end = Regex::compile("ab$").unwrap();
    assert_eq!(end.longest_match(b"ab", 0), Some(2));
    assert_eq!(end.longest_match(b"abc", 0), None); // `$` fails before `c`
}

#[test]
fn regex_star_plus_question() {
    let star = Regex::compile("a*").unwrap();
    assert_eq!(star.longest_match(b"aaa", 0), Some(3));
    assert_eq!(star.longest_match(b"", 0), Some(0)); // zero-width match ok
    assert_eq!(star.longest_match(b"b", 0), Some(0));

    let plus = Regex::compile("a+").unwrap();
    assert_eq!(plus.longest_match(b"aaa", 0), Some(3));
    assert_eq!(plus.longest_match(b"", 0), None); // at least one required
    assert_eq!(plus.longest_match(b"b", 0), None);

    let quest = Regex::compile("colou?r").unwrap();
    assert_eq!(quest.longest_match(b"color", 0), Some(5));
    assert_eq!(quest.longest_match(b"colour", 0), Some(6));
}

#[test]
fn regex_classes_and_shorthands() {
    let digits = Regex::compile("[0-9]+").unwrap();
    assert_eq!(digits.longest_match(b"12345x", 0), Some(5));

    let not_digit = Regex::compile("[^0-9]").unwrap();
    assert_eq!(not_digit.longest_match(b"5", 0), None);
    assert_eq!(not_digit.longest_match(b"a5", 0), Some(1));

    let word = Regex::compile(r"\w+").unwrap();
    assert_eq!(word.longest_match(b"foo_bar1!", 0), Some(8)); // foo_bar1

    let ws = Regex::compile(r"\s+").unwrap();
    assert_eq!(ws.longest_match(b" \t\n x", 0), Some(4)); // space, tab, newline, space

    let ranged = Regex::compile("[a-cx-z]+").unwrap();
    assert_eq!(ranged.longest_match(b"abcz!", 0), Some(4));
    assert_eq!(ranged.longest_match(b"d", 0), None);
}

#[test]
fn regex_alternation_picks_longest() {
    // Order-independent longest match (POSIX semantics).
    let re = Regex::compile("a|abc").unwrap();
    assert_eq!(re.longest_match(b"abc", 0), Some(3));

    let group = Regex::compile("(ab|cd)+").unwrap();
    assert_eq!(group.longest_match(b"abcdab", 0), Some(6));
    assert_eq!(group.longest_match(b"cd", 0), Some(2));
    assert_eq!(group.longest_match(b"ef", 0), None);
}

#[test]
fn regex_is_linear_no_catastrophic_backtracking() {
    // A pathological pattern for backtracking engines must run in linear time
    // here (NFA simulation). Returns None because no `b` is present.
    let re = Regex::compile("(a+)+b").unwrap();
    let input = vec![b'a'; 40];
    assert_eq!(re.longest_match(&input, 0), None);
}

#[test]
fn lexer_longest_match_and_precedence() {
    let grammar = json_subset();
    let lexer = Lexer::new(&grammar).expect("lexer compiles");
    let toks = lexer.tokenize(b"[1,22]").expect("tokenize");
    assert_eq!(toks.len(), 5);
    let num = grammar.term_index["NUMBER"];
    assert_eq!(toks[1].terminal, num);
    assert_eq!(toks[1].span, tsmini::Span::new(1, 2));
    // Longest match: `22` is one token, not two `2`s.
    assert_eq!(toks[3].terminal, num);
    assert_eq!(toks[3].span, tsmini::Span::new(3, 5));
}

#[test]
fn lexer_skips_extras() {
    let grammar = json_subset();
    let lexer = Lexer::new(&grammar).expect("lexer compiles");
    let toks = lexer.tokenize(b"  [   ]  ").expect("tokenize");
    // Only the two brackets survive; whitespace is an extra.
    assert_eq!(toks.len(), 2);
    assert_eq!(toks[0].terminal, grammar.term_index["LBRACK"]);
    assert_eq!(toks[1].terminal, grammar.term_index["RBRACK"]);
}

#[test]
fn lexer_string_token_spans() {
    let grammar = json_subset();
    let lexer = Lexer::new(&grammar).expect("lexer compiles");
    let toks = lexer.tokenize(b"\"hi there\"").expect("tokenize");
    assert_eq!(toks.len(), 1);
    assert_eq!(toks[0].terminal, grammar.term_index["STRING"]);
    assert_eq!(toks[0].span, tsmini::Span::new(0, 10));
}

#[test]
fn lexer_reports_unmatchable_byte() {
    let grammar = json_subset();
    let lexer = Lexer::new(&grammar).expect("lexer compiles");
    let err = lexer.tokenize(b"[@]").expect_err("@ is not a token");
    assert_eq!(err.pos, 1);
}

#[test]
fn named_vs_anonymous_terminals() {
    let grammar = json_subset();
    let lexer = Lexer::new(&grammar).expect("lexer compiles");
    assert!(lexer.is_named_terminal(grammar.term_index["NUMBER"]));
    assert!(lexer.is_named_terminal(grammar.term_index["STRING"]));
    assert!(!lexer.is_named_terminal(grammar.term_index["LBRACK"]));
    assert!(!lexer.is_named_terminal(grammar.term_index["COMMA"]));
}
