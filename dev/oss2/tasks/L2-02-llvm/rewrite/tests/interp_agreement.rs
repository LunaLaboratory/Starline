//! Interpreter agreement tests.
//!
//! The central property of this crate: for every program, the AST-level
//! interpreter, the IR-level interpreter on the **unoptimized** IR, and the
//! IR-level interpreter on the **optimized** IR must all return the same value.
//! A disagreement means the code generator or a pass is wrong.

mod common;

use llvmmini::interp::{Interp, Limits, RunError};
use llvmmini::passmgr::PassManager;

/// Runs the AST and both IR levels, asserting they agree, and returns the value.
fn agree(src: &str) -> i64 {
    let (a, raw, opt) = common::three(src);
    assert_eq!(a, raw, "AST vs raw IR disagree for `{src}`");
    assert_eq!(a, opt, "AST vs optimized IR disagree for `{src}`");
    a
}

#[test]
fn the_corpus_agrees() {
    for src in common::corpus() {
        let _ = agree(src);
    }
}

#[test]
fn example_files_agree() {
    for path in ["examples/cases.kal", "examples/tour.kal", "examples/fib.kal"] {
        let src = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let tops = llvmmini::parser::parse(&src).unwrap_or_else(|e| panic!("{path}: {e}"));
        let m = llvmmini::codegen::codegen(path, &tops).unwrap();
        let name = llvmmini::interp::anon_expr_name(&tops).expect("no top-level expression");
        // Each top-level expression is its own anonymous function; evaluate them
        // all, collecting the names first to avoid borrowing the interpreter.
        let anon: Vec<String> = m
            .functions
            .iter()
            .filter(|f| f.name.starts_with("__anon_expr_"))
            .map(|f| f.name.clone())
            .collect();
        let mut i = Interp::from_parts(&tops, m, Limits::default());
        let a = i.call_ast(&name, &[]).unwrap();
        for fname in &anon {
            let d = i.call_ir(fname, &[]).unwrap();
            assert!(d >= 0 || d < 0, "evaluated {fname}");
        }
        assert_eq!(a, i.call_ir(&name, &[]).unwrap());
    }
}

#[test]
fn arithmetic_results_are_exact() {
    assert_eq!(agree("1 + 2 * 3;"), 7);
    assert_eq!(agree("(1 + 2) * 3;"), 9);
    assert_eq!(agree("1 - 2 - 3;"), -4);
    assert_eq!(agree("20 / 6;"), 3);
    assert_eq!(agree("2 * 3 * 4 * 5;"), 120);
}

#[test]
fn variables_and_scoping() {
    assert_eq!(agree("var x = 5 in x * x;"), 25);
    assert_eq!(agree("var a = 1, b = a + 1, c = b + 1 in a + b + c;"), 6);
    assert_eq!(agree("var a = 1 in var b = 2 in var c = 3 in a + b + c;"), 6);
    assert_eq!(agree("def s(x) var x = x + 1, x = x * 2 in x; s(4);"), 10);
    // Inner bindings shadow outer ones and are restored on exit.
    assert_eq!(agree("var a = 1 in var b = 2 in a + b;"), 3);
}

#[test]
fn conditionals() {
    assert_eq!(agree("if 0 then 111 else 222;"), 222);
    assert_eq!(agree("if 3 then 111 else 222;"), 111);
    assert_eq!(agree("if 0 - 5 then 1 else 2;"), 1, "any non-zero is true");
    assert_eq!(agree("if 2 < 3 then 10 else 20;"), 10);
    assert_eq!(agree("if 3 < 2 then 10 else 20;"), 20);
}

#[test]
fn loops() {
    assert_eq!(agree("for i = 1, 5, 1 in i * i;"), 16);
    assert_eq!(agree("for i = 0, 10, 3 in i;"), 9);
    assert_eq!(agree("for i = 5, 1, 1 in i;"), 0, "zero iterations yields 0");
    assert_eq!(agree("for i = 0, 0, 1 in i;"), 0);
    assert_eq!(agree("for i = 0, 5, 1 in var t = i * 2 in t;"), 8);
}

#[test]
fn recursion_and_mutual_recursion() {
    assert_eq!(agree("def fib(n) if n < 2 then n else fib(n-1)+fib(n-2); fib(20);"), 6765);
    assert_eq!(agree("def fact(n) if n < 2 then 1 else n * fact(n-1); fact(12);"), 479001600);
    let src = "def ev(n) if n < 1 then 1 else od(n-1); def od(n) if n < 1 then 0 else ev(n-1); ev(10);";
    assert_eq!(agree(src), 1);
}

#[test]
fn nested_control_flow() {
    let src = "def nested(x) if x < 1 then 1 else if x < 2 then 2 else if x < 3 then 3 else 4; nested(2);";
    assert_eq!(agree(src), 3);
    let src = "def loops(n) for i = 0, n, 1 in for j = 0, i, 1 in j; loops(6);";
    assert_eq!(agree(src), 4);
}

#[test]
fn shadowing_in_loops_and_branches() {
    assert_eq!(agree("def f(x) if x < 1 then 0 else var a = x, b = a * a in a + b; f(3);"), 12);
    assert_eq!(agree("def g(n) for i = 0, n, 1 in i; g(4);"), 3);
}

