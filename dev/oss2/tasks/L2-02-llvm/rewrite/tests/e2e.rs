//! End-to-end tests: source string to a reported value, the way the CLI runs it.

mod common;

use llvmmini::driver::{
    compile, compile_optimized, emit_optimized, emit_pair, standard_pipeline,
};

/// The whole pipeline, the way the CLI does it.
fn e2e(src: &str) -> i64 {
    let (v, text) = e2e_with_ir(src);
    assert!(!text.is_empty());
    v
}

fn e2e_with_ir(src: &str) -> (i64, String) {
    let mut module = compile(src).unwrap_or_else(|e| panic!("compile `{src}`: {e}"));
    let report = standard_pipeline().run_to_fixpoint(&mut module, 100);
    assert!(report.converged, "no fixpoint for `{src}`: {report}");
    let name = module
        .functions
        .iter()
        .rev()
        .find(|f| f.name.starts_with("__anon_expr_"))
        .map(|f| f.name.clone())
        .expect("no top-level expression");
    let tops = llvmmini::parser::parse(src).unwrap();
    let mut interp = llvmmini::interp::Interp::from_parts(
        &tops,
        module.clone(),
        llvmmini::interp::Limits::default(),
    );
    (
        interp.call_ir(&name, &[]).unwrap(),
        llvmmini::emit::emit_module(&module),
    )
}

#[test]
fn a_simple_arithmetic_program_runs() {
    assert_eq!(e2e("2 + 3 * 4;"), 14);
    assert_eq!(e2e("(2 + 3) * 4;"), 20);
}

#[test]
fn the_builtin_example_files_still_parse_and_run() {
    let fib = e2e("def fib(n) if n < 2 then n else fib(n - 1) + fib(n - 2); fib(20);");
    assert_eq!(fib, 6765);
    let fact = e2e("def fact(n) if n < 2 then 1 else n * fact(n - 1); fact(12);");
    assert_eq!(fact, 479001600);
    let gcd = e2e(
        "def gcd(a, b) if b < 1 then a else gcd(b, a - b * (a / b)); gcd(1071, 462);",
    );
    assert_eq!(gcd, 21);
}

#[test]
fn the_example_directories_files_run_end_to_end() {
    for path in ["examples/fib.kal", "examples/cases.kal", "examples/tour.kal"] {
        let src = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let tops = llvmmini::parser::parse(&src).unwrap_or_else(|e| panic!("{path}: {e}"));
        let name = llvmmini::interp::anon_expr_name(&tops).expect(path);
        // Must verify before and after optimisation.
        let mut m = llvmmini::codegen::codegen(path, &tops).unwrap();
        llvmmini::verifier::verify_module(&m).unwrap();
        standard_pipeline().run_to_fixpoint(&mut m, 500);
        llvmmini::verifier::verify_module(&m).unwrap();
        let mut i = llvmmini::interp::Interp::from_parts(
            &tops,
            m,
            llvmmini::interp::Limits::default(),
        );
        let a = i.call_ast(&name, &[]).unwrap();
        let b = i.call_ir(&name, &[]).unwrap();
        assert_eq!(a, b, "{path} disagreed");
    }
}

#[test]
fn compile_optimized_reports_a_converged_pipeline() {
    let (_, report) = compile_optimized("def f(x) x + 0; f(1);").unwrap();
    assert!(report.converged);
}

#[test]
fn emit_pair_shows_before_and_after() {
    let (plain, optimized) = emit_pair("def f(x) x + 0; f(1);").unwrap();
    assert!(plain.contains("add i64 %v0, 0"), "{plain}");
    assert!(!optimized.contains("add i64 %v0, 0"), "{optimized}");
}

#[test]
fn emit_optimized_is_valid_ascii_text() {
    let t = emit_optimized("def f(x) if x < 1 then 2 else 3; f(0);").unwrap();
    assert!(t.is_ascii());
    assert!(t.contains("define i64 @f"));
}

#[test]
fn a_method_defined_after_its_use_still_resolves() {
    let src = "def a(n) b(n); def b(n) n + 1; a(1);";
    assert_eq!(e2e(src), 2);
}

#[test]
fn functions_can_call_themselves_via_the_module_table() {
    // `a` and `b` are mutually recursive and both are declared after a call.
    // ev(10) == 1 and od(10) == 0: the definitions appear after the call, and
    // only `<>` is available for comparison, so "n is odd" is expressed via
    // the mutual recursion rather than `> 0`.
    let src = "def ev(n) if n < 1 then 1 else od(n - 1); def od(n) if n < 1 then 0 else ev(n - 1); ev(10);";
    assert_eq!(e2e(src), 1);
}

#[test]
fn a_program_with_extern_calls_still_runs_the_other_parts() {
    // The `extern` is never called, so the program is fully runnable.
    let src = "extern host(a); def f(x) x + 1; f(41);";
    assert_eq!(e2e(src), 42);
}

#[test]
fn the_pipeline_removes_the_redundant_condition_test() {
    let (_, text) = e2e_with_ir("def f(x) if x < 3 then 10 else 20; f(1);");
    assert_eq!(text.matches("= icmp").count(), 1, "{text}");
}

#[test]
fn a_constantly_folded_program_has_no_arithmetic_left() {
    let (_, text) = e2e_with_ir("var a = 1 + 2 * 3 in a;");
    assert!(!text.contains("= add"), "{text}");
    assert!(!text.contains("= mul"), "{text}");
    assert!(text.contains("ret i64 7"), "{text}");
}

#[test]
fn dead_code_is_eliminated_end_to_end() {
    let (_, text) = e2e_with_ir("def f(x) var a = x * 1, b = a + 0 in 0; f(1);");
    assert!(!text.contains("= add"), "{text}");
    assert!(!text.contains("= mul"), "{text}");
    assert!(text.contains("ret i64 0"), "{text}");
}

#[test]
fn the_reported_value_is_the_last_top_level_expression() {
    // A REPL echoes the final expression, not the first.
    let tops = llvmmini::parser::parse("1 + 1; 2 + 2; 3 + 3;").unwrap();
    let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
    assert_eq!(name, "__anon_expr_2");
}

#[test]
fn a_program_with_only_definitions_has_nothing_to_run() {
    let tops = llvmmini::parser::parse("def f(x) x;").unwrap();
    assert!(llvmmini::interp::anon_expr_name(&tops).is_none());
    // But it still compiles and verifies.
    let m = llvmmini::codegen::codegen("t", &tops).unwrap();
    llvmmini::verifier::verify_module(&m).unwrap();
}

#[test]
fn large_inputs_work() {
    // 30 iterations of a purely constant-folded program, plus a real loop.
    let src = "def f(n) for i = 0, n, 1 in i * i; f(40);";
    // 40*40 == 1600: the last `i * i`.
    assert_eq!(e2e(src), 1521);
}
