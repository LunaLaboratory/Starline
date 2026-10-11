//! Boundary cases: empty input, huge inputs, odd line endings, Unicode.

use swcmini::compile;

fn ok(src: &str) -> String {
    match compile(src) {
        Ok(js) => js,
        Err(e) => panic!("expected success for input of {} bytes: {}", src.len(), e.render("in.ts")),
    }
}

#[test]
fn empty_file() {
    assert_eq!(compile("").expect("empty"), "");
}

#[test]
fn whitespace_only() {
    assert_eq!(compile("   \n\t\n  ").expect("ws"), "");
    assert_eq!(compile("\n\n\n").expect("newlines"), "");
}

#[test]
fn comment_only() {
    assert_eq!(compile("// nothing here\n").expect("comment"), "");
    assert_eq!(compile("/* nothing\n   here */\n").expect("block"), "");
}

#[test]
fn bom_is_skipped() {
    assert_eq!(compile("\u{feff}let x = 1;\n").expect("bom"), "let x = 1;\n");
}

#[test]
fn deep_but_legal_nesting() {
    // Just inside the recursion budget: redundant parens are dropped by the
    // printer (they carry no information), but the output must re-parse.
    let parens = format!("({}1{})", "(".repeat(61), ")".repeat(61));
    let js = ok(&parens);
    assert_eq!(js, "1;\n");
    assert_eq!(compile(&js).expect("reparse"), js);

    // Nested arrays keep their structure.
    let arr = format!("const a = {}1{};", "[".repeat(61), "]".repeat(61));
    let js = ok(&arr);
    assert!(js.starts_with("const a = [[[["));
    assert_eq!(compile(&js).expect("reparse"), js);

    // Nested calls.
    let calls = format!("f({}1{});", "(".repeat(61), ")".repeat(61));
    ok(&calls);
}

#[test]
fn long_single_line() {
    let mut src = String::from("let x = ");
    for i in 0..2000 {
        if i > 0 {
            src.push_str(" + ");
        }
        src.push_str(&i.to_string());
    }
    src.push_str(";\n");
    let js = ok(&src);
    assert!(js.starts_with("let x = 0 + 1 + 2 + "));
}

#[test]
fn many_statements() {
    let mut src = String::new();
    for i in 0..3000 {
        src.push_str(&format!("let v{} = {};\n", i, i));
    }
    let js = ok(&src);
    assert_eq!(js.lines().count(), 3000);
    assert!(js.contains("let v2999 = 2999;"));
}

#[test]
fn long_string_literal() {
    let big = "x".repeat(50_000);
    let src = format!("let s = \"{}\";\n", big);
    let js = ok(&src);
    assert!(js.contains(&big));
}

#[test]
fn crlf_file_compiles() {
    let src = "let a = 1;\r\nlet b = 2;\r\n";
    assert_eq!(ok(src), "let a = 1;\nlet b = 2;\n");
}

#[test]
fn unicode_identifiers_and_strings() {
    assert_eq!(ok("const é = 1;\n"), "const é = 1;\n");
    assert_eq!(ok("let s = \"日本語\";\n"), "let s = \"日本語\";\n");
    assert_eq!(ok("const λ = (x) => x;\n"), "const λ = (x) => x;\n");
}

#[test]
fn unicode_positions_in_diagnostics() {
    // A multi-byte character must not shift the reported column.
    let e = compile("const s = \"日本語\";\nlet x = ;\n").expect_err("error");
    assert_eq!((e.span.start.line, e.span.start.col), (2, 9));
}

#[test]
fn empty_blocks_and_functions() {
    assert_eq!(ok("function f() {}\n"), "function f() {}\n");
    assert_eq!(ok("if (a) {}\n"), "if (a) {}\n");
    assert_eq!(ok("for (;;) {}\n"), "for (; ; ) {}\n");
    assert_eq!(ok("const f = () => {};\n"), "const f = () => {};\n");
    assert_eq!(compile("enum E {}\n").expect("enum"), "var E;\n(function (E) {})(E || (E = {}));\n");
}

#[test]
fn single_character_statements() {
    // Top-level empty statements are no-ops and produce no output.
    assert_eq!(compile(";;;\n").expect("semis"), "");
    assert_eq!(compile("let x = 1;;;\n").expect("semis"), "let x = 1;\n");
    assert_eq!(compile("a;\n").expect("expr"), "a;\n");
}

#[test]
fn many_enum_members() {
    let mut src = String::from("enum E {");
    for i in 0..500 {
        if i > 0 {
            src.push(',');
        }
        src.push_str(&format!("M{}", i));
    }
    src.push_str("}\n");
    let js = ok(&src);
    assert!(js.contains("E[E[\"M0\"] = 0] = \"M0\";"));
    assert!(js.contains("E[E[\"M499\"] = 499] = \"M499\";"));
}

#[test]
fn deeply_nested_data_structure() {
    let src = "const o = { a: { b: { c: { d: [1, [2, [3]]] } } } };\n";
    assert_eq!(ok(src), src);
}

#[test]
fn deeply_nested_calls() {
    let src = format!("f({}1{});\n", "(".repeat(61), ")".repeat(61));
    ok(&src);
}

#[test]
fn file_with_only_newlines_and_tabs() {
    assert_eq!(compile("\t\n\t\n").expect("ws"), "");
}
