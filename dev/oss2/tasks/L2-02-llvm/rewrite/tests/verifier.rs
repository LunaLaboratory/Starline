//! Verifier tests: it must accept everything the code generator emits, and
//! reject hand-built malformed IR.

mod common;

use llvmmini::ir::{Block, Function, Inst, Kind, Module, Value};
use llvmmini::verifier::{verify_module, verify_function};

/// Builds `define i64 @f(x) { entry: ... }` with the body supplied by `body`.
fn one_fn(body: impl FnOnce(&mut Function, &mut Block)) -> Module {
    let mut f = Function::new("f", vec!["x".to_string()]);
    let mut entry = Block::new("entry");
    body(&mut f, &mut entry);
    f.blocks.push(entry);
    Module {
        source: "test".into(),
        functions: vec![f],
    }
}

/// A single well-formed `ret`.
fn ret(v: Value) -> impl FnOnce(&mut Function, &mut Block) {
    move |_f, b| b.insts.push(Inst {
        result: None,
        kind: Kind::Ret(v),
    })
}

#[test]
fn accepts_a_well_formed_function() {
    let m = one_fn(ret(Value::Argument(0)));
    verify_module(&m).unwrap();
}

#[test]
fn accepts_every_codegen_output() {
    for src in common::corpus() {
        let m = common::module(src);
        verify_module(&m).unwrap_or_else(|e| panic!("`{src}` rejected: {e:?}"));
    }
}

#[test]
fn rejects_a_missing_terminator() {
    let m = one_fn(|_f, b| {
        b.insts.push(Inst {
            result: Some(1),
            kind: Kind::Add(Value::Argument(0), Value::Constant(1)),
        });
    });
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("terminator")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_an_instruction_after_the_terminator() {
    let m = one_fn(|_f, b| {
        b.insts.push(Inst {
            result: None,
            kind: Kind::Ret(Value::Constant(1)),
        });
        b.insts.push(Inst {
            result: Some(1),
            kind: Kind::Add(Value::Argument(0), Value::Constant(1)),
        });
    });
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("not the last instruction")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_an_entry_block_with_arguments() {
    let mut f = Function::new("f", vec!["x".to_string()]);
    let mut entry = Block::new("entry");
    entry.args.push(99);
    entry.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::Argument(0)),
    });
    f.blocks.push(entry);
    let m = Module {
        source: "test".into(),
        functions: vec![f],
    };
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("entry block")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_an_undefined_value_id() {
    let m = one_fn(ret(Value::InstResult(4242)));
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("undefined value")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_an_out_of_range_parameter_id() {
    let m = one_fn(ret(Value::Argument(7)));
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("parameter")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_an_undefined_block_argument_id() {
    let m = one_fn(ret(Value::BlockArg(31)));
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("block argument")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_a_use_before_the_definition() {
    let m = one_fn(|f, b| {
        b.insts.push(Inst {
            result: None,
            kind: Kind::Ret(Value::InstResult(1)),
        });
        b.insts.push(Inst {
            result: Some(1),
            kind: Kind::Add(Value::Argument(0), Value::Constant(1)),
        });
        f.next_value = 4;
    });
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("before it is defined")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_a_use_that_is_not_dominated() {
    // The `then` block uses a value defined in `else`: the definition does not
    // dominate the use, exactly the PHI-placement failure mode that block
    // arguments are supposed to make impossible.
    let mut f = Function::new("f", vec!["x".to_string()]);
    let mut entry = Block::new("entry");
    let then = f.blocks.len() + 1;
    let els = then + 1;
    entry.insts.push(Inst {
        result: None,
        kind: Kind::CondBr(Value::Argument(0), then, vec![], els, vec![]),
    });

    let mut then_b = Block::new("then");
    then_b.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::InstResult(1)), // defined only in `else`
    });

    let mut else_b = Block::new("else");
    else_b.insts.push(Inst {
        result: Some(1),
        kind: Kind::Add(Value::Argument(0), Value::Constant(1)),
    });
    else_b.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::InstResult(1)),
    });

    f.blocks.push(entry);
    f.blocks.push(then_b);
    f.blocks.push(else_b);
    f.next_value = 2;
    let m = Module {
        source: "test".into(),
        functions: vec![f],
    };
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("does not dominate")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_a_branch_with_the_wrong_argument_count() {
    let mut f = Function::new("f", vec!["x".to_string()]);
    let mut entry = Block::new("entry");
    let dest = 1usize;
    entry.insts.push(Inst {
        result: None,
        kind: Kind::Br(dest, vec![Value::Argument(0)]), // block takes 0 args
    });
    let mut target = Block::new("merge");
    target.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::Argument(0)),
    });
    f.blocks.push(entry);
    f.blocks.push(target);
    let m = Module {
        source: "test".into(),
        functions: vec![f],
    };
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs
            .iter()
            .any(|e| e.contains("argument(s) but the block takes")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_a_branch_to_an_invalid_block() {
    let m = one_fn(|_f, b| {
        b.insts.push(Inst {
            result: None,
            kind: Kind::Br(9, vec![]),
        });
    });
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("invalid block")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_duplicate_block_labels() {
    let mut f = Function::new("f", vec!["x".to_string()]);
    let mut a = Block::new("same");
    a.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::Constant(1)),
    });
    let mut b = Block::new("same");
    b.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::Constant(2)),
    });
    f.blocks.push(a);
    f.blocks.push(b);
    let m = Module {
        source: "test".into(),
        functions: vec![f],
    };
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("duplicate label")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_duplicate_value_ids() {
    let m = one_fn(|f, b| {
        b.insts.push(Inst {
            result: Some(1),
            kind: Kind::Add(Value::Argument(0), Value::Constant(1)),
        });
        b.insts.push(Inst {
            result: Some(1), // same id twice
            kind: Kind::Add(Value::Argument(0), Value::Constant(2)),
        });
        b.insts.push(Inst {
            result: None,
            kind: Kind::Ret(Value::InstResult(1)),
        });
        f.next_value = 3;
    });
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("defined more than once")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_duplicate_function_names() {
    let mut m = one_fn(ret(Value::Argument(0)));
    m.functions.push(m.functions[0].clone());
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("duplicate function")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_an_extern_with_a_body() {
    let mut f = Function::new_extern("e", vec!["x".to_string()]);
    f.blocks.push(Block::new("entry"));
    f.blocks[0].insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::Argument(0)),
    });
    let m = Module {
        source: "test".into(),
        functions: vec![f],
    };
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("must not have a body")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_a_function_with_no_blocks() {
    let f = Function::new("f", vec![]);
    let m = Module {
        source: "test".into(),
        functions: vec![f],
    };
    let errs = verify_module(&m).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("no blocks")),
        "got: {errs:?}"
    );
}

