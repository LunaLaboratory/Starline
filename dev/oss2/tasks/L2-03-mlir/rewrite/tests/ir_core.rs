//! Core IR API tests: arena semantics, value handles, builder usage,
//! structural queries, and the verify-happy-path for API-built IR.

use mlirmini::dialect::DialectRegistry;
use mlirmini::ir::{Attribute, Ir, RegionKind, Type, Value};
use mlirmini::print::print_module;
use mlirmini::toycalc::ToycalcBuilder;
use mlirmini::verify::verify;

fn registry() -> DialectRegistry {
    DialectRegistry::with_defaults()
}

#[test]
fn fresh_ir_has_module_root() {
    let ir = Ir::new();
    assert_eq!(ir.op(ir.root).name, "builtin.module");
    let region = ir.region(ir.root_region());
    assert_eq!(region.kind, RegionKind::Graph);
    assert_eq!(region.blocks.len(), 1);
    assert_eq!(print_module(&ir, &registry()).unwrap(), "builtin.module {\n}\n");
}

#[test]
fn builder_produces_verifiable_module() {
    let mut ir = Ir::new();
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (_op, body) = b.func("f", &[Type::I64, Type::I64], &[Type::I64]);
        let a = b.ir.block(body).args[0].clone();
        let c = b.ir.block(body).args[1].clone();
        let k = b.const_i64(body, 3);
        let s = b.add(body, a, c);
        let m = b.mul(body, s, k);
        b.ret(body, Some(m));
    }
    let errs = verify(&ir, &registry());
    assert!(errs.is_empty(), "expected valid IR, got {:?}", errs);

    let text = print_module(&ir, &registry()).unwrap();
    assert_eq!(
        text,
        "builtin.module {\n  toycalc.func @f(%0: i64, %1: i64) -> i64 {\n    %2 = toycalc.const 3 : i64\n    %3 = toycalc.add %0, %1 : i64\n    %4 = toycalc.mul %3, %2 : i64\n    toycalc.return %4 : i64\n  }\n}\n"
    );
}

#[test]
fn block_args_are_values_with_defs() {
    let mut ir = Ir::new();
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (_op, body) = b.func("f", &[Type::I64, Type::I1], &[]);
        b.ret(body, None);
    }
    // walk: func region block args
    let region_id = ir.root_region();
    let module_block = ir.region(region_id).blocks[0];
    let func_op = ir.block(module_block).ops[0];
    let func = ir.op(func_op);
    assert_eq!(func.name, "toycalc.func");
    let body_block = ir.region(func.regions[0]).blocks[0];
    let args = ir.block(body_block).args.clone();
    assert_eq!(args.len(), 2);
    assert_eq!(args[0].ty, Type::I64);
    assert_eq!(args[1].ty, Type::I1);
    for (i, v) in args.iter().enumerate() {
        assert_eq!(
            ir.value_def(v.id),
            mlirmini::ir::ValueDef::BlockArg(body_block, i as u32)
        );
    }
}

#[test]
fn op_results_have_value_defs() {
    let mut ir = Ir::new();
    let c: Value;
    {
        let root = ir.root_block();
        let mut b = ToycalcBuilder::new(&mut ir);
        c = b.const_i64(root, 42);
    }
    let op = ir.op_of_value(&c).expect("const result must have an op");
    assert_eq!(ir.op(op).name, "toycalc.const");
    assert!(matches!(
        ir.op(op).attr("value"),
        Some(Attribute::Int(42))
    ));
    assert_eq!(ir.value_def(c.id), mlirmini::ir::ValueDef::OpResult(op, 0));
}

#[test]
fn cmp_builder_and_verify() {
    let mut ir = Ir::new();
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        let (_op, body) = b.func("g", &[Type::I64], &[Type::I1]);
        let a = b.ir.block(body).args[0].clone();
        let k = b.const_i64(body, 10);
        let cmp = b.cmp(body, "slt", a, k);
        b.ret(body, Some(cmp));
    }
    let errs = verify(&ir, &registry());
    assert!(errs.is_empty(), "errors: {:?}", errs.iter().map(|e| e.render()).collect::<Vec<_>>());
    let text = print_module(&ir, &registry()).unwrap();
    assert!(text.contains("%2 = toycalc.cmp slt, %0, %1 : i64 -> i1"), "{}", text);
}

#[test]
fn replace_all_uses_and_erase_via_api() {
    let mut ir = Ir::new();
    let root = ir.root_block();
    let a: Value;
    let c: Value;
    let v: Value;
    {
        let mut b = ToycalcBuilder::new(&mut ir);
        a = b.const_i64(root, 1);
        c = b.const_i64(root, 2);
        v = b.add(root, a.clone(), c.clone());
    } // builder borrow ends here
    assert_eq!(ir.use_count(&a), 1);
    assert_eq!(ir.use_count(&c), 1);
    assert_eq!(ir.use_count(&v), 0);
    // retarget one use of `c` to `a` by rewriting the add operand
    let add_op = ir.op_of_value(&v).unwrap();
    ir.op_mut(add_op).operands[1] = a.clone();
    assert_eq!(ir.use_count(&c), 0);
    assert_eq!(ir.use_count(&a), 2);
}

#[test]
fn void_func_and_return() {
    let text = "builtin.module {\n  toycalc.func @v() -> () {\n    toycalc.return\n  }\n}\n";
    let ir = mlirmini::parse::parse_module_text(text, &registry()).unwrap();
    assert!(verify(&ir, &registry()).is_empty());
    assert_eq!(print_module(&ir, &registry()).unwrap(), text);
}

#[test]
fn custom_and_generic_namespaces_roundtrip_smoke() {
    // smoke: printing of unregistered ops uses the quoted generic form
    let text = "builtin.module {\n  %0 = \"nest.n\"() : () -> i64\n}\n";
    let ir = mlirmini::parse::parse_module_text(text, &registry()).unwrap();
    assert_eq!(print_module(&ir, &registry()).unwrap(), text);
}
