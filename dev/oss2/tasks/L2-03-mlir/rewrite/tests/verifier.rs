//! Verifier violation tests: every abnormal case must be detected with an
//! MLIR-style error that names the op and (for parsed IR) the line.

use mlirmini::dialect::DialectRegistry;
use mlirmini::ir::{Ir, RegionKind, Type};
use mlirmini::parse::parse_module_text;
use mlirmini::toycalc::{ToycalcBuilder, CONST};
use mlirmini::verify::{verify, VerifyError};

fn registry() -> DialectRegistry {
    DialectRegistry::with_defaults()
}

fn errs_of(text: &str) -> Vec<VerifyError> {
    let ir = parse_module_text(text, &registry()).expect("parse should succeed (IR is structurally well-formed)");
    verify(&ir, &registry())
}

fn assert_error(errs: &[VerifyError], needle: &str) {
    assert!(
        errs.iter().any(|e| e.message.contains(needle)),
        "expected an error containing {:?}, got: [{}]",
        needle,
        errs.iter()
            .map(|e| e.render())
            .collect::<Vec<_>>()
            .join(" | ")
    );
}

#[test]
fn add_with_one_operand_is_rejected() {
    let errs = errs_of(
        "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    %2 = toycalc.add %0 : i64\n    toycalc.return %2 : i64\n  }\n}\n",
    );
    assert_error(&errs, "toycalc.add expects 2 operands");
    assert!(
        errs.iter().any(|e| e.op.as_deref() == Some("toycalc.add") && e.line == Some(4)),
        "error should be attributed to toycalc.add on line 4, got {:?}",
        errs.iter().map(|e| e.render()).collect::<Vec<_>>()
    );
}

#[test]
fn const_with_float_result_is_rejected() {
    // build via API: const with an f64 result type + Int value attr
    let mut ir = Ir::new();
    {
        let root = ir.root_block();
        let op = ir.alloc_op(CONST);
        ir.op_mut(op).set_attr("value", mlirmini::ir::Attribute::Int(1));
        ir.add_op_result(op, Type::F64);
        ir.push_op(root, op);
    }
    let errs = verify(&ir, &registry());
    assert_error(&errs, "integer result type");
}

#[test]
fn bad_predicate_is_rejected() {
    let errs = errs_of(
        "builtin.module {\n  toycalc.func @f(%0: i64, %1: i64) -> i1 {\n    %2 = toycalc.cmp lt, %0, %1 : i64 -> i1\n    toycalc.return %2 : i1\n  }\n}\n",
    );
    assert_error(&errs, "predicate");
}

#[test]
fn missing_predicate_attr_is_rejected() {
    let mut ir = Ir::new();
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (_op, body) = b.func("f", &[Type::I64], &[Type::I1]);
        let a = b.ir.block(body).args[0].clone();
        // hand-build a cmp without the predicate attribute
        let op = b.ir.alloc_op("toycalc.cmp");
        b.ir.op_mut(op).operands.push(a.clone());
        b.ir.op_mut(op).operands.push(a);
        let v = b.ir.add_op_result(op, Type::I1);
        b.ir.push_op(body, op);
        b.ret(body, Some(v));
    }
    let errs = verify(&ir, &registry());
    assert_error(&errs, "predicate");
}

#[test]
fn func_block_arg_count_mismatch_is_rejected() {
    let mut ir = Ir::new();
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (_op, body) = b.func("f", &[Type::I64, Type::I64], &[Type::I64]);
        b.ir.add_block_arg(body, Type::I64); // now 3 args for a 2-input signature
        let c = b.const_i64(body, 7);
        b.ret(body, Some(c));
    }
    let errs = verify(&ir, &registry());
    assert_error(&errs, "block argument");
}

#[test]
fn func_block_arg_type_mismatch_is_rejected() {
    let mut ir = Ir::new();
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (_op, body) = b.func("f", &[Type::I64], &[Type::I64]);
        // corrupt the (single) block argument's type to i32
        b.ir.blocks[body as usize].args[0].ty = Type::I32;
        let c = b.const_i64(body, 7);
        b.ret(body, Some(c));
    }
    let errs = verify(&ir, &registry());
    assert_error(&errs, "block argument 0 has type i32");
}