#[test]
fn rejects_a_call_with_the_wrong_arity() {
    // The code generator already refuses this, so build it by hand instead.
    let mut src = common::module("def a(x) x;");
    let mut f = Function::new("b", vec!["y".to_string()]);
    let mut entry = Block::new("entry");
    entry.insts.push(Inst {
        result: Some(1),
        kind: Kind::Call(src.find("a").unwrap(), vec![Value::Argument(0), Value::Argument(0)]),
    });
    entry.insts.push(Inst {
        result: None,
        kind: Kind::Ret(Value::InstResult(1)),
    });
    f.blocks.push(entry);
    f.next_value = 2;
    src.functions.push(f);
    let errs = verify_module(&src).unwrap_err();
    assert!(
        errs.iter().any(|e| e.contains("arity")),
        "got: {errs:?}"
    );
}

#[test]
fn verify_function_is_available_for_single_functions() {
    let m = one_fn(ret(Value::Argument(0)));
    verify_function(&m, &m.functions[0]).unwrap();
}

#[test]
fn errors_are_formatted_as_a_block() {
    let m = one_fn(|_f, _b| {});
    let e = verify_module(&m).unwrap_err();
    let block = llvmmini::verifier::VerifyErrors::from(e);
    assert!(block.to_string().contains("terminator"));
}

#[test]
fn dominance_handles_loops() {
    // The induction variable is defined by the latch and used in the body: a
    // naive "use must come after def" checker would wrongly accept or reject.
    let m = common::module("def f(n) for i = 0, n, 1 in i + i;");
    llvmmini::verifier::verify_module(&m).unwrap();
    let doms = llvmmini::verifier::dominators(&m.functions[0]);
    assert!(llvmmini::verifier::dominated(&doms, 0, 1), "entry dominates the loop");
}
