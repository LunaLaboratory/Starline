//! Deep-nesting defense tests: the region-depth bound must reject input
//! *before* recursion overflows, on both the parse side and the verify side,
//! while deep-but-legal IR still parses, prints and verifies.
//!
//! Bound (see SPEC.md): the root region is depth 1; `MAX_REGION_DEPTH` is 64,
//! so at most 63 nested regions below the module are accepted.

use mlirmini::dialect::DialectRegistry;
use mlirmini::ir::{Ir, MAX_REGION_DEPTH, RegionKind, Type};
use mlirmini::parse::parse_module_text;
use mlirmini::print::print_module;
use mlirmini::verify::verify;

fn registry() -> DialectRegistry {
    DialectRegistry::with_defaults()
}

/// Printer-style text with `levels` nested generic `"nest.n"` regions.
fn nest_text(levels: usize) -> String {
    let mut s = String::from("builtin.module {\n");
    for i in 0..levels {
        s.push_str(&"  ".repeat(i + 1));
        s.push_str("\"nest.n\"() ({\n");
    }
    s.push_str(&"  ".repeat(levels + 1));
    s.push_str("%0 = \"nest.n\"() : () -> i64\n");
    for i in 0..levels {
        let level = levels - i;
        s.push_str(&"  ".repeat(level));
        s.push_str("}) : () -> i64\n");
    }
    s.push_str("}\n");
    s
}

#[test]
fn max_legal_region_depth_parses_and_verifies() {
    // 63 nested regions below the module region (depth 64) is the maximum
    let text = nest_text(MAX_REGION_DEPTH - 1);
    let ir = parse_module_text(&text, &registry()).expect("63-deep nesting must parse");
    let errs = verify(&ir, &registry());
    assert!(errs.is_empty(), "63-deep nesting must verify: {:?}", errs);
    // printing deep IR must not crash, and printing is a fixpoint of parsing
    let printed = print_module(&ir, &registry()).unwrap();
    let ir2 = parse_module_text(&printed, &registry()).expect("re-parse of deep IR");
    assert_eq!(print_module(&ir2, &registry()).unwrap(), printed);
}

#[test]
fn one_region_too_deep_is_rejected_at_parse_time() {
    let text = nest_text(MAX_REGION_DEPTH); // 64 nested -> deepest depth 65
    let err = parse_module_text(&text, &registry());
    match err {
        Ok(_) => panic!("64-deep nesting must be rejected by the parser"),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains("region nesting depth") || msg.contains("maximum"),
                "error should mention the depth limit, got: {}",
                msg
            );
        }
    }
}

#[test]
fn verifier_rejects_over_deep_api_built_ir() {
    // 64 nested regions built through the API: parser bounds do not apply,
    // the verifier must catch it before recursing deeper.
    let mut ir = Ir::new();
    {
        let mut block = ir.root_block();
        for _ in 0..MAX_REGION_DEPTH {
            let op = ir.alloc_op("nest.n");
            ir.add_op_result(op, Type::I64);
            let region = ir.alloc_region(RegionKind::Graph);
            ir.add_region_to_op(op, region);
            let inner = ir.alloc_block();
            ir.add_block_to_region(region, inner);
            ir.push_op(block, op);
            block = inner;
        }
        let leaf = ir.alloc_op("nest.leaf");
        ir.add_op_result(leaf, Type::I64);
        ir.push_op(block, leaf);
    }
    let errs = verify(&ir, &registry());
    assert!(
        errs.iter().any(|e| e.message.contains("region nesting depth")),
        "verifier must report the depth bound, got: {:?}",
        errs.iter().map(|e| e.render()).collect::<Vec<_>>()
    );
}

#[test]
fn hostile_astronomical_nesting_errors_quickly() {
    // 5000 nested regions: the verifier must bail at depth 64 almost
    // immediately (no stack overflow, no blow-up).
    let mut ir = Ir::new();
    {
        let mut block = ir.root_block();
        for _ in 0..5000 {
            let op = ir.alloc_op("nest.n");
            ir.add_op_result(op, Type::I64);
            let region = ir.alloc_region(RegionKind::Graph);
            ir.add_region_to_op(op, region);
            let inner = ir.alloc_block();
            ir.add_block_to_region(region, inner);
            ir.push_op(block, op);
            block = inner;
        }
        let leaf = ir.alloc_op("nest.leaf");
        ir.add_op_result(leaf, Type::I64);
        ir.push_op(block, leaf);
    }
    let errs = verify(&ir, &registry());
    assert!(!errs.is_empty());
    assert!(errs[0].message.contains("region nesting depth"));
}

#[test]
fn attribute_depth_is_bounded_too() {
    let mut text = String::from("builtin.module {\n  %0 = \"a.op\"() {arr = ");
    for _ in 0..200 {
        text.push('[');
    }
    for _ in 0..200 {
        text.push(']');
    }
    text.push_str("} : () -> i64\n}\n");
    let err = parse_module_text(&text, &registry());
    match err {
        Ok(_) => panic!("attribute over-nesting must be rejected"),
        Err(e) => assert!(
            e.to_string().contains("attribute nesting"),
            "unexpected error: {}",
            e
        ),
    }
}

#[test]
fn large_flat_body_scales() {
    // 2000 flat ops in one function body: parse + verify + round-trip
    let mut text = String::from("builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n");
    for i in 0..2000 {
        text.push_str(&format!(
            "    %{} = toycalc.const {} : i64\n",
            i + 1,
            i
        ));
    }
    text.push_str("    toycalc.return %1 : i64\n  }\n}\n");
    let ir = parse_module_text(&text, &registry()).expect("2000-op module parses");
    assert!(verify(&ir, &registry()).is_empty());
    let printed = print_module(&ir, &registry()).unwrap();
    let ir2 = parse_module_text(&printed, &registry()).expect("re-parse");
    assert_eq!(print_module(&ir2, &registry()).unwrap(), printed);
}