#[test]
fn missing_terminator_is_rejected() {
    let mut ir = Ir::new();
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (_op, body) = b.func("f", &[], &[]);
        let _ = body;
    }
    let errs = verify(&ir, &registry());
    assert_error(&errs, "missing toycalc.return");
}

#[test]
fn return_arity_mismatch_is_rejected() {
    let errs = errs_of(
        "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    toycalc.return\n  }\n}\n",
    );
    assert_error(&errs, "toycalc.return returns 0 value(s)");
}

#[test]
fn return_type_mismatch_is_rejected() {
    let errs = errs_of(
        "builtin.module {\n  toycalc.func @f(%0: i64) -> i1 {\n    %1 = toycalc.const 1 : i64\n    toycalc.return %1 : i64\n  }\n}\n",
    );
    assert_error(&errs, "toycalc.return value has type i64");
}

#[test]
fn ssacfg_region_with_extra_block_is_rejected() {
    let mut ir = Ir::new();
    let op;
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (fop, body) = b.func("f", &[Type::I64], &[Type::I64]);
        op = fop;
        let c = b.const_i64(body, 1);
        b.ret(body, Some(c));
    } // builder borrow ends
    // add a second block to the func region
    let region = ir.op(op).regions[0];
    let b2 = ir.alloc_block();
    ir.add_block_to_region(region, b2);
    let errs = verify(&ir, &registry());
    assert_error(&errs, "single block");
}

#[test]
fn graph_region_with_two_blocks_is_rejected() {
    let mut ir = Ir::new();
    let b2 = ir.alloc_block();
    ir.add_block_to_region(ir.root_region(), b2);
    let errs = verify(&ir, &registry());
    assert_error(&errs, "graph region must contain exactly one block");
}

#[test]
fn isolated_region_cannot_capture_outer_values() {
    let mut ir = Ir::new();
    {
        let root = ir.root_block();
        let mut b = ToycalcBuilder::new(&mut ir);
        let outer = b.const_i64(root, 5);
        let (_op, body) = b.func("f", &[Type::I64], &[Type::I64]);
        let arg = b.ir.block(body).args[0].clone();
        let v = b.add(body, outer, arg);
        b.ret(body, Some(v));
    }
    let errs = verify(&ir, &registry());
    assert_error(&errs, "not visible");
}

#[test]
fn non_isolated_region_may_capture_outer_values() {
    // a generic (unregistered) op with a region uses an outer value: allowed
    let text = "builtin.module {\n  %0 = \"t.src\"() : () -> i64\n  %1 = \"t.wrap\"(%0) ({\n    %2 = \"t.use\"(%0) : (i64) -> i64\n  }) : (i64) -> i64\n}\n";
    let ir = parse_module_text(text, &registry()).expect("parse ok");
    let errs = verify(&ir, &registry());
    assert!(errs.is_empty(), "expected valid, got {:?}", errs);
}

#[test]
fn region_nesting_depth_exceeded_is_reported() {
    // build 64 nested generic regions via the API: deepest depth is 65
    let mut ir = Ir::new();
    {
        // track the innermost block
        let mut block = ir.root_block();
        for _ in 0..64 {
            let op = ir.alloc_op("nest.n");
            ir.add_op_result(op, Type::I64);
            let region = ir.alloc_region(RegionKind::Graph);
            ir.add_region_to_op(op, region);
            let inner = ir.alloc_block();
            ir.add_block_to_region(region, inner);
            ir.push_op(block, op);
            block = inner;
        }
        // leaf op so the innermost block is not empty
        let leaf = ir.alloc_op("nest.leaf");
        ir.add_op_result(leaf, Type::I64);
        ir.push_op(block, leaf);
    }
    let errs = verify(&ir, &registry());
    assert_error(&errs, "region nesting depth");
}

#[test]
fn verifier_accepts_the_canonical_module() {
    let text = "builtin.module {\n  toycalc.func @f(%0: i64, %1: i64) -> i64 {\n    %2 = toycalc.add %0, %1 : i64\n    %3 = toycalc.mul %2, %0 : i64\n    toycalc.return %3 : i64\n  }\n}\n";
    let errs = errs_of(text);
    assert!(errs.is_empty(), "unexpected errors: {:?}", errs);
}
