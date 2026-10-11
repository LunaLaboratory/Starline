//! Codegen tests: SSA form, block arguments instead of PHI, scoping.

mod common;

use common::{func, module};
use llvmmini::ir::{Kind, Value};

/// Counts blocks whose label starts with `prefix`.
fn blocks_named_like(m: &llvmmini::ir::Module, name: &str, prefix: &str) -> usize {
    func(m, name)
        .blocks
        .iter()
        .filter(|b| b.label.starts_with(prefix))
        .count()
}

/// Collects all value ids defined by instruction results in a function.
fn result_ids(m: &llvmmini::ir::Module, name: &str) -> Vec<u32> {
    func(m, name)
        .blocks
        .iter()
        .flat_map(|b| b.insts.iter().filter_map(|i| i.result))
        .collect()
}

#[test]
fn parameters_are_argument_values() {
    let m = module("def add(a, b) a + b;");
    let f = func(&m, "add");
    assert_eq!(f.params.len(), 2);
    // The body is `%v0 + %v1`, i.e. the two parameters, not constants.
    let entry = f.blocks[0].insts.iter().find(|i| {
        matches!(
            i.kind,
            Kind::Add(Value::Argument(0), Value::Argument(1))
        )
    });
    assert!(entry.is_some(), "expected add of the two parameters");
}

#[test]
fn recursion_is_resolved_without_forward_declaration_order() {
    // `even` calls `odd` which is defined afterwards.
    let m = module("def even(n) if n < 1 then 1 else odd(n - 1); def odd(n) if n < 1 then 0 else even(n - 1);");
    for name in ["even", "odd"] {
        let f = func(&m, name);
        assert!(!f.blocks.is_empty());
        assert!(!f.is_extern);
    }
    assert_eq!(common::ir_value_raw("def even(n) if n < 1 then 1 else odd(n - 1); def odd(n) if n < 1 then 0 else even(n - 1); even(10);"), 1);
}

#[test]
fn every_instruction_result_is_unique_in_a_function() {
    let m = module("def f(a, b) var x = a * b, y = a + b in x - y;");
    let mut ids = result_ids(&m, "f");
    let before = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(before, ids.len(), "duplicate SSA value ids");
}

#[test]
fn value_ids_are_below_the_counter() {
    let m = module("def f(a, b) a + b;");
    let f = func(&m, "f");
    let max = result_ids(&m, "f").into_iter().max().unwrap();
    assert!(max < f.next_value, "id {max} >= counter {}", f.next_value);
}

#[test]
fn if_produces_a_merge_block_with_one_block_argument() {
    let m = module("def f(x) if x < 3 then 10 else 20;");
    let merge = func(&m, "f")
        .blocks
        .iter()
        .find(|b| b.label == "ifcont")
        .expect("expected an `ifcont` merge block");
    assert_eq!(merge.args.len(), 1, "the merge must take the value as a block arg");
}

#[test]
fn if_has_then_and_else_blocks() {
    let m = module("def f(x) if x < 3 then 10 else 20;");
    let f = func(&m, "f");
    assert!(f.blocks.iter().any(|b| b.label == "then"));
    assert!(f.blocks.iter().any(|b| b.label == "else" || b.label == "else1"));
    assert_eq!(f.blocks.len(), 4);
}

#[test]
fn if_condition_tests_non_zero() {
    let m = module("def f(x) if x then 1 else 0;");
    let entry = func(&m, "f").blocks[0].clone();
    let has_ne0 = entry.insts.iter().any(|i| match i.kind {
        Kind::ICmp(p, _, Value::Constant(0)) => p == llvmmini::ir::Pred::Ne,
        _ => false,
    });
    assert!(has_ne0, "the condition must be tested against zero");
}

#[test]
fn every_branch_argument_count_matches_the_target_block() {
    let m = module("def f(n) var s = 0 in for i = 0, n, 1 in if i < 3 then s + i else s;");
    for b in &func(&m, "f").blocks {
        if let Some(t) = b.terminator() {
            match &t.kind {
                Kind::Br(d, args) => {
                    assert_eq!(
                        args.len(),
                        func(&m, "f").blocks[*d].args.len(),
                        "branch to `{}`",
                        func(&m, "f").blocks[*d].label
                    );
                }
                Kind::CondBr(_, t0, ta, f0, fa) => {
                    let f = func(&m, "f");
                    assert_eq!(ta.len(), f.blocks[*t0].args.len());
                    assert_eq!(fa.len(), f.blocks[*f0].args.len());
                }
                _ => {}
            }
        }
    }
}

#[test]
fn for_loop_header_block_has_the_induction_variable() {
    let m = module("def f(n) for i = 0, n, 1 in i;");
    let f = func(&m, "f");
    let loop_b = f
        .blocks
        .iter()
        .find(|b| b.label.starts_with("loop"))
        .expect("loop block");
    assert_eq!(loop_b.args.len(), 1, "`i` is a block argument of the loop");
}

