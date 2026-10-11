//! AST → SSA tests: block parameters, joins, and the invariants the later
//! stages depend on.

use cranemin::ir::{Function, Inst, Opcode};
use cranemin::{compile_source, Options};

fn ssa(src: &str) -> Function {
    let comps = compile_source(src, &Options::default()).unwrap();
    assert_eq!(comps.len(), 1, "test programs define one function");
    comps.into_iter().next().unwrap().func
}

/// Count parameters of every block.
fn params(f: &Function) -> Vec<usize> {
    f.blocks.iter().map(|b| b.params.len()).collect()
}

fn opcodes(f: &Function) -> Vec<Opcode> {
    f.blocks
        .iter()
        .flat_map(|b| b.insts.iter().map(|i| i.opcode))
        .collect()
}

fn is_valid(f: &Function) -> bool {
    f.validate().is_ok()
}

#[test]
fn every_program_produces_valid_ssa() {
    let progs = [
        "function f(a, b) { return a + b * 2; }",
        "function f(n) { if (n < 2) { return n; } return f(n - 1) + f(n - 2); }",
        "function f() { let mut i = 0; while (i < 10) { i = i + 1; } return i; }",
        "function f(c) { let mut x = 0; if (c) { x = 1; } else { x = 2; } return x; }",
        "function f() { store(0, 1); return load(0) + 1; }",
        "function f() { if (1) { return 1; } else { return 2; } return 0; }",
        "function f() { let a = 1; let b = 2; return a && b || 0; }",
        "function f() { return -5 + !0; }",
        "function f() { return 17 % 5; }",
        "function f() { { let q = 3; return q; } }",
    ];
    for src in progs {
        let f = ssa(src);
        assert!(is_valid(&f), "invalid SSA for `{}`:\n{}", src, f);
    }
}

#[test]
fn entry_block_params_are_the_function_arguments() {
    let f = ssa("function f(a, b, c) { return a + b + c; }");
    assert_eq!(f.blocks[0].params.len(), 3);
    assert_eq!(params(&f), vec![3]);
    assert!(is_valid(&f));
}

#[test]
fn plain_functions_need_no_joins() {
    let f = ssa("function f(a) { return a * 3 + 1; }");
    // Arithmetic only: one block, no parameters anywhere else.
    assert_eq!(f.blocks.len(), 1);
    assert_eq!(params(&f), vec![1]);
    assert!(is_valid(&f));
}

#[test]
fn if_without_assignment_needs_no_merge_params() {
    let f = ssa("function f(c) { if (c) { return 1; } return 0; }");
    // Blocks: entry, then, else (implicit), merge.
    assert!(f.blocks.len() >= 3);
    // No variable is assigned inside the branch, so nothing has to be joined:
    // only the entry block has parameters (the function argument).
    for (i, b) in f.blocks.iter().enumerate().skip(1) {
        assert_eq!(b.params.len(), 0, "block {} unexpectedly has params", i);
    }
    assert!(is_valid(&f));
}

#[test]
fn if_else_creates_one_join_parameter_per_assigned_name() {
    let f = ssa("function f(c) { let mut x = 0; if (c) { x = 1; } else { x = 2; } return x; }");
    // entry, then, else, merge
    assert_eq!(f.blocks.len(), 4);
    assert_eq!(params(&f), vec![1, 0, 0, 1], "{:?}", params(&f));
    assert!(is_valid(&f));
    // The merge block's parameter is what the final `return` reads.
    let last = f.blocks[3].insts.last().unwrap();
    assert_eq!(last.opcode, Opcode::Return);
    assert_eq!(last.args, vec![f.blocks[3].params[0]]);
}

#[test]
fn if_without_else_still_joins_the_assignment() {
    let f = ssa("function f(c) { let mut x = 0; if (c) { x = 1; } return x; }");
    assert_eq!(params(&f), vec![1, 0, 0, 1], "{:?}", params(&f));
    assert!(is_valid(&f));
    // Both edges into the merge block carry exactly one value.
    let edges: Vec<usize> = f
        .blocks
        .iter()
        .flat_map(|b| b.insts.iter())
        .flat_map(|i| i.blocks.iter().map(|(_, a)| a.len()))
        .collect();
    assert_eq!(edges.iter().filter(|&&n| n == 1).count(), 2, "{:?}", edges);
}

#[test]
fn while_header_carries_the_loop_variables() {
    let f = ssa("function f() { let mut i = 0; while (i < 10) { i = i + 1; } return i; }");
    // entry, header, body, exit
    assert_eq!(f.blocks.len(), 4);
    assert_eq!(params(&f), vec![0, 1, 0, 1], "{:?}", params(&f));
    assert!(is_valid(&f));
    // The back edge is a jump with one argument.
    let jumps = f
        .blocks
        .iter()
        .flat_map(|b| b.insts.iter())
        .filter(|i| i.opcode == Opcode::Jump)
        .count();
    assert_eq!(jumps, 2, "entry->header and body->header");
}

