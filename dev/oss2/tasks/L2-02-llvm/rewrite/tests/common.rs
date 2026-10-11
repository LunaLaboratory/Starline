#![allow(dead_code)]
//! Shared test helpers: compile a source string and drive both interpreters.

use llvmmini::interp::{anon_expr_name, Interp, Limits};
use llvmmini::ir::Module;
use llvmmini::passmgr::PassManager;

/// A corpus of small programs that all run to completion.
///
/// Programs that cannot run (an `extern` call has no body) live in
/// [`unrunnable_corpus`] instead, so a "runs to completion" helper can iterate
/// this list without special-casing anything.
pub fn corpus() -> Vec<&'static str> {
    vec![
        "1 + 2 * 3;",
        "(1 + 2) * 3;",
        "10 / 3;",
        "7 < 9;",
        "1 - 2 - 3;",
        "var x = 5 in x * x;",
        "var a = 1, b = a + 1, c = b + 1 in a + b + c;",
        "if 0 then 111 else 222;",
        "if 3 then 111 else 222;",
        "if 2 < 3 then 10 else 20;",
        "for i = 1, 5, 1 in i * i;",
        "for i = 0, 10, 3 in i;",
        "for i = 5, 1, 1 in i;",
        "for i = 0, 5, 1 in var t = i * 2 in t;",
        "var a = 1 in var b = 2 in var c = 3 in a + b + c;",
        "def id(x) x; id(41) + 1;",
        "def add3(a, b, c) a + b + c; add3(1, 2, 3);",
        "def fib(n) if n < 2 then n else fib(n - 1) + fib(n - 2); fib(18);",
        "def fact(n) if n < 2 then 1 else n * fact(n - 1); fact(10);",
        "def gcd(a, b) if b < 1 then a else gcd(b, a - b * (a / b)); gcd(1071, 462);",
        "def nested(x) if x < 1 then 1 else if x < 2 then 2 else 3; nested(1);",
        "def loops(n) for i = 0, n, 1 in for j = 0, i, 1 in j; loops(6);",
    ]
}

/// Parses and lowers `src`, panicking with the error on failure.
pub fn module(src: &str) -> Module {
    llvmmini::driver::compile(src).unwrap_or_else(|e| panic!("compile failed: {e}"))
}

/// Looks a function up by name.
pub fn func<'a>(m: &'a Module, name: &str) -> &'a llvmmini::ir::Function {
    let idx = m
        .find(name)
        .unwrap_or_else(|| panic!("no function `{name}` in module"));
    &m.functions[idx]
}

/// Evaluates the last top-level expression on the **AST** interpreter.
pub fn ast_value(src: &str) -> i64 {
    let tops = llvmmini::parser::parse(src).unwrap();
    let module = llvmmini::codegen::codegen(src, &tops).unwrap();
    let name = anon_expr_name(&tops).expect("no top-level expression in source");
    let mut interp = Interp::from_parts(&tops, module, Limits::default());
    interp
        .call_ast(&name, &[])
        .unwrap_or_else(|e| panic!("AST run failed: {e}"))
}

/// Evaluates the last top-level expression on the **IR** interpreter, after
/// running the standard pipeline.
pub fn ir_value(src: &str) -> i64 {
    let tops = llvmmini::parser::parse(src).unwrap();
    let mut module = llvmmini::codegen::codegen(src, &tops).unwrap();
    PassManager::standard().run_to_fixpoint(&mut module, 500);
    let name = anon_expr_name(&tops).expect("no top-level expression in source");
    let mut interp = Interp::from_parts(&tops, module, Limits::default());
    interp
        .call_ir(&name, &[])
        .unwrap_or_else(|e| panic!("IR run failed: {e}"))
}

/// Evaluates on the IR interpreter **without** optimising.
pub fn ir_value_raw(src: &str) -> i64 {
    let tops = llvmmini::parser::parse(src).unwrap();
    let module = llvmmini::codegen::codegen(src, &tops).unwrap();
    let name = anon_expr_name(&tops).expect("no top-level expression in source");
    let mut interp = Interp::from_parts(&tops, module, Limits::default());
    interp
        .call_ir(&name, &[])
        .unwrap_or_else(|e| panic!("IR run failed: {e}"))
}

/// The three values that must agree: `(ast, ir_raw, ir_optimized)`.
pub fn three(src: &str) -> (i64, i64, i64) {
    let tops = llvmmini::parser::parse(src).unwrap();
    let module = llvmmini::codegen::codegen(src, &tops).unwrap();
    let name = anon_expr_name(&tops).expect("no top-level expression in source");

    let mut i_ast = Interp::from_parts(&tops, module.clone(), Limits::default());
    let a = i_ast
        .call_ast(&name, &[])
        .unwrap_or_else(|e| panic!("AST run failed: {e}"));

    let mut i_raw = Interp::from_parts(&tops, module.clone(), Limits::default());
    let b = i_raw
        .call_ir(&name, &[])
        .unwrap_or_else(|e| panic!("raw IR run failed: {e}"));

    let mut optimized = module;
    let report = PassManager::standard().run_to_fixpoint(&mut optimized, 500);
    assert!(
        report.converged,
        "pipeline did not converge for `{src}`: {report}"
    );

    let mut i_opt = Interp::from_parts(&tops, optimized, Limits::default());
    let c = i_opt
        .call_ir(&name, &[])
        .unwrap_or_else(|e| panic!("optimized IR run failed: {e}"));

    (a, b, c)
}
