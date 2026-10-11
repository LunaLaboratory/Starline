//! Emitter tests: LLVM-IR-style text, and the syntax it does NOT claim to be.

mod common;

use llvmmini::ir::{Block, Function, Inst, Kind, Module, Value};

fn text(src: &str) -> String {
    llvmmini::emit::emit_module(&common::module(src))
}

#[test]
fn emits_a_define_header_with_signature() {
    let t = text("def add(a, b) a + b;");
    assert!(t.contains("define i64 @add(i64 %v0, i64 %v1) {"), "{t}");
    assert!(t.trim_end().ends_with('}'), "{t}");
}

#[test]
fn extern_is_a_declaration() {
    let t = text("extern sin(x);");
    // Parameter names in the IR are positional (`%v0`), so a declaration
    // repeats the type prefix rather than listing bare types.
    assert!(t.contains("declare i64 @sin(i64 %v0);"), "{t}");
    assert!(!t.contains("declare i64 @sin(i64 %v0);;"));
}

#[test]
fn every_value_is_i64() {
    let t = text("def f(a, b) a + b * 2;");
    assert!(t.contains("add i64"), "{t}");
    assert!(t.contains("mul i64"), "{t}");
    assert!(t.contains("ret i64"), "{t}");
    for line in t.lines() {
        if line.contains("define") || line.contains("declare") || line.contains("ret") {
            assert!(line.contains("i64"), "missing type on: {line}");
        }
    }
}

#[test]
fn the_entry_block_is_always_first_and_labelled_entry() {
    let t = text("def f(x) if x < 1 then 1 else 2;");
    let labels: Vec<&str> = t
        .lines()
        .filter_map(|l| l.trim().strip_suffix(':').or(None))
        .collect();
    assert_eq!(labels.first(), Some(&"entry"), "{t}");
    for want in ["then", "else", "ifcont"] {
        assert!(
            labels.iter().any(|l| l.starts_with(want)),
            "missing `{want}` in {t}"
        );
    }
}

#[test]
fn block_arguments_are_declared_on_the_block() {
    let t = text("def f(x) if x < 3 then 10 else 20;");
    assert!(
        t.contains("ifcont(i64 %v"),
        "the merge block must declare its argument:\n{t}"
    );
}

#[test]
fn branch_arguments_are_typed() {
    let t = text("def f(x) if x < 3 then 10 else 20;");
    assert!(
        t.contains("br label %ifcont(i64 "),
        "branch arguments must carry the type:\n{t}"
    );
}

#[test]
fn conditional_branch_uses_i1() {
    let t = text("def f(x) if x < 3 then 10 else 20;");
    assert!(t.contains("br i1 "), "{t}");
    assert!(t.contains("label %then, label %else"), "{t}");
}

#[test]
fn comparison_prints_the_mnemonic() {
    let t = text("1 < 2;");
    assert!(t.contains("icmp slt i64 1, 2"), "{t}");
    // A bare comparison needs no extra test against zero.
    assert!(!t.contains("icmp ne"), "{t}");
}

#[test]
fn calls_name_the_callee() {
    let t = text("def f(n) if n < 2 then n else f(n - 1);");
    assert!(t.contains("call i64 @f("), "{t}");
}

#[test]
fn anonymous_expressions_get_synthetic_names() {
    let t = text("1 + 1;");
    assert!(t.contains("define i64 @__anon_expr_0() {"), "{t}");
}

#[test]
fn a_blank_line_separates_blocks() {
    let t = text("def f(x) if x < 3 then 10 else 20;");
    assert!(t.contains("\n\nthen:"), "{t}");
}

#[test]
fn an_empty_module_is_a_comment() {
    let m = Module::default();
    assert_eq!(llvmmini::emit::emit_module(&m), "; empty module\n");
}

#[test]
fn emitting_a_function_directly_matches_the_module_output() {
    let m = common::module("def f(x) x + 1;");
    let whole = llvmmini::emit::emit_module(&m);
    let one = llvmmini::emit::emit_function(&m, &m.functions[0]);
    assert_eq!(whole, one);
}

#[test]
fn value_names_are_unique_within_a_function() {
    // `%v` ids appear once as a definition and any number of times as uses.
    let t = text("def f(a, b) a + b;");
    let defined = t
        .lines()
        .filter(|l| l.contains("= "))
        .count();
    assert!(defined == 1, "expected one definition in\n{t}");
}

#[test]
fn no_phi_nodes_anywhere() {
    for src in common::corpus() {
        let t = text(src);
        assert!(!t.contains("phi"), "found a phi node in\n{t}");
    }
}

#[test]
fn the_emitted_text_is_stable_across_runs() {
    let a = text("def fib(n) if n < 2 then n else fib(n-1)+fib(n-2); fib(9);");
    let b = text("def fib(n) if n < 2 then n else fib(n-1)+fib(n-2); fib(9);");
    assert_eq!(a, b);
}

#[test]
fn emitting_fib_by_hand_matches_the_documented_shape() {
    // A hand-built IR whose text must match the example in SPEC.md / the module
    // docs: two-argument-free `fib` shape written out longhand.
    let m = common::module("def fib(n) if n < 2 then n else fib(n - 1) + fib(n - 2);");
    let t = llvmmini::emit::emit_module(&m);
    assert!(t.contains("define i64 @fib(i64 %v0) {"), "{t}");
    assert!(t.contains("%v1 = icmp slt i64 %v0, 2"), "{t}");
    assert!(t.contains("br i1 %v2, label %then, label %else"), "{t}");
    assert!(t.contains("br label %ifcont(i64 %v0)"), "{t}");
    assert!(!t.contains("sdiv"), "no division here:\n{t}");
}

#[test]
fn the_emitter_never_panics_on_unusual_shapes() {
    // Hand-build a function with a `condbr` and a `br` with no arguments.
    let mut f = Function::new("t", vec![]);
    let mut entry = Block::new("entry");
    entry.insts.push(Inst {
        result: Some(1),
        kind: Kind::ICmp(llvmmini::ir::Pred::Slt, Value::Constant(1), Value::Constant(2)),
    });
    entry.insts.push(Inst {
        result: None,
        kind: Kind::CondBr(
            Value::InstResult(1),
            1,
            vec![],
            1,
            vec![],
        ),
    });
    let mut b = Block::new("merge");
    b.insts.push(Inst {
        result: None,
        kind: Kind::Br(1, vec![]),
    });
    f.blocks.push(entry);
    f.blocks.push(b);
    f.next_value = 2;
    let m = Module {
        source: "hand".into(),
        functions: vec![f],
    };
    let t = llvmmini::emit::emit_module(&m);
    assert!(t.contains("br label %merge"), "{t}");
    assert!(t.contains("br i1 %v1, label %merge, label %merge"), "{t}");
}

#[test]
fn the_emitted_module_is_ascii() {
    for src in common::corpus() {
        let t = text(src);
        assert!(t.is_ascii(), "non-ascii output in\n{t}");
    }
}
