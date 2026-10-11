//! Rewrite-driver tests: constant folding, algebraic identities, fixpoint
//! convergence reporting, iteration cap, benefit ordering, dead-op cleanup,
//! and re-verification of rewritten IR.

use mlirmini::dialect::DialectRegistry;
use mlirmini::parse::parse_module_text;
use mlirmini::print::print_module;
use mlirmini::rewrite::{
    const_int_of, AddZeroKeepLeft, AddZeroKeepRight, NoOpPattern, RewriteDriver,
};
use mlirmini::verify::verify;

fn registry() -> DialectRegistry {
    DialectRegistry::with_defaults()
}

fn parse(text: &str) -> mlirmini::ir::Ir {
    parse_module_text(text, &registry()).expect("parse failed")
}

fn print(ir: &mlirmini::ir::Ir) -> String {
    print_module(ir, &registry()).unwrap()
}

const FOLD_SRC: &str = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    %2 = toycalc.const 2 : i64\n    %3 = toycalc.const 0 : i64\n    %4 = toycalc.mul %2, %3 : i64\n    %5 = toycalc.add %1, %4 : i64\n    toycalc.return %5 : i64\n  }\n}\n";

const FOLD_DST: &str = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    toycalc.return %1 : i64\n  }\n}\n";

#[test]
fn constant_folding_and_dead_code_converge() {
    let mut ir = parse(FOLD_SRC);
    let report = RewriteDriver::toycalc_default().run(&mut ir);
    assert!(report.converged, "driver should converge: {}", report);
    assert_eq!(report.rewrites_applied, 2);
    assert_eq!(report.dead_ops_removed, 4);
    assert_eq!(report.iterations, 2);
    assert_eq!(print(&ir), FOLD_DST);
    // the rewritten IR must still verify
    assert!(verify(&ir, &registry()).is_empty());
}

#[test]
fn driver_is_idempotent() {
    let mut ir = parse(FOLD_SRC);
    RewriteDriver::toycalc_default().run(&mut ir);
    let after_first = print(&ir);
    let report = RewriteDriver::toycalc_default().run(&mut ir);
    assert!(report.converged);
    assert_eq!(report.rewrites_applied, 0);
    assert_eq!(report.dead_ops_removed, 0);
    assert_eq!(report.iterations, 1);
    assert_eq!(print(&ir), after_first);
}

#[test]
fn add_identity_rewrites() {
    let src = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 0 : i64\n    %2 = toycalc.add %0, %1 : i64\n    toycalc.return %2 : i64\n  }\n}\n";
    let dst = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    toycalc.return %0 : i64\n  }\n}\n";
    let mut ir = parse(src);
    let report = RewriteDriver::toycalc_default().run(&mut ir);
    assert!(report.converged);
    assert_eq!(report.rewrites_applied, 1);
    assert_eq!(report.dead_ops_removed, 1);
    assert_eq!(print(&ir), dst);
}

#[test]
fn add_zero_left_identity() {
    let src = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 0 : i64\n    %2 = toycalc.add %1, %0 : i64\n    toycalc.return %2 : i64\n  }\n}\n";
    let mut ir = parse(src);
    let report = RewriteDriver::toycalc_default().run(&mut ir);
    assert!(report.converged);
    assert_eq!(report.rewrites_applied, 1);
    let printed = print(&ir);
    assert!(printed.contains("toycalc.return %0 : i64"), "{}", printed);
}

#[test]
fn mul_by_one_identity() {
    let src = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    %2 = toycalc.mul %0, %1 : i64\n    toycalc.return %2 : i64\n  }\n}\n";
    let mut ir = parse(src);
    let report = RewriteDriver::toycalc_default().run(&mut ir);
    assert!(report.converged);
    assert_eq!(report.rewrites_applied, 1);
    assert_eq!(
        print(&ir),
        "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    toycalc.return %0 : i64\n  }\n}\n"
    );
}

#[test]
fn mul_by_zero_replaces_with_zero_constant() {
    let src = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 7 : i64\n    %2 = toycalc.const 0 : i64\n    %3 = toycalc.mul %1, %2 : i64\n    toycalc.return %3 : i64\n  }\n}\n";
    let mut ir = parse(src);
    let report = RewriteDriver::toycalc_default().run(&mut ir);
    assert!(report.converged);
    // folding fires first (both operands constant), cleanup removes the dead 7
    assert_eq!(
        print(&ir),
        "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 0 : i64\n    toycalc.return %1 : i64\n  }\n}\n"
    );
}

#[test]
fn cmp_folds_to_constant() {
    let src = "builtin.module {\n  toycalc.func @f(%0: i64) -> i1 {\n    %1 = toycalc.const 1 : i64\n    %2 = toycalc.const 2 : i64\n    %3 = toycalc.cmp slt, %1, %2 : i64 -> i1\n    toycalc.return %3 : i1\n  }\n}\n";
    let mut ir = parse(src);
    let report = RewriteDriver::toycalc_default().run(&mut ir);
    assert!(report.converged);
    let printed = print(&ir);
    assert!(
        printed.contains("%1 = toycalc.const 1 : i1") && printed.contains("toycalc.return %1 : i1"),
        "{}",
        printed
    );
    assert!(verify(&ir, &registry()).is_empty());
}

#[test]
fn iteration_cap_reports_no_convergence() {
    let mut ir = parse(FOLD_SRC);
    let mut driver = RewriteDriver::new();
    driver.add_pattern(NoOpPattern);
    let report = driver.with_max_iterations(5).run(&mut ir);
    assert!(!report.converged);
    assert_eq!(report.iterations, 5);
    // 7 ops per pass (6 in the func body + the func itself), 5 passes
    assert_eq!(report.rewrites_applied, 5 * 7);
    // IR is untouched
    assert_eq!(print(&ir), FOLD_SRC);
}

#[test]
fn higher_benefit_pattern_wins() {
    let src = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 7 : i64\n    %2 = toycalc.const 0 : i64\n    %3 = toycalc.add %1, %2 : i64\n    toycalc.return %3 : i64\n  }\n}\n";
    // benefit 10 pattern keeps the right operand (the zero)
    let mut ir = parse(src);
    let mut high = RewriteDriver::new();
    high.add_pattern(AddZeroKeepLeft { benefit: 1 });
    high.add_pattern(AddZeroKeepRight { benefit: 10 });
    let report = high.run(&mut ir);
    assert!(report.converged);
    assert_eq!(
        print(&ir),
        "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 0 : i64\n    toycalc.return %1 : i64\n  }\n}\n"
    );

    // benefit 10 pattern keeps the LEFT operand (the 7)
    let mut ir = parse(src);
    let mut low = RewriteDriver::new();
    low.add_pattern(AddZeroKeepRight { benefit: 1 });
    low.add_pattern(AddZeroKeepLeft { benefit: 10 });
    low.run(&mut ir);
    assert_eq!(
        print(&ir),
        "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 7 : i64\n    toycalc.return %1 : i64\n  }\n}\n"
    );
}

#[test]
fn const_int_of_helper_detects_constants() {
    let ir = parse(FOLD_SRC);
    // find the first const (value 1)
    let mut found = None;
    for op in ir.ops_in_preorder() {
        if ir.op(op).name == "toycalc.const" {
            if found.is_none() {
                found = Some(op);
            }
        }
    }
    let const_op = found.expect("a const exists");
    let v = ir.op(const_op).results[0].clone();
    assert_eq!(const_int_of(&ir, &v), Some(1));
}
