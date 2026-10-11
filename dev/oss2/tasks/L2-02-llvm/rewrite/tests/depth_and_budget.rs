//! Depth and step-budget behaviour, including the stack-safety constraint that
//! determined the default limit.

use llvmmini::interp::{Interp, Limits, RunError};

/// Recursive forever: `f(n) = f(n) + 1`.
const FOREVER: &str = "def forever(n) forever(n) + 1; forever(0);";

/// Builds the interpreter for `src` with an explicit limit.
fn interp(src: &str, limits: Limits) -> Interp {
    let tops = llvmmini::parser::parse(src).unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    Interp::from_parts(&tops, m, limits)
}

/// Name of the single top-level expression function.
fn entry(src: &str) -> String {
    let tops = llvmmini::parser::parse(src).unwrap();
    llvmmini::interp::anon_expr_name(&tops).unwrap()
}

#[test]
fn the_default_limit_is_low_enough_for_a_test_thread() {
    // `cargo test` runs tests on ~2 MiB threads. A debug build of these
    // interpreters overflows that stack just past 512 frames, so the default
    // (256) keeps a wide margin. If this test ever starts crashing with a
    // stack overflow rather than returning an error, the default is too high
    // - or the interpreter frames got bigger.
    let name = entry(FOREVER);
    let mut i = interp(FOREVER, Limits::default());
    assert_eq!(
        i.call_ir(&name, &[]).unwrap_err(),
        RunError::CallDepthExceeded,
        "the IR interpreter must report the limit, not crash"
    );
    let mut i = interp(FOREVER, Limits::default());
    assert_eq!(
        i.call_ast(&name, &[]).unwrap_err(),
        RunError::CallDepthExceeded,
        "the AST interpreter must report the limit too"
    );
}

#[test]
fn an_explicit_tiny_limit_terminates_immediately() {
    let name = entry(FOREVER);
    let limits = Limits {
        max_depth: 3,
        max_steps: 100,
    };
    let mut i = interp(FOREVER, limits);
    assert_eq!(
        i.call_ir(&name, &[]).unwrap_err(),
        RunError::CallDepthExceeded
    );
    let mut i = interp(FOREVER, limits);
    assert_eq!(
        i.call_ast(&name, &[]).unwrap_err(),
        RunError::CallDepthExceeded
    );
}

#[test]
fn a_deep_limit_works_on_a_thread_with_a_large_stack() {
    // The default is tuned for the small test threads. On a thread with a real
    // stack, the same mechanism lets a program run much deeper -- which proves
    // the limit is a budget, not a hard-coded ceiling.
    let handle = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let limits = Limits {
                max_depth: 2_000,
                max_steps: 2_000_000,
            };
            let name = entry(FOREVER);
            let mut i = interp(FOREVER, limits);
            i.call_ir(&name, &[]).unwrap_err()
        })
        .expect("could not spawn the deep thread");
    assert_eq!(handle.join().unwrap(), RunError::CallDepthExceeded);
}

#[test]
fn the_step_budget_stops_an_infinite_loop() {
    // A step of 0 never terminates, so the loop runs until the step budget
    // stops it. This is a `for` that would otherwise never exit.
    let src = "def spin(n) for i = 0, n, 0 in i; spin(10);";
    let tops = llvmmini::parser::parse(src).unwrap();
    let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
    let limits = Limits {
        max_depth: 64,
        max_steps: 5_000,
    };

    // IR level.
    let mut i = Interp::from_parts(&tops, llvmmini::codegen::codegen("t", &tops).unwrap(), limits);
    assert_eq!(
        i.call_ir(&name, &[]).unwrap_err(),
        RunError::StepBudgetExceeded
    );

    // AST level: identical behaviour.
    let mut i = Interp::from_parts(&tops, llvmmini::codegen::codegen("t", &tops).unwrap(), limits);
    assert_eq!(
        i.call_ast(&name, &[]).unwrap_err(),
        RunError::StepBudgetExceeded
    );
}

#[test]
fn a_finite_loop_stays_well_inside_the_step_budget() {
    // Both levels finish `sum` without touching the budget.
    let src = "def sum(n) if n < 1 then 0 else n + sum(n - 1); sum(120);";
    assert_eq!(interp_and_run(src, "ir"), 7_260);
    assert_eq!(interp_and_run(src, "ast"), 7_260);
}

fn interp_and_run(src: &str, level: &str) -> i64 {
    let tops = llvmmini::parser::parse(src).unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
    let mut i = Interp::from_parts(&tops, m, Limits::default());
    if level == "ast" {
        i.call_ast(&name, &[]).unwrap()
    } else {
        i.call_ir(&name, &[]).unwrap()
    }
}

#[test]
fn deep_but_finite_recursion_agrees_on_both_levels() {
    // 120 levels is well inside the default 256 and the measured stack
    // safety margin, so both levels should agree.
    let src = "def down(n) if n < 1 then 0 else down(n - 1); down(120);";
    assert_eq!(interp_and_run(src, "ast"), 0);
    assert_eq!(interp_and_run(src, "ir"), 0);
}