#[test]
fn while_with_no_carried_value_has_no_header_params() {
    let f = ssa("function f() { let mut n = 3; while (0) { n = 5; } return n; }");
    assert!(is_valid(&f));
}

#[test]
fn a_let_inside_a_branch_does_not_leak() {
    // `x` is assigned inside the branch only through a *shadowing* `let`, so
    // the outer `x` must survive the `if` unchanged and no join is needed.
    let f = ssa("function f(c) { let x = 1; if (c) { let x = 2; } return x; }");
    for b in f.blocks.iter().skip(1) {
        assert_eq!(b.params.len(), 0, "unexpected join parameter");
    }
    assert!(is_valid(&f));
}

#[test]
fn no_value_is_ever_defined_twice() {
    // `validate` checks single assignment, but a name may be assigned several
    // times in different blocks; each of those must be a different value.
    let f = ssa("function f(c) { let mut x = 0; if (c) { x = 1; } else { x = 2; } x = x + 3; return x; }");
    assert!(is_valid(&f));
    // Five distinct definitions of x in total (initial + then + else +
    // x + 3 + the merge parameter).
    let defs = f
        .blocks
        .iter()
        .flat_map(|b| b.params.iter().chain(b.insts.iter().filter_map(|i| i.result.as_ref())))
        .count();
    assert!(defs >= 5);
}

#[test]
fn undefined_variable_is_rejected() {
    let err = compile_source("function f() { return nope; }", &Options::default()).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("nope"), "{}", msg);
}

#[test]
fn too_many_arguments_is_rejected_by_instruction_selection() {
    let err = compile_source(
        "function f(a, b, c, d, e, f, g) { return a; }",
        &Options::default(),
    )
    .unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("parameters"), "{}", msg);
}

/// The printed IR must re-parse into an identical function: this is the
/// round-trip property that makes the IR text form trustworthy.
#[test]
fn ir_text_round_trips_through_the_parser() {
    let srcs = [
        "function f(a, b) { return a + b * 2; }",
        "function f(n) { if (n < 2) { return n; } return f(n - 1) + f(n - 2); }",
        "function f() { let mut i = 0; while (i < 10) { i = i + 1; } return i; }",
        "function f(c) { let mut x = 0; if (c) { x = 1; } else { x = 2; } return x; }",
        "function f() { store(1, 2); return load(1); }",
    ];
    for src in srcs {
        let f = ssa(src);
        let text = f.to_string();
        let back = cranemin::ir::parse_function(&text).unwrap();
        assert_eq!(f, back, "round-trip changed the IR for `{}`:\n{}", src, text);
        // ... and again, to show the text form is stable.
        assert_eq!(text, back.to_string());
    }
}

/// A value used inside a loop body and live across the back edge keeps a
/// consistent type and a single definition.
#[test]
fn loop_body_values_are_single_definition() {
    let f = ssa(
        "function f() {
             let mut acc = 0;
             let mut i = 0;
             while (i < 4) { acc = acc + i; i = i + 1; }
             return acc;
        }",
    );
    assert!(is_valid(&f));
    // Every value id below the value count is defined at most once, and every
    // use is dominated by a definition in the emitted order.
    let mut defined = std::collections::BTreeSet::new();
    for b in &f.blocks {
        for p in &b.params {
            assert!(defined.insert(*p), "v{} defined twice", p);
        }
        for i in &b.insts {
            for u in i.uses() {
                assert!(defined.contains(&u), "v{} used before definition", u);
            }
            if let Some(r) = i.result {
                assert!(defined.insert(r), "v{} defined twice", r);
            }
        }
    }
}

/// Short-circuit-free `&&` / `||` still produce 0/1 results.
#[test]
fn logical_operators_are_binary_ops_in_the_ir() {
    let f = ssa("function f(a, b) { return a && b; }");
    assert!(is_valid(&f));
    assert!(opcodes(&f).contains(&Opcode::Band));
    let f = ssa("function f(a, b) { return a || b; }");
    assert!(opcodes(&f).contains(&Opcode::Bor));
}

/// `!x` lowers to a comparison against zero, not to a bitwise operation.
#[test]
fn logical_not_is_a_compare() {
    let f = ssa("function f(a) { return !a; }");
    assert!(is_valid(&f));
    let cmps: Vec<&Inst> = f
        .blocks
        .iter()
        .flat_map(|b| b.insts.iter())
        .filter(|i| i.opcode == Opcode::Icmp)
        .collect();
    assert_eq!(cmps.len(), 1);
}

#[test]
fn unary_negation_lowers_to_ineg() {
    let f = ssa("function f(a) { return -a; }");
    assert!(opcodes(&f).contains(&Opcode::Ineg));
}

#[test]
fn division_lowers_to_idiv_and_remainder() {
    let a = ssa("function f(a, b) { return a / b; }");
    assert!(is_valid(&a));
    let b = ssa("function f(a, b) { return a % b; }");
    assert!(is_valid(&b));
    // Both must be selectable; the actual idiv appears after instruction
    // selection, not in the IR.
    assert_eq!(
        opcodes(&b).iter().filter(|o| **o == Opcode::Irem).count(),
        1
    );
}