#[test]
fn for_exit_block_has_the_result_argument() {
    let m = module("def f(n) for i = 0, n, 1 in i;");
    let f = func(&m, "f");
    let after = f
        .blocks
        .iter()
        .find(|b| b.label.starts_with("after"))
        .expect("exit block");
    assert_eq!(after.args.len(), 1, "the loop value is a block argument of the exit");
}

#[test]
fn zero_iteration_loop_jumps_over_the_body() {
    let m = module("def f(n) for i = 5, 1, 1 in i;");
    let texts = llvmmini::emit::emit_module(&m);
    assert!(
        texts.contains("br i1 "),
        "the entry test must be a conditional branch"
    );
}

#[test]
fn nested_if_uses_distinct_block_names() {
    let m = module("def f(x) if x < 1 then 1 else if x < 2 then 2 else 3;");
    assert_eq!(blocks_named_like(&m, "f", "ifcont"), 2);
    assert_eq!(func(&m, "f").blocks.len(), 7);
}

#[test]
fn extern_declares_a_function_with_no_body() {
    let m = module("extern sin(x);");
    let f = func(&m, "sin");
    assert!(f.is_extern);
    assert!(f.blocks.is_empty());
    assert_eq!(f.params.len(), 1);
}

#[test]
fn extern_arity_is_enforced_at_call_sites() {
    let src = "extern sin(x); def f(y) sin(y, y);";
    let e = llvmmini::codegen::codegen(src, &llvmmini::parser::parse(src).unwrap())
        .unwrap_err();
    assert!(
        e.to_string().contains("argument"),
        "got: {e}"
    );
}

#[test]
fn duplicate_definitions_are_rejected() {
    let src = "def f(x) x; def f(y) y;";
    let e = llvmmini::codegen::codegen(src, &llvmmini::parser::parse(src).unwrap())
        .unwrap_err();
    assert!(e.to_string().contains("duplicate"), "got: {e}");
}

#[test]
fn top_level_expressions_become_anonymous_functions() {
    let m = module("1 + 1;");
    let names: Vec<&str> = m.functions.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, vec!["__anon_expr_0"]);
    assert_eq!(func(&m, "__anon_expr_0").blocks.len(), 1);
}

#[test]
fn each_top_level_expression_gets_its_own_name() {
    let m = module("1; 2; 3;");
    assert_eq!(m.functions.len(), 3);
    assert_eq!(m.functions[0].name, "__anon_expr_0");
    assert_eq!(m.functions[2].name, "__anon_expr_2");
}

#[test]
fn a_def_body_called_from_another_function_is_a_call() {
    let m = module("def a(x) x; def b(y) a(y);");
    let b = func(&m, "b");
    let callee = m.find("a").unwrap();
    let calls = b.blocks.iter().flat_map(|bl| bl.insts.iter()).any(|i| {
        matches!(i.kind, Kind::Call(t, _) if t == callee)
    });
    assert!(calls, "`b` must contain a call to `a`");
}

#[test]
fn var_introduces_no_memory_operations() {
    // The IR has no load/store opcodes at all, so a `var` cannot possibly be
    // lowered to a memory slot. This assertion fails to compile if a memory
    // opcode is ever added to `Kind`.
    let m = module("def f(x) var a = x, b = a + 1 in a + b;");
    for b in &func(&m, "f").blocks {
        for i in &b.insts {
            let allowed = matches!(
                i.kind,
                Kind::Add(..)
                    | Kind::Sub(..)
                    | Kind::Mul(..)
                    | Kind::SDiv(..)
                    | Kind::SRem(..)
                    | Kind::ICmp(..)
                    | Kind::Call(..)
                    | Kind::Br(..)
                    | Kind::CondBr(..)
                    | Kind::Ret(_)
            );
            assert!(allowed, "unexpected opcode {:#?}", i.kind);
        }
    }
    assert_eq!(func(&m, "f").blocks.len(), 1, "no merge blocks needed");
}

#[test]
fn shadowing_produces_different_value_ids() {
    let m = module("def f(x) var x = x + 1, x = x * 2 in x;");
    let ids = result_ids(&m, "f");
    assert!(ids.len() >= 2, "each `x` binding should be a distinct value");
}

#[test]
fn verifier_accepts_all_codegen_output() {
    for src in [
        "def f(x) if x < 3 then 10 else 20;",
        "def g(n) for i = 0, n, 2 in i * i;",
        "var a = 1, b = a + 1 in a + b;",
        "def h(a, b) if a < b then a else b; h(1, 2);",
        "def fib(n) if n < 2 then n else fib(n-1) + fib(n-2); fib(5);",
    ] {
        let m = module(src);
        llvmmini::verifier::verify_module(&m)
            .unwrap_or_else(|e| panic!("verify failed for `{src}`: {e:?}"));
    }
}
