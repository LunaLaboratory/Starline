//! Algebraic simplification tests.

mod common;

use common::func;
use llvmmini::ir::{Inst, Kind, Module, Value};
use llvmmini::passes::{AlgebraicSimplify, Pass};

/// Iterates every `Value` operand of `kind`.
fn for_each_operand(kind: &llvmmini::ir::Kind, mut f: impl FnMut(llvmmini::ir::Value)) {
    use llvmmini::ir::Kind::*;
    match kind {
        Add(a, b) | Sub(a, b) | Mul(a, b) | SDiv(a, b) | SRem(a, b) | ICmp(_, a, b) => {
            f(*a);
            f(*b)
        }
        CondBr(c, _, ta, _, fa) => {
            f(*c);
            for v in ta { f(*v) }
            for v in fa { f(*v) }
        }
        Call(_, args) | Br(_, args) => {
            for v in args { f(*v) }
        }
        Ret(v) => f(*v),
    }
}

/// Runs `simplify` over `name` and returns the removal count.
#[allow(dead_code)] // used by only some of this binary's tests
fn run(m: &mut Module, name: &str) -> usize {
    let idx = m.find(name).unwrap();
    AlgebraicSimplify::new().run(&mut m.functions[idx]).removed
}

/// Builds single-block `define i64 @id(x) { <body> ret i64 %v0 }` and returns
/// the emitted text, with the body supplied by `body`.
fn build(body: impl FnOnce(Value) -> Inst) -> String {
    let mut m = Module {
        source: "test".into(),
        functions: vec![],
    };
    let mut f = llvmmini::ir::Function::new("t", vec!["x".to_string()]);
    let mut entry = llvmmini::ir::Block::new("entry");
    let inst = body(Value::Argument(0));
    let result = inst.result.expect("test body must produce a value");
    entry.insts.push(inst);
    entry.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::InstResult(result)),
    });
    f.blocks.push(entry);
    f.next_value = f.next_value.max(result + 1);
    m.functions.push(f);
    AlgebraicSimplify::new().run(&mut m.functions[0]);
    llvmmini::emit::emit_module(&m)
}

/// Text of the whole function, after simplification.
fn simplify_body(kind: Kind) -> String {
    build(|_| Inst {
        result: Some(1),
        kind,
    })
}

#[test]
fn x_plus_zero_is_x() {
    let t = simplify_body(Kind::Add(Value::Argument(0), Value::Constant(0)));
    assert!(t.contains("ret i64 %v0"), "got:\n{t}");
}

#[test]
fn zero_plus_x_is_x() {
    let t = simplify_body(Kind::Add(Value::Constant(0), Value::Argument(0)));
    assert!(t.contains("ret i64 %v0"), "got:\n{t}");
}

#[test]
fn x_minus_zero_is_x() {
    let t = simplify_body(Kind::Sub(Value::Argument(0), Value::Constant(0)));
    assert!(t.contains("ret i64 %v0"), "got:\n{t}");
}

#[test]
fn x_times_one_is_x() {
    let t = simplify_body(Kind::Mul(Value::Argument(0), Value::Constant(1)));
    assert!(t.contains("ret i64 %v0"), "got:\n{t}");
}

#[test]
fn one_times_x_is_x() {
    let t = simplify_body(Kind::Mul(Value::Constant(1), Value::Argument(0)));
    assert!(t.contains("ret i64 %v0"), "got:\n{t}");
}

#[test]
fn x_div_one_is_x() {
    let t = simplify_body(Kind::SDiv(Value::Argument(0), Value::Constant(1)));
    assert!(t.contains("ret i64 %v0"), "got:\n{t}");
}

#[test]
fn x_minus_x_is_zero() {
    let t = simplify_body(Kind::Sub(Value::Argument(0), Value::Argument(0)));
    assert!(t.contains("ret i64 0"), "got:\n{t}");
}

#[test]
fn x_times_zero_is_zero() {
    let t = simplify_body(Kind::Mul(Value::Argument(0), Value::Constant(0)));
    assert!(t.contains("ret i64 0"), "got:\n{t}");
}

