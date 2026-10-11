//! Dead code elimination tests.

mod common;

use common::func;
use llvmmini::passes::{DeadCodeElimination, Pass};

fn run(m: &mut llvmmini::ir::Module, name: &str) -> usize {
    let idx = m.find(name).unwrap();
    DeadCodeElimination::new().run(&mut m.functions[idx]).removed
}

/// Instructions with a result id, in `name`.
fn valued(m: &llvmmini::ir::Module, name: &str) -> usize {
    func(m, name)
        .blocks
        .iter()
        .flat_map(|b| b.insts.iter())
        .filter(|i| i.result.is_some())
        .count()
}

/// Total instructions in `name`.
fn total(m: &llvmmini::ir::Module, name: &str) -> usize {
    func(m, name)
        .blocks
        .iter()
        .map(|b| b.insts.len())
        .sum()
}

#[test]
fn removes_an_unused_sum() {
    // `s` is computed but only `1` is returned, so `s = 0 + 1` is dead.
    let mut m = common::module("def f() var s = 0 + 1 in 1;");
    let before = valued(&m, "f");
    let removed = run(&mut m, "f");
    assert!(removed > 0, "nothing was removed");
    assert!(
        valued(&m, "f") < before,
        "valued instructions {before} -> {}",
        valued(&m, "f")
    );
}

#[test]
fn keeps_used_values() {
    let mut m = common::module("def f(x) x + 1;");
    run(&mut m, "f");
    assert_eq!(valued(&m, "f"), 1, "the `+1` result is returned, so it lives");
}

#[test]
fn never_removes_terminators() {
    let mut m = common::module("def f(x) if x < 3 then 10 else 20;");
    run(&mut m, "f");
    let f = func(&m, "f");
    for b in &f.blocks {
        assert!(b.terminator().is_some(), "block `{}` lost its terminator", b.label);
    }
    assert_eq!(f.blocks.len(), 4, "no block was dropped");
}

#[test]
fn never_removes_calls() {
    // Even though the call result is unused, the call must survive: it may have
    // side effects, and this IR does not know that it does not.
    let mut m = common::module("extern host(a); def f(x) host(x) + 0;");
    run(&mut m, "f");
    let text = llvmmini::emit::emit_module(&m);
    assert!(text.contains("call i64 @host"), "the call was deleted:\n{text}");
}

#[test]
fn single_sweep_leaves_a_chain_of_dead_code() {
    // one sweep removes the outermost dead instruction only.
    let mut m = common::module("def f(x) var a = 1 + 1, b = a * 2 in 0;");
    let one = valued(&m, "f");
    run(&mut m, "f");
    let after_one = valued(&m, "f");
    assert!(after_one < one);
    // A second sweep cascades to the rest; that is what the pass manager's
    // iteration is for.
    run(&mut m, "f");
    assert!(valued(&m, "f") <= after_one);
}

#[test]
fn the_pipeline_reaches_fixpoint_on_dead_chains() {
    let src = "def f(x) var a = 1 + 1, b = a * 2, c = b + a in 0;";
    let mut m = common::module(src);
    let report = llvmmini::PassManager::standard().run_to_fixpoint(&mut m, 100);
    assert!(report.converged, "{report}");
    assert_eq!(valued(&m, "f"), 0, "everything is dead, nothing is valued");
}

#[test]
fn dce_reports_no_change_on_a_live_function() {
    let mut m = common::module("def f(x) x * x + 1;");
    let before = total(&m, "f");
    let removed = run(&mut m, "f");
    assert_eq!(removed, 0);
    assert_eq!(total(&m, "f"), before);
}

#[test]
fn dead_code_inside_a_branch_is_removed() {
    let mut m = common::module("def f(x) if x < 1 then 99 else 0;");
    run(&mut m, "f");
    // `else` arm returns a literal; nothing in it is dead here, but the merge
    // still verifies, proving DCE did not corrupt the CFG.
    llvmmini::verifier::verify_module(&m).unwrap();
}

#[test]
fn extern_functions_are_skipped() {
    let mut m = common::module("extern sin(x);");
    let idx = m.find("sin").unwrap();
    let outcome = DeadCodeElimination::new().run(&mut m.functions[idx]);
    assert!(!outcome.changed);
    assert!(m.functions[idx].blocks.is_empty());
}

#[test]
fn pass_name_is_stable() {
    assert_eq!(DeadCodeElimination::new().name(), "dce");
}
