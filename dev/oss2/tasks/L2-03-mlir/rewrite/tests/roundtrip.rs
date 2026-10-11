//! Round-trip tests: print -> parse -> print is identity for printer-produced
//! text, covering custom syntax (toycalc), the generic assembly form
//! (attributes of every kind, regions, multi-result ops), comments, and the
//! canonical multi-function module.

use mlirmini::dialect::DialectRegistry;
use mlirmini::parse::parse_module_text;
use mlirmini::print::print_module;

fn registry() -> DialectRegistry {
    DialectRegistry::with_defaults()
}

/// parse(s) must succeed and print(parse(s)) must be a fixpoint; returns the text.
fn roundtrip(text: &str) -> String {
    let ir = parse_module_text(text, &registry()).expect("parse failed");
    let printed = print_module(&ir, &registry()).expect("print failed");
    // stability: printing again must not change anything
    let ir2 = parse_module_text(&printed, &registry()).expect("re-parse failed");
    let printed2 = print_module(&ir2, &registry()).expect("re-print failed");
    assert_eq!(printed, printed2, "print(parse(print)) must be a fixpoint");
    printed
}

const TWO_FUNCS: &str = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    %2 = toycalc.add %0, %1 : i64\n    toycalc.return %2 : i64\n  }\n  toycalc.func @g(%3: i64, %4: i64) -> i64 {\n    %5 = toycalc.const 2 : i64\n    %6 = toycalc.mul %3, %5 : i64\n    %7 = toycalc.cmp slt, %3, %4 : i64 -> i1\n    toycalc.return %6 : i64\n  }\n}\n";

#[test]
fn canonical_module_round_trips_exactly() {
    assert_eq!(roundtrip(TWO_FUNCS), TWO_FUNCS);
}

#[test]
fn empty_module_round_trips() {
    assert_eq!(roundtrip("builtin.module {\n}\n"), "builtin.module {\n}\n");
}

#[test]
fn all_attribute_kinds_round_trip() {
    let printed = roundtrip(
        "builtin.module {\n  %0 = \"test.a\"() {i = -7, f = -2.5, s = \"hi \\\"there\\\"\", flag, arr = [1, \"x\", [2, 3]], d = {k = \"v\"}, t = i64} : () -> i64\n}\n",
    );
    assert_eq!(
        printed,
        "builtin.module {\n  %0 = \"test.a\"() {i = -7, f = -2.5, s = \"hi \\\"there\\\"\", flag, arr = [1, \"x\", [2, 3]], d = {k = \"v\"}, t = i64} : () -> i64\n}\n"
    );
}

#[test]
fn generic_multi_result_and_operand_types() {
    let printed = roundtrip(
        "builtin.module {\n  %0 = \"t.src\"() : () -> i64\n  %1, %2 = \"t.two\"(%0) {n = 2} : (i64) -> (i64, f32)\n}\n",
    );
    assert_eq!(
        printed,
        "builtin.module {\n  %0 = \"t.src\"() : () -> i64\n  %1, %2 = \"t.two\"(%0) {n = 2} : (i64) -> (i64, f32)\n}\n"
    );
}

#[test]
fn generic_region_post_order_numbering_round_trips() {
    // results are numbered AFTER the values inside their own regions
    let printed = roundtrip(
        "builtin.module {\n  %0 = \"t.src\"() : () -> i64\n  %2 = \"t.reg\"(%0) ( {\n    %1 = \"t.leaf\"() : () -> i64\n  }) : (i64) -> i64\n}\n",
    );
    assert_eq!(
        printed,
        "builtin.module {\n  %0 = \"t.src\"() : () -> i64\n  %2 = \"t.reg\"(%0) ( {\n    %1 = \"t.leaf\"() : () -> i64\n  }) : (i64) -> i64\n}\n"
    );
}

#[test]
fn comments_and_extra_whitespace_are_ignored() {
    let text = "builtin.module { // top\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64 // one\n    toycalc.return %1 : i64\n  }\n}\n";
    let ir = parse_module_text(text, &registry()).expect("parse failed");
    assert_eq!(
        print_module(&ir, &registry()).unwrap(),
        "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    toycalc.return %1 : i64\n  }\n}\n"
    );
}

#[test]
fn unregistered_op_prints_quoted() {
    // a bare unregistered name must be rejected, the quoted form accepted
    let err = parse_module_text("builtin.module {\n  foo.bar %0 : i64\n}\n", &registry());
    assert!(err.is_err());
    let ok = parse_module_text(
        "builtin.module {\n  %0 = \"foo.baz\"() : () -> i64\n  %1 = \"foo.bar\"(%0) : (i64) -> i64\n}\n",
        &registry(),
    );
    assert!(ok.is_ok());
    let printed = print_module(&ok.unwrap(), &registry()).unwrap();
    assert_eq!(
        printed,
        "builtin.module {\n  %0 = \"foo.baz\"() : () -> i64\n  %1 = \"foo.bar\"(%0) : (i64) -> i64\n}\n"
    );
}

#[test]
fn zero_operand_generic_op_requires_parens() {
    assert!(parse_module_text("builtin.module {\n  \"a.b\" {x = 1} : () -> i64\n}\n", &registry()).is_err());
}

#[test]
fn double_parse_is_structurally_stable() {
    // parse the canonical text twice; both must print identically
    let a = roundtrip(TWO_FUNCS);
    let b = roundtrip(TWO_FUNCS);
    assert_eq!(a, b);
}
