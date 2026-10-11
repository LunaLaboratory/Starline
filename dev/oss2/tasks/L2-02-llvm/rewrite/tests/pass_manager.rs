//! Pass manager tests: ordering, reports, and fixpoint behaviour.

mod common;

use llvmmini::passes::{ConstantFolding, DeadCodeElimination};
use llvmmini::passmgr::PassManager;

#[test]
fn standard_pipeline_is_the_three_passes_in_order() {
    let pm = PassManager::standard();
    assert_eq!(pm.names(), vec!["constfold", "simplify", "dce"]);
    assert_eq!(pm.len(), 3);
    assert!(!pm.is_empty());
}

#[test]
fn passes_report_which_functions_they_changed() {
    let mut m = common::module("def a(x) x + 0; def b(y) y * 1; def c(z) z;");
    let pm = PassManager::standard();
    let reports = pm.run_once(&mut m);
    assert_eq!(reports.len(), 3);
    assert_eq!(reports[0].name, "constfold");
    // All three functions are eligible; at least one is transformed.
    assert!(reports.iter().any(|r| r.changed > 0));
}

#[test]
fn report_display_is_readable() {
    let mut m = common::module("def f(x) x + 0;");
    let pm = PassManager::standard();
    let reports = pm.run_once(&mut m);
    let text = reports[0].to_string();
    assert!(text.contains("constfold"), "{text}");
}

#[test]
fn run_once_does_not_iterate() {
    // `1 + 2 * 3 - 4` folds bottom-up, so it needs three constant-folding
    // sweeps; `run_once` stops after the first and leaves the rest.
    let mut m = common::module("def f(x) var a = 1 + 2 * 3 - 4 in 0;");
    let pm = PassManager::standard();
    pm.run_once(&mut m);
    let after_one = llvmmini::emit::emit_module(&m);
    assert!(
        after_one.contains("add i64") || after_one.contains("sub i64"),
        "one sweep should not fold the whole chain:\n{after_one}"
    );
    // To fixpoint, it does.
    let report = pm.run_to_fixpoint(&mut m, 100);
    assert!(report.converged, "{report}");
    let after_fixpoint = llvmmini::emit::emit_module(&m);
    assert!(
        !after_fixpoint.contains("add i64") && !after_fixpoint.contains("sub i64"),
        "fixpoint should fold the whole chain:\n{after_fixpoint}"
    );
}

#[test]
fn fixpoint_reports_convergence() {
    let mut m = common::module("def f(x) var a = 1 + 1, b = a * 2 in 0;");
    let pm = PassManager::standard();
    let report = pm.run_to_fixpoint(&mut m, 100);
    assert!(report.converged);
    assert!(report.iterations >= 1);
    assert!(report.total_removed > 0);
}

#[test]
fn fixpoint_report_describes_the_pipeline() {
    let mut m = common::module("def f(x) x + 0;");
    let pm = PassManager::standard();
    let report = pm.run_to_fixpoint(&mut m, 100);
    let text = report.to_string();
    assert!(text.contains("constfold, simplify, dce"), "{text}");
    assert!(text.contains("fixpoint"), "{text}");
}

#[test]
fn a_stable_module_converges_after_one_traversal() {
    let mut m = common::module("def f(a, b) a * b + 1;");
    let pm = PassManager::standard();
    let report = pm.run_to_fixpoint(&mut m, 100);
    assert_eq!(report.iterations, 1);
    assert_eq!(report.total_removed, 0);
    assert!(report.converged);
}

#[test]
fn the_iteration_cap_is_honoured() {
    let mut m = common::module("def f(x) x + 0;");
    let pm = PassManager::standard();
    let report = pm.run_to_fixpoint(&mut m, 1);
    assert!(!report.converged, "a cap of 1 must stop before fixpoint");
    assert_eq!(report.iterations, 1);
}

#[test]
fn custom_pipelines_are_supported() {
    let mut m = common::module("def f(x) x * 0;");
    let pm = PassManager::new().with(DeadCodeElimination::new());
    assert_eq!(pm.names(), vec!["dce"]);
    pm.run_to_fixpoint(&mut m, 10);
    // `x * 0` is not removed without `simplify`, and its result is returned, so
    // it stays either way.
    assert_eq!(pm.len(), 1);
}

#[test]
fn adding_passes_works_builder_style_and_mutably() {
    let mut pm = PassManager::new();
    pm.add(ConstantFolding::new());
    assert_eq!(pm.len(), 1);
    let pm2 = PassManager::new().with(ConstantFolding::new()).with(DeadCodeElimination::new());
    assert_eq!(pm2.len(), 2);
    assert_eq!(pm2.names(), vec!["constfold", "dce"]);
}

#[test]
fn passes_skip_extern_functions() {
    let mut m = common::module("extern sin(x);");
    let pm = PassManager::standard();
    let reports = pm.run_once(&mut m);
    for r in reports {
        assert_eq!(r.changed, 0, "`{}` touched an extern", r.name);
    }
    assert!(m.functions[0].blocks.is_empty());
}

#[test]
fn optimization_preserves_the_result() {
    // The real contract: after the pipeline, the value is unchanged.
    let src = "def f(n) var a = n * 1, b = a + 0 in a + b; f(21);";
    let raw = common::ir_value_raw(src);
    let opt = common::ir_value(src);
    assert_eq!(raw, opt);
    assert_eq!(opt, 42);
}

#[test]
fn zero_iteration_cap_means_no_cap() {
    let mut m = common::module("def f(x) x + 0;");
    let pm = PassManager::standard();
    let report = pm.run_to_fixpoint(&mut m, 0);
    assert!(report.converged);
}

#[test]
fn the_trace_lists_every_changing_traversal() {
    let mut m = common::module("def f(x) var a = 1 + 1, b = a * 2 in 0;");
    let pm = PassManager::standard();
    let report = pm.run_to_fixpoint(&mut m, 100);
    assert!(!report.trace.is_empty());
    for entry in &report.trace {
        assert_eq!(entry.changed, 1, "only `f` should change");
    }
}

#[test]
fn default_manager_matches_standard() {
    assert_eq!(PassManager::default().names(), PassManager::standard().names());
}
