//! IR text-form tests: the printed form must re-parse into an identical
//! function, and broken input must be reported with a position.

use cranemin::ir::{Cond, Function, Inst, Opcode};

fn roundtrip(text: &str) {
    let f = Function::new("", Vec::new());
    let _ = f; // keep the import used
    let parsed = cranemin::ir::parse_function(text).unwrap();
    let printed = parsed.to_string();
    let reparsed = cranemin::ir::parse_function(&printed).unwrap();
    assert_eq!(parsed, reparsed, "round-trip mismatch:\n{}", printed);
    assert_eq!(printed, reparsed.to_string(), "printing is not stable");
}

#[test]
fn hand_written_ir_round_trips() {
    roundtrip(
        "function $add(a: i64, b: i64) -> i64 {
    block0(v0: i64, v1: i64):
        v2 = iadd v0, v1;
        return v2;
}",
    );
}

#[test]
fn control_flow_text_round_trips() {
    roundtrip(
        "function $f(n: i64) -> i64 {
    block0(v0: i64):
        v1 = iconst 2;
        v2 = icmp lt v0, v1;
        brif v2 block1(v0) block2(v0);

    block1(v3: i64):
        return v3;

    block2(v4: i64):
        v5 = iconst 1;
        v6 = isub v4, v5;
        v7 = call $f(v6);
        return v7;
}",
    );
}

#[test]
fn memory_text_round_trips() {
    roundtrip(
        "function $f() -> i64 {
    block0():
        v0 = iconst 3;
        v1 = iconst 7;
        store v0, v1;
        v2 = load v0;
        return v2;
}",
    );
}

#[test]
fn negative_immediate_round_trips() {
    let f = cranemin::ir::parse_function(
        "function $f() -> i64 {
    block0():
        v0 = iconst -42;
        return v0;
}",
    )
    .unwrap();
    assert_eq!(f.blocks[0].insts[0], Inst::iconst(0, -42));
    assert_eq!(f.to_string().contains("iconst -42"), true);
}

#[test]
fn loop_with_block_parameters_round_trips() {
    roundtrip(
        "function $f() -> i64 {
    block0():
        v0 = iconst 0;
        v1 = iconst 0;
        jump block2(v0, v1);

    block2(v2: i64, v3: i64):
        v6 = iconst 10;
        v7 = icmp le v3, v6;
        brif v7 block4(v2, v3) block5(v2, v3);

    block4(v8: i64, v9: i64):
        jump block2(v8, v9);

    block5(v10: i64, v11: i64):
        return v10;
}",
    );
}

#[test]
fn value_and_block_numbers_must_be_well_formed() {
    // `q1` is not a value reference.
    let e = cranemin::ir::parse_function(
        "function $f() -> i64 {
    block0():
        v0 = iadd q1, q2;
        return v0;
}",
    )
    .unwrap_err();
    assert!(e.msg.contains("value"), "{}", e);

    // Block references need the `blockN` shape.
    let e = cranemin::ir::parse_function(
        "function $f() -> i64 {
    block0():
        jump nowhere();
}",
    )
    .unwrap_err();
    assert!(e.msg.contains("block"), "{}", e);

    // Unknown opcodes are rejected.
    let e = cranemin::ir::parse_function(
        "function $f() -> i64 {
    block0():
        v0 = wobble 1;
        return v0;
}",
    )
    .unwrap_err();
    assert!(e.msg.contains("wobble"), "{}", e);

    // Unknown conditions too.
    let e = cranemin::ir::parse_function(
        "function $f() -> i64 {
    block0():
        v0 = iconst 1;
        v1 = icmp slightly_less v0, v0;
        return v1;
}",
    )
    .unwrap_err();
    assert!(e.msg.contains("slightly_less"), "{}", e);

    // A jump that passes the wrong number of block arguments is reported.
    let e = cranemin::ir::parse_function(
        "function $f() -> i64 {
    block0():
        jump block1(v0);
    block1(v1: i64, v2: i64):
        return v1;
}",
    );
    assert!(e.is_ok(), "textual form is accepted; validate() catches it");
    let f = e.unwrap();
    assert!(f.validate().is_err());
}

#[test]
fn every_condition_and_opcode_has_a_text_form() {
    for c in [
        Cond::Eq,
        Cond::Ne,
        Cond::Lt,
        Cond::Le,
        Cond::Gt,
        Cond::Ge,
    ] {
        assert!(!c.as_str().is_empty());
        assert_eq!(Cond::parse(c.as_str()), Some(c));
        // The negated condition must round-trip too.
        assert_eq!(Cond::parse(c.invert().as_str()), Some(c.invert()));
        assert_ne!(c.invert(), c);
    }
    for o in [
        Opcode::Iconst,
        Opcode::Iadd,
        Opcode::Isub,
        Opcode::Imul,
        Opcode::Idiv,
        Opcode::Irem,
        Opcode::Ineg,
        Opcode::Icmp,
        Opcode::Band,
        Opcode::Bor,
        Opcode::Bnot,
        Opcode::Load,
        Opcode::Store,
        Opcode::Call,
        Opcode::Jump,
        Opcode::Brif,
        Opcode::Return,
    ] {
        assert!(!o.as_str().is_empty());
        assert_eq!(Opcode::parse(o.as_str()), Some(o));
    }
}

/// A function compiled from the toy language must also be readable back.
#[test]
fn compiler_output_is_readable_text() {
    let comps = cranemin::compile_source(
        "function f(n) { if (n < 2) { return n; } return f(n - 1) + f(n - 2); }",
        &cranemin::Options::default(),
    )
    .unwrap();
    let f = &comps[0].func;
    assert!(f.blocks.len() >= 4);
    let parsed = cranemin::ir::parse_function(&f.to_string()).unwrap();
    assert_eq!(*f, parsed);
    // Multiple functions can live in one text file.
    let two = format!("{}\n{}", f, f.to_string().clone());
    let two = two.trim_end().to_string();
    let parsed_two = cranemin::ir::parse_program(&two).unwrap();
    assert_eq!(parsed_two.len(), 2);
    assert_eq!(parsed_two[0], *f);
}
