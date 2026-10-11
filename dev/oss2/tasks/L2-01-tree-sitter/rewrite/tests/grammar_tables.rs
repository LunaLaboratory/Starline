//! Tests for SLR(1) / LALR(1) table construction and FIRST/FOLLOW analysis.

use tsmini::grammar::Action;
use tsmini::*;

/// The bundled JSON-subset grammar must be conflict-free for SLR(1) AND
/// LALR(1); otherwise the parser could not be trusted to be deterministic.
#[test]
fn json_grammar_is_conflict_free() {
    let grammar = json_subset();
    let slr = grammar.slr_table();
    let lalr = grammar.lalr_table();
    for c in slr.conflicts.iter().chain(lalr.conflicts.iter()) {
        eprintln!("conflict: {}", c);
    }
    assert!(slr.conflicts.is_empty(), "SLR(1) conflicts: {:?}", slr.conflicts);
    assert!(lalr.conflicts.is_empty(), "LALR(1) conflicts: {:?}", lalr.conflicts);
}

#[test]
fn tables_have_expected_states() {
    let grammar = json_subset();
    let slr = grammar.slr_table();
    let lalr = grammar.lalr_table();
    // Same core state count for SLR and LALR; a non-trivial automaton.
    assert_eq!(slr.action.len(), lalr.action.len());
    assert_eq!(lalr.action.len(), 27);
    assert_eq!(lalr.start_state, 0);
}

#[test]
fn first_sets_are_correct() {
    let grammar = json_subset();
    let sets = grammar.compute_sets();
    let v = grammar.nonterm_index["value"];
    let mut first_names: Vec<&str> = sets.first[v]
        .iter()
        .map(|&t| grammar.terminal_name(t))
        .collect();
    first_names.sort_unstable();
    assert_eq!(
        first_names,
        vec!["FALSE", "LBRACE", "LBRACK", "NULL", "NUMBER", "STRING", "TRUE"]
    );
    // The JSON grammar has no nullable symbols.
    assert!(!sets.nullable[v]);
    assert!(!sets.nullable[grammar.nonterm_index["document"]]);
    assert!(!sets.nullable[grammar.nonterm_index["members"]]);
}

#[test]
fn follow_sets_are_correct() {
    let grammar = json_subset();
    let sets = grammar.compute_sets();
    let m = grammar.nonterm_index["members"];
    let mut follow_names: Vec<&str> = sets.follow[m]
        .iter()
        .map(|&t| grammar.terminal_name(t))
        .collect();
    follow_names.sort_unstable();
    // members appears as:  object -> LBRACE members RBRACE | members COMMA pair
    assert_eq!(follow_names, vec!["COMMA", "RBRACE"]);

    // value can be followed by COMMA, RBRACK, RBRACE, or end-of-input.
    let v = grammar.nonterm_index["value"];
    let end = grammar.n_terminals();
    let mut vf: Vec<&str> = sets.follow[v]
        .iter()
        .filter(|&&t| t != end)
        .map(|&t| grammar.terminal_name(t))
        .collect();
    vf.sort_unstable();
    assert_eq!(vf, vec!["COMMA", "RBRACE", "RBRACK"]);
    assert!(sets.follow[v].contains(&end), "End should be in FOLLOW(value)");
}

#[test]
fn start_state_expects_a_value() {
    let grammar = json_subset();
    let table = grammar.lalr_table();
    let nt = grammar.n_terminals();
    let lbrace = grammar.term_index["LBRACE"];
    let lbrack = grammar.term_index["LBRACK"];
    let number = grammar.term_index["NUMBER"];
    // A JSON document must begin with a value.
    assert!(matches!(table.action[0][lbrace], Action::Shift(_)));
    assert!(matches!(table.action[0][lbrack], Action::Shift(_)));
    assert!(matches!(table.action[0][number], Action::Shift(_)));
    // But never end-of-input at the very start.
    assert_eq!(table.action[0][nt], Action::Error);
}

#[test]
fn augmented_production_is_first_and_described() {
    let grammar = json_subset();
    assert_eq!(grammar.describe_prod(0), "S' -> document");
    assert_eq!(grammar.augmented(), grammar.n_nonterminals());
}