#[test]
fn zero_times_x_is_zero() {
    let t = simplify_body(Kind::Mul(Value::Constant(0), Value::Argument(0)));
    assert!(t.contains("ret i64 0"), "got:\n{t}");
}

#[test]
fn x_lt_x_is_zero() {
    let t = simplify_body(Kind::ICmp(
        llvmmini::ir::Pred::Slt,
        Value::Argument(0),
        Value::Argument(0),
    ));
    assert!(t.contains("ret i64 0"), "got:\n{t}");
}

#[test]
fn x_ne_x_is_zero() {
    let t = simplify_body(Kind::ICmp(
        llvmmini::ir::Pred::Ne,
        Value::Argument(0),
        Value::Argument(0),
    ));
    assert!(t.contains("ret i64 0"), "got:\n{t}");
}

#[test]
fn x_rem_one_is_zero() {
    let t = simplify_body(Kind::SRem(Value::Argument(0), Value::Constant(1)));
    assert!(t.contains("ret i64 0"), "got:\n{t}");
}

#[test]
fn icmp_ne_icmp_is_collapsed() {
    // This is the rewrite that removes the `icmp ne icmp, 0` pair emitted by
    // `if`. The inner `icmp slt %v0, 2` defines %v1; the outer `icmp ne %v1, 0`
    // must become a use of %v1 directly.
    let mut m = Module {
        source: "test".into(),
        functions: vec![],
    };
    let mut f = llvmmini::ir::Function::new("t", vec!["x".to_string()]);
    let mut entry = llvmmini::ir::Block::new("entry");
    entry.insts.push(Inst {
        result: Some(1),
        kind: Kind::ICmp(
            llvmmini::ir::Pred::Slt,
            Value::Argument(0),
            Value::Constant(2),
        ),
    });
    entry.insts.push(Inst {
        result: Some(2),
        kind: Kind::ICmp(
            llvmmini::ir::Pred::Ne,
            Value::InstResult(1),
            Value::Constant(0),
        ),
    });
    entry.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::InstResult(2)),
    });
    f.blocks.push(entry);
    f.next_value = 3;
    m.functions.push(f);

    AlgebraicSimplify::new().run(&mut m.functions[0]);

    let t = llvmmini::emit::emit_module(&m);
    assert!(t.contains("ret i64 %v1"), "expected the inner icmp to be reused, got:\n{t}");
    assert_eq!(t.matches("= icmp").count(), 1, "the outer icmp must be gone, got:\n{t}");
}

#[test]
fn identities_survive_the_semantics_check() {
    // After simplification the function must still return the same number.
    for (src, want) in [
        ("def f(x) x + 0;", 7i64),
        ("def f(x) x - 0;", 7),
        ("def f(x) x * 1;", 7),
        ("def f(x) x / 1;", 7),
        ("def f(x) x - x;", 0),
        ("def f(x) x * 0;", 0),
        // `SRem` has no source syntax (the language has no `%`), so
        // `x rem 1 -> 0` is covered by the direct unit test above instead.
    ] {
        let m = common::module(src);
        let text = llvmmini::emit::emit_module(&m);
        let _ = text;
        let tops = llvmmini::parser::parse(&format!("{src} f(7);")).unwrap();
        let mut mm = llvmmini::codegen::codegen("t", &tops).unwrap();
        llvmmini::PassManager::standard().run_to_fixpoint(&mut mm, 100);
        let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
        let mut i = llvmmini::interp::Interp::from_parts(
            &tops,
            mm,
            llvmmini::interp::Limits::default(),
        );
        let got = i.call_ir(&name, &[]).unwrap();
        assert_eq!(got, want, "`{src}` should give {want}, got {got}");
    }
}

#[test]
fn x_plus_one_is_not_rewritten() {
    // Only literal identities are rewritten; `x + 1` stays.
    let t = simplify_body(Kind::Add(Value::Argument(0), Value::Constant(1)));
    assert!(t.contains("add i64"), "got:\n{t}");
}

#[test]
fn division_by_zero_is_not_rewritten() {
    let t = simplify_body(Kind::SDiv(Value::Argument(0), Value::Constant(0)));
    assert!(t.contains("sdiv i64"), "got:\n{t}");
}