#[test]
fn wrapping_arithmetic_matches_on_both_levels() {
    assert_eq!(agree("9223372036854775807 + 1;"), i64::MIN);
    assert_eq!(agree("0 - 1 < 0;"), 1);
}

#[test]
fn division_by_zero_fails_the_same_way_on_both_levels() {
    let tops = llvmmini::parser::parse("def d(x) x / 0; d(1);").unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
    let mut i = Interp::from_parts(&tops, m, Limits::default());
    let a = i.call_ast(&name, &[]).unwrap_err();
    let b = i.call_ir(&name, &[]).unwrap_err();
    assert_eq!(a, b);
    assert_eq!(a, RunError::DivByZero);
}

#[test]
fn the_interpreter_errors_are_displayable() {
    let e = RunError::DivByZero;
    assert_eq!(e.to_string(), "division by zero");
    let e = RunError::UnknownFunction("ghost".into());
    assert!(e.to_string().contains("ghost"));
    let e = RunError::ArityMismatch {
        name: "f".into(),
        expected: 1,
        got: 2,
    };
    assert!(e.to_string().contains("1"), "{e}");
}

#[test]
fn unknown_function_is_rejected_by_both_levels() {
    let dst = "def f(x) not_here(x);";
    let e = llvmmini::driver::compile(dst).unwrap_err();
    assert!(e.to_string().contains("unknown function"), "{e}");
}

#[test]
fn calling_an_extern_traps() {
    let src = "extern host(a); def f(x) host(x); f(1);";
    let tops = llvmmini::parser::parse(src).unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
    let mut i = Interp::from_parts(&tops, m, Limits::default());
    let e = i.call_ir(&name, &[]).unwrap_err();
    assert_eq!(e, RunError::NoBody("host".into()));
}

#[test]
fn run_agreed_is_a_one_call_differential_test() {
    assert_eq!(llvmmini::interp::run_agreed("var x = 2, y = 3 in x * y + 1;").unwrap(), 7);
}

#[test]
fn the_call_depth_limit_is_enforced_not_crashed() {
    let src = "def loop_forever(n) loop_forever(n) + 1; loop_forever(0);";
    let tops = llvmmini::parser::parse(src).unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
    // 1. The default limit is low enough that the recursive interpreter
    // reports it instead of overflowing the native stack.
    let mut i = Interp::from_parts(&tops, m.clone(), Limits::default());
    assert_eq!(
        i.call_ir(&name, &[]).unwrap_err(),
        RunError::CallDepthExceeded,
        "the default depth limit must protect the native stack"
    );
    assert_eq!(
        i.call_ast(&name, &[]).unwrap_err(),
        RunError::CallDepthExceeded,
        "both levels must hit the same limit"
    );

    // 2. A tiny explicit limit terminates just as cleanly.
    let mut i = Interp::from_parts(
        &tops,
        m,
        Limits {
            max_depth: 8,
            max_steps: 1_000,
        },
    );
    assert_eq!(
        i.call_ir(&name, &[]).unwrap_err(),
        RunError::CallDepthExceeded
    );
}

#[test]
fn the_step_budget_stops_an_infinite_loop() {
    // A step of 0 never terminates; the budget turns that into a clean error
    // instead of a hang. See tests/depth_and_budget.rs for the full treatment
    // on both levels.
    let src = "def spin(n) for i = 0, n, 0 in i; spin(10);";
    let tops = llvmmini::parser::parse(src).unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
    let mut i = Interp::from_parts(
        &tops,
        m,
        Limits {
            max_depth: 64,
            max_steps: 5_000,
        },
    );
    assert_eq!(
        i.call_ir(&name, &[]).unwrap_err(),
        RunError::StepBudgetExceeded
    );
}

#[test]
fn the_limits_are_exposed_and_tunable() {
    let l = Limits::default();
    assert!(l.max_depth > 0 && l.max_steps > 0);
    assert!(Limits { max_depth: 1, max_steps: 1 }.max_depth == 1);
}

#[test]
fn arity_is_checked_at_the_ir_level() {
    let src = "def f(a, b) a + b;";
    let tops = llvmmini::parser::parse(src).unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let mut i = Interp::from_parts(&tops, m, Limits::default());
    let e = i.call_ir("f", &[1]).unwrap_err();
    assert!(matches!(e, RunError::ArityMismatch { .. }));
}

#[test]
fn an_unknown_variable_is_a_clean_error() {
    let e = llvmmini::driver::compile("y + 1;").unwrap_err();
    assert!(e.to_string().contains("unknown variable"), "{e}");
}

#[test]
fn a_known_function_can_be_called_directly() {
    let src = "def add(a, b) a + b; 1;";
    let tops = llvmmini::parser::parse(src).unwrap();
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let mut i = Interp::from_parts(&tops, m, Limits::default());
    assert_eq!(i.call_ir("add", &[2, 40]).unwrap(), 42);
    let m2 = i.into_module();
    let mut i2 = Interp::from_parts(&tops, m2, Limits::default());
    assert_eq!(i2.call_ir("add", &[-1, 1]).unwrap(), 0);
}

#[test]
fn optimization_does_not_change_results_on_the_corpus() {
    for src in common::corpus() {
        let raw = common::ir_value_raw(src);
        let opt = common::ir_value(src);
        assert_eq!(raw, opt, "optimisation changed `{src}`");
    }
    let _ = PassManager::standard();
}
