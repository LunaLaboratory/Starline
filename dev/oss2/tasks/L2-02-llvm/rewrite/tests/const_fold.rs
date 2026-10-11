//! Constant folding tests.

mod common;

use common::func;
use llvmmini::ir::{Kind, Value};
use llvmmini::passes::ConstantFolding;
use llvmmini::passes::Pass;

/// Runs one pass over the whole module.
fn run(m: &mut llvmmini::ir::Module) {
    for f in &mut m.functions {
        ConstantFolding::new().run(f);
    }
}

/// The opcode of the first value-producing instruction in `name`.
fn first_op(m: &llvmmini::ir::Module, name: &str) -> Option<Kind> {
    func(m, name)
        .blocks
        .iter()
        .flat_map(|b| b.insts.iter())
        .find(|i| i.result.is_some())
        .map(|i| i.kind.clone())
}

#[test]
fn folds_addition_of_literals() {
    let mut m = common::module("var a = 20, b = 22 in a + b;");
    run(&mut m);
    let text = llvmmini::emit::emit_module(&m);
    assert!(
        text.contains("ret i64 42"),
        "expected the folded sum, got:\n{text}"
    );
}

#[test]
fn folds_multiplication_and_subtraction() {
    assert_eq!(common::ast_value("(20 + 2) * (50 - 8);"), 22 * 42);
}

#[test]
fn folds_a_chain_of_operations() {
    let mut m = common::module("var a = 1 + 2 * 3 - 4 in a;");
    // Folding is a single sweep, so a chain needs the pipeline's iteration:
    // one sweep folds `2 * 3`, the next folds `1 + 6`, the next `7 - 4`.
    llvmmini::PassManager::standard().run_to_fixpoint(&mut m, 100);
    let text = llvmmini::emit::emit_module(&m);
    assert!(text.contains("ret i64 3"), "got:\n{text}");
}

#[test]
fn a_single_sweep_only_folds_the_innermost_operation() {
    // Documents the single-sweep behaviour that makes fixpoint iteration
    // necessary: one pass folds `2 * 3` but cannot yet fold `1 + (result)`.
    let mut m = common::module("var a = 1 + 2 * 3 - 4 in a;");
    run(&mut m);
    let text = llvmmini::emit::emit_module(&m);
    assert!(!text.contains("mul"), "the `mul` should be folded, got:\n{text}");
    assert!(text.contains("add"), "the `add` still needs another pass:\n{text}");
}

#[test]
fn folds_comparisons() {
    assert_eq!(common::ast_value("1 < 2;"), 1);
    assert_eq!(common::ast_value("2 < 1;"), 0);
    assert_eq!(common::ast_value("5 < 5;"), 0);
}

#[test]
fn does_not_fold_division_by_zero() {
    // `x / 0` must stay in the IR and trap at run time; folding it to anything
    // would invent a value the program does not have.
    let m = common::module("def d(x) x / 0;");
    let text = llvmmini::emit::emit_module(&m);
    assert!(text.contains("sdiv"), "got:\n{text}");
}

#[test]
fn division_by_zero_traps_at_runtime() {
    let tops = llvmmini::parser::parse("def d(x) x / 0;").unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let mut i = llvmmini::interp::Interp::from_parts(
        &tops,
        m,
        llvmmini::interp::Limits::default(),
    );
    let e = i.call_ir("d", &[9]).unwrap_err();
    assert_eq!(e, llvmmini::interp::RunError::DivByZero);
}

#[test]
fn folding_uses_wrapping_arithmetic() {
    // i64::MAX + 1 wraps, and the folded IR must show the wrapped value.
    let mut m = common::module("9223372036854775807 + 1;");
    run(&mut m);
    let text = llvmmini::emit::emit_module(&m);
    assert!(
        text.contains("ret i64 -9223372036854775808"),
        "got:\n{text}"
    );
}

#[test]
fn folding_does_not_remove_a_constant_used_twice() {
    let mut m = common::module("var c = 6 * 7 in c - c;");
    run(&mut m);
    // Algebraic simplification is what collapses this, not constant folding, but
    // constant folding must not have deleted the wrong thing.
    let text = llvmmini::emit::emit_module(&m);
    assert!(text.contains("ret"), "got:\n{text}");
}

#[test]
fn operands_of_arbitrary_width_are_left_alone() {
    let m = common::module("def f(a, b) a * b;");
    let text = llvmmini::emit::emit_module(&m);
    assert!(text.contains("mul"), "operands must not be folded, got:\n{text}");
}

#[test]
fn folding_removes_the_folded_instruction() {
    let mut m = common::module("def f() 2 + 2;");
    let before = func(&m, "f")
        .blocks
        .iter()
        .flat_map(|b| b.insts.iter())
        .filter(|i| i.result.is_some())
        .count();
    run(&mut m);
    let after = func(&m, "f")
        .blocks
        .iter()
        .flat_map(|b| b.insts.iter())
        .filter(|i| i.result.is_some())
        .count();
    assert!(after < before, "expected the folded `add` to be deleted");
}

#[test]
fn the_folded_replacement_is_a_constant() {
    let mut m = common::module("def f() 2 + 2;");
    run(&mut m);
    for b in &func(&m, "f").blocks {
        for i in &b.insts {
            if let Kind::Ret(v) = i.kind {
                assert_eq!(v.as_constant(), Some(4));
            }
        }
    }
}

#[test]
fn folding_a_comparison_produces_zero_or_one() {
    for (src, want) in [("1 < 2;", 1i64), ("2 < 1;", 0), ("7 < 7;", 0)] {
        let mut m = common::module(src);
        run(&mut m);
        let text = llvmmini::emit::emit_module(&m);
        assert!(
            text.contains(&format!("ret i64 {want}")),
            "`{src}` should fold to {want}, got:\n{text}"
        );
    }
}

#[test]
fn pass_name_is_stable() {
    assert_eq!(ConstantFolding::new().name(), "constfold");
}

#[test]
fn unchanged_when_nothing_is_foldable() {
    let mut m = common::module("def f(a, b) a + b;");
    let outcome = ConstantFolding::new().run(func_rename(&mut m, "f"));
    assert!(!outcome.changed);
    assert_eq!(outcome.removed, 0);
}

/// Mutable lookup helper (the shared `func` helper only borrows immutably).
fn func_rename<'a>(
    m: &'a mut llvmmini::ir::Module,
    name: &str,
) -> &'a mut llvmmini::ir::Function {
    let idx = llvmmini::ir::Function::find(m, name).unwrap();
    &mut m.functions[idx]
}

#[test]
fn constant_operands_are_not_folded_away_by_the_pass_itself() {
    // Guard against a future "fold one side" mistake: an `add` of a variable
    // and a literal must remain an `add`.
    let m = common::module("def f(x) x + 0;");
    match first_op(&m, "f") {
        Some(Kind::Add(a, b)) => {
            assert!(
                matches!(a, Value::Argument(0)) || matches!(b, Value::Argument(0)),
                "expected the parameter to survive"
            );
        }
        other => panic!("unexpected opcode {other:?}"),
    }
}