#[test]
fn pass_name_is_stable() {
    assert_eq!(AlgebraicSimplify::new().name(), "simplify");
}

#[test]
fn unchanged_for_an_irreducible_expression() {
    let mut m = common::module("def f(a, b) a * b + 1;");
    let idx = m.find("f").unwrap();
    let outcome = AlgebraicSimplify::new().run(&mut m.functions[idx]);
    assert!(!outcome.changed);
}

#[test]
fn simplify_collapses_the_real_world_if_pattern() {
    // Every `if` emits `icmp ne (icmp ...), 0`; the pipeline removes it.
    let mut m = common::module("def f(x) if x < 3 then 10 else 20;");
    llvmmini::PassManager::standard().run_to_fixpoint(&mut m, 100);
    let t = llvmmini::emit::emit_module(&m);
    assert_eq!(t.matches("= icmp").count(), 1, "got:\n{t}");
    assert!(!t.contains("icmp ne"), "got:\n{t}");
}

#[test]
fn call_results_are_not_removed_by_a_use_dropping_rewrite() {
    // `x * 0 -> 0` drops one use of the call, but the call itself must survive.
    let mut m = common::module("extern h(a); def f(x) h(x) * 0;");
    llvmmini::PassManager::standard().run_to_fixpoint(&mut m, 100);
    let t = llvmmini::emit::emit_module(&m);
    assert!(
        t.contains("call i64 @h") && t.contains("ret i64 0"),
        "got:\n{t}"
    );
}

#[test]
fn the_used_count_helper_counts_operands() {
    let m = common::module("var a = 1 + 2 in a + a;");
    let f = func(&m, "__anon_expr_0");
    let counts = f.use_counts();
    let total: usize = counts.values().sum();
    assert!(total >= 1, "no uses recorded: {counts:?}");
}

#[test]
fn chained_rewrites_do_not_reintroduce_a_deleted_value() {
    // Regression test. `%v1 = mul %v0, 1` rewrites to `%v0`, and
    // `%v2 = add %v1, 0` rewrites to `%v1`. If those two rewrites were applied
    // in the wrong order, `%v3 = add %v1, %v2` would come out as
    // `add %v0, %v1` -- referencing the now-deleted `%v1`, which the
    // interpreter then rejects with `unknown variable %v1`. Applying the
    // rewrites in `HashMap` order made that happen.
    let src = "def f(x) var a = x * 1, b = a + 0 in a + b; f(21);";
    let tops = llvmmini::parser::parse(src).unwrap();
    let mut m = llvmmini::codegen::codegen("t", &tops).unwrap();
    let before = llvmmini::verifier::verify_module(&m);
    assert!(before.is_ok(), "codegen output must verify: {before:?}");

    llvmmini::PassManager::standard().run_to_fixpoint(&mut m, 100);

    // 1. The IR still verifies.
    let after = llvmmini::verifier::verify_module(&m);
    assert!(after.is_ok(), "optimized IR must verify: {after:?}");

    // 2. Every operand still refers to a defined value.
    let defined: Vec<u32> = (0..m.functions[0].params.len() as u32)
        .chain(
            m.functions[0]
                .blocks
                .iter()
                .flat_map(|b| b.args.iter().copied()),
        )
        .chain(
            m.functions[0]
                .blocks
                .iter()
                .flat_map(|b| b.insts.iter().filter_map(|i| i.result)),
        )
        .collect();
    for b in &m.functions[0].blocks {
        for inst in &b.insts {
            for_each_operand(&inst.kind, |v| {
                if let Some(id) = v.id() {
                    assert!(defined.contains(&id), "dangling %v{id}");
                }
            });
        }
    }

    // 3. The value is unchanged.
    let name = llvmmini::interp::anon_expr_name(&tops).unwrap();
    let mut i = llvmmini::interp::Interp::from_parts(
        &tops,
        m,
        llvmmini::interp::Limits::default(),
    );
    assert_eq!(i.call_ir(&name, &[]).unwrap(), 42);
    let text = llvmmini::emit::emit_module(i.module());
    assert!(text.contains("add i64 %v0, %v0"), "got:\n{text}");
}
