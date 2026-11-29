// str1a: raw JS string / template literal code units must survive oxc parsing
// and reach the JsString UTF-16 heap storage (no U+FFFD substitution).
use std::cell::RefCell;
use std::rc::Rc;

use starail_engine::ast::TemplatePart;
use starail_engine::gc::Value;
use starail_engine::vm::{display_host_value, Host};
use starail_engine::{parse, Expr, Stmt, Vm};

// ---------- AST-level checks ----------

fn expr_of(src: &str) -> Expr {
    let ast = parse(src).unwrap_or_else(|e| panic!("parse error: {e}\n--- {src}"));
    match &ast[0] {
        Stmt::VarDecl { init: Some(e), .. } => e.clone(),
        other => panic!("unexpected statement: {other:?}"),
    }
}

fn string_units_of(src: &str) -> Vec<u16> {
    match expr_of(src) {
        Expr::String(s) => s.units().to_vec(),
        other => panic!("expected string literal, got {other:?}"),
    }
}

#[test]
fn literal_lone_high_surrogate_becomes_one_code_unit() {
    assert_eq!(string_units_of(r#"var x = "\uD800";"#), vec![0xD800]);
}

#[test]
fn literal_lone_low_surrogate_becomes_one_code_unit() {
    assert_eq!(string_units_of(r#"var x = "\uDC00";"#), vec![0xDC00]);
}

#[test]
fn literal_surrogates_mixed_with_escapes_and_pairs() {
    // \uD800 (lone high), A, \uDC00 (lone low), 😀 (pair), \n, \x41
    let units = string_units_of(r#"var x = "\uD800A\uDC00\u{1F600}\n\x41";"#);
    assert_eq!(
        units,
        vec![0xD800, 0x0041, 0xDC00, 0xD83D, 0xDE00, 0x000A, 0x0041]
    );
}

#[test]
fn literal_replacement_char_is_not_confused_with_marker() {
    // A real U+FFFD is encoded as U+FFFD+"fffd"; it must decode to one unit.
    assert_eq!(
        string_units_of(r#"var x = "\uFFFD\uD800";"#),
        vec![0xFFFD, 0xD800]
    );
}

#[test]
fn untagged_template_uses_cooked_units() {
    match expr_of(r#"var x = `\uD800${n}A`;"#) {
        Expr::Template(parts) => {
            assert_eq!(parts.len(), 3);
            match &parts[0] {
                TemplatePart::Str(s) => assert_eq!(s.units(), &[0xD800]),
                other => panic!("unexpected part: {other:?}"),
            }
            assert!(matches!(parts[1], TemplatePart::Expr(_)));
            match &parts[2] {
                TemplatePart::Str(s) => assert_eq!(s.units(), &[0x0041]),
                other => panic!("unexpected part: {other:?}"),
            }
        }
        other => panic!("expected template, got {other:?}"),
    }
}

#[test]
fn tagged_template_keeps_cooked_and_raw_separate() {
    match expr_of(r#"var x = tag`\uD800${n}A`;"#) {
        Expr::TaggedTemplate { cooked, raw, .. } => {
            assert_eq!(cooked.len(), 2);
            assert_eq!(cooked[0].as_ref().unwrap().units(), &[0xD800]);
            assert_eq!(cooked[1].as_ref().unwrap().units(), &[0x0041]);
            assert_eq!(raw, vec![r"\uD800", "A"]);
        }
        other => panic!("expected tagged template, got {other:?}"),
    }
}

// ---------- VM-level checks ----------

struct CaptureHost {
    lines: Rc<RefCell<Vec<String>>>,
}

impl Host for CaptureHost {
    fn call(&mut self, _module: &str, _op: &str, args: &[Value]) -> Value {
        self.lines.borrow_mut().push(
            args.iter()
                .map(display_host_value)
                .collect::<Vec<_>>()
                .join(" "),
        );
        Value::Undefined
    }
}

fn run(src: &str) -> Vec<String> {
    let lines = Rc::new(RefCell::new(Vec::new()));
    let mut vm = Vm::new(CaptureHost { lines: lines.clone() });
    vm.run_source(src)
        .unwrap_or_else(|e| panic!("runtime error: {e}\n--- source ---\n{src}"));
    let result = lines.borrow().clone();
    result
}

#[test]
fn literal_lone_surrogate_reaches_heap() {
    let out = run(
        r#"
        var s = "\uD800";
        console.log(s.length, s.charCodeAt(0));
        console.log(s.charAt(0));
        console.log(JSON.stringify(s));
        "#,
    );
    assert_eq!(out, vec!["1 55296", "\u{FFFD}", r#""\ud800""#]);
}

#[test]
fn literal_surrogate_pair_and_mixed_escapes() {
    let out = run(
        r#"
        var s = "\uD800A\uDC00";
        console.log(s.length, s.charCodeAt(0), s.charCodeAt(1), s.charCodeAt(2));
        var t = "\u{1F600}\n\x41";
        console.log(t.length, t.charCodeAt(0), t.charCodeAt(1), t.charCodeAt(2), t.charCodeAt(3));
        "#,
    );
    assert_eq!(out, vec!["3 55296 65 56320", "4 55357 56832 10 65"]);
}

#[test]
fn line_continuation_is_decoded() {
    let out = run("var s = \"a\\\nb\"; console.log(s.length, s);");
    assert_eq!(out, vec!["2 ab"]);
}

#[test]
fn template_literal_lone_surrogate_reaches_heap() {
    let out = run(
        r#"
        var n = "B";
        var t = `\uD800${n}\uDC00`;
        console.log(t.length, t.charCodeAt(0), t.charCodeAt(1), t.charCodeAt(2));
        console.log(`\uD800`.length);
        console.log(`\n`.charCodeAt(0));
        "#,
    );
    assert_eq!(out, vec!["3 55296 66 56320", "1", "10"]);
}

#[test]
fn tagged_template_cooked_and_raw_on_heap() {
    let out = run(
        r#"
        function tag(strings, v) {
          console.log(strings.length, strings[0].length, strings[0].charCodeAt(0));
          console.log(strings.raw[0]);
          console.log(v, strings[1]);
          return strings;
        }
        tag`\uD800${"X"}A`;
        "#,
    );
    assert_eq!(out, vec!["2 1 55296", r"\uD800", "X A"]);
}

#[test]
fn tagged_template_invalid_escape_cooked_is_undefined() {
    let out = run(
        r#"
        function tag(strings) {
          console.log(strings[0] === undefined, strings.raw[0]);
        }
        tag`\unicode`;
        "#,
    );
    assert_eq!(out, vec![r"true \unicode"]);
}

#[test]
fn concatenation_of_literal_lone_surrogates() {
    let out = run(
        r#"
        var s = "\uD800" + "A" + "\uDC00";
        console.log(s.length, s.charCodeAt(0), s.charCodeAt(1), s.charCodeAt(2));
        "#,
    );
    assert_eq!(out, vec!["3 55296 65 56320"]);
}
