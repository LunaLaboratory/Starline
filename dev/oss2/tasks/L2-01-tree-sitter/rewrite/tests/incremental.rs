//! Tests for incremental, edit-driven reparse with node reuse.

use std::rc::Rc;

use tsmini::*;

fn p() -> (Parser<'static>, Lexer) {
    let grammar: &'static Grammar = Box::leak(Box::new(json_subset()));
    (Parser::new(grammar), Lexer::new(grammar).expect("lexer"))
}

/// Find the first rule node with `name` and exact `span`, returning the same
/// allocation (`Rc`) that lives inside the tree.
fn find(node: &Rc<Node>, name: &str, span: Span) -> Option<Rc<Node>> {
    if let NodeKind::Rule(n) = &node.kind {
        if n == name && node.span == span {
            return Some(node.clone());
        }
    }
    for c in &node.children {
        if let Some(f) = find(c, name, span) {
            return Some(f);
        }
    }
    None
}

/// True if the node at `(t1, s1)` and the node at `(t2, s2)` are the same
/// allocation, proving an unchanged subtree was structurally shared.
fn shared(t1: &Tree, t2: &Tree, name: &str, s1: Span, s2: Span) -> bool {
    match (find(&t1.root, name, s1), find(&t2.root, name, s2)) {
        (Some(a), Some(b)) => Rc::ptr_eq(&a, &b),
        _ => false,
    }
}

#[test]
fn fresh_parse_reports_no_reuse() {
    let (parser, lexer) = p();
    let tree = Tree::parse_str("[10, 20, 30]", &parser, &lexer);
    assert_eq!(tree.stats.nodes_reused, 0);
    assert!(tree.stats.nodes_built > 0);
}

#[test]
fn editing_a_value_reuses_untouched_subtrees() {
    let (parser, lexer) = p();
    let t1 = Tree::parse_str("[10, 20, 30]", &parser, &lexer);

    // "[10, 20, 30]": bytes 9..11 hold "30".
    let edit = Edit::replace(9, 11, 3);
    let t2 = t1.edited(&edit, b"300", &parser, &lexer);

    assert!(t2.stats.nodes_reused > 0, "some nodes should be reused");
    // Everything before the edited byte (indices <= 9) is reused in place:
    // LBRACK, two numbers, two commas and the two leading value nodes.
    assert!(
        t2.stats.nodes_reused >= 5,
        "prefix should be reused: reused={}",
        t2.stats.nodes_reused
    );
    assert_eq!(t2.root.text(&t2.src), b"[10, 20, 300]");

    // value(10) at bytes 1..3 is before the edit and must be shared by identity.
    assert!(shared(&t1, &t2, "value", Span::new(1, 3), Span::new(1, 3)));
}

#[test]
fn insert_bytes_updates_source_and_spans() {
    let (parser, lexer) = p();
    let t1 = Tree::parse_str("[1]", &parser, &lexer);
    // Insert ", 2" (3 bytes) before the closing ']' at byte 2.
    let edit = Edit::replace(2, 2, 3);
    let t2 = t1.edited(&edit, b", 2", &parser, &lexer);
    assert_eq!(t2.root.text(&t2.src), b"[1, 2]");
    assert!(t2.stats.nodes_reused > 0);
}

#[test]
fn edit_in_middle_rebuilds_region_and_reuses_ends() {
    let (parser, lexer) = p();
    // "[100, 200, 300, 400]": "200" is bytes 6..9; value(100) bytes 1..4;
    // value(400) bytes 16..19.
    let t1 = Tree::parse_str("[100, 200, 300, 400]", &parser, &lexer);
    let edit = Edit::replace(6, 9, 4); // "200" -> "9000", delta +1
    let t2 = t1.edited(&edit, b"9000", &parser, &lexer);

    assert_eq!(t2.root.text(&t2.src), b"[100, 9000, 300, 400]");
    assert!(t2.stats.nodes_reused > 0);

    // value(100) bytes 1..4 is before the edit and must be shared by identity.
    assert!(shared(&t1, &t2, "value", Span::new(1, 4), Span::new(1, 4)));
    // value(400) is *after* the edit, so it is rebuilt with a shifted span
    // (17..20) rather than shared: its text is still correct.
    let v400 = find(&t2.root, "value", Span::new(17, 20)).expect("value(400) rebuilt");
    assert_eq!(v400.text(&t2.src), b"400");
}

#[test]
fn reparse_without_edits_matches_original() {
    let (parser, lexer) = p();
    let src = "[1, {\"k\": [2, 3]}]";
    let t1 = Tree::parse_str(src, &parser, &lexer);
    let edit = Edit::replace(src.len(), src.len(), 0); // empty edit at end
    let t2 = t1.edited(&edit, b"", &parser, &lexer);
    assert_eq!(t1.sexpr(), t2.sexpr());
    assert!(t2.stats.nodes_reused > 0);
}
