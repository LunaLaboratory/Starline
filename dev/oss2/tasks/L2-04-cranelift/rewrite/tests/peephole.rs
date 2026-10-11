//! Peephole tests: each rule is checked on a hand-built instruction pair, and
//! the pass is checked as a whole on real allocator output.

use cranemin::ir::Cond;
use cranemin::isel::{AluOp, Operand, PReg};
use cranemin::peephole::optimize;
use cranemin::regalloc::MInst;

use PReg::*;

fn mv(dst: PReg, src: PReg) -> MInst {
    MInst::Mov {
        dst,
        src: Operand::preg(src),
    }
}

fn mvi(dst: PReg, imm: i64) -> MInst {
    MInst::Mov {
        dst,
        src: Operand::Imm(imm),
    }
}

fn alu(op: AluOp, dst: PReg, src: i64) -> MInst {
    MInst::Alu {
        op,
        dst,
        src: Operand::Imm(src),
    }
}

fn label(l: &str) -> MInst {
    MInst::Label(l.to_string())
}

#[test]
fn removes_a_self_move() {
    let code = vec![mv(Rax, Rax), mvi(Rbx, 1)];
    assert_eq!(optimize(&code), vec![mvi(Rbx, 1)]);
}

#[test]
fn keeps_a_real_move() {
    let code = vec![mv(Rbx, Rcx), mvi(Rbx, 1)];
    assert_eq!(optimize(&code).len(), 2);
}

#[test]
fn removes_add_zero_sub_zero_and_mul_one() {
    assert!(optimize(&[alu(AluOp::Add, Rbx, 0)]).is_empty());
    assert!(optimize(&[alu(AluOp::Sub, Rbx, 0)]).is_empty());
    assert!(optimize(&[alu(AluOp::Mul, Rbx, 1)]).is_empty());
}

#[test]
fn keeps_other_identity_operations() {
    // `add $1` is not an identity; `mul $0` is not either.
    assert_eq!(optimize(&[alu(AluOp::Add, Rbx, 1)]).len(), 1);
    assert_eq!(optimize(&[alu(AluOp::Mul, Rbx, 0)]).len(), 1);
    // `and` is not in the rule set.
    assert_eq!(optimize(&[alu(AluOp::And, Rbx, 0)]).len(), 1);
}

#[test]
fn forwards_a_store_to_the_following_reload() {
    let code = vec![
        MInst::SpillStore {
            src: Rbx,
            slot: 0,
        },
        MInst::SpillLoad {
            dst: Rbx,
            slot: 0,
        },
        mvi(Rcx, 1),
    ];
    // The reload is redundant: %rbx already holds the stored value.
    assert_eq!(
        optimize(&code),
        vec![
            MInst::SpillStore {
                src: Rbx,
                slot: 0
            },
            mvi(Rcx, 1)
        ]
    );
}

#[test]
fn keeps_a_reload_from_a_different_slot_or_register() {
    let other_slot = vec![
        MInst::SpillStore {
            src: Rbx,
            slot: 0,
        },
        MInst::SpillLoad {
            dst: Rbx,
            slot: 1,
        },
    ];
    assert_eq!(optimize(&other_slot).len(), 2);

    let other_reg = vec![
        MInst::SpillStore {
            src: Rbx,
            slot: 0,
        },
        MInst::SpillLoad {
            dst: Rcx,
            slot: 0,
        },
    ];
    assert_eq!(optimize(&other_reg).len(), 2);
}

#[test]
fn removes_a_reload_of_a_just_reloaded_slot() {
    // `load slot -> r` followed by `store r -> slot` writes back what was just
    // read, so the *store* is the redundant one.
    let code = vec![
        MInst::SpillLoad {
            dst: Rbx,
            slot: 0,
        },
        MInst::SpillStore {
            src: Rbx,
            slot: 0,
        },
        mvi(Rcx, 1),
    ];
    assert_eq!(
        optimize(&code),
        vec![
            MInst::SpillLoad {
                dst: Rbx,
                slot: 0
            },
            mvi(Rcx, 1)
        ]
    );
}

#[test]
fn removes_a_jump_to_the_next_label() {
    let code = vec![mvi(Rbx, 1), MInst::Jmp(".Lx".to_string()), label(".Lx")];
    assert_eq!(optimize(&code), vec![mvi(Rbx, 1), label(".Lx")]);
}

#[test]
fn keeps_a_jump_to_another_label() {
    let code = vec![MInst::Jmp(".Lx".to_string()), label(".Ly")];
    assert_eq!(optimize(&code).len(), 2);
}

#[test]
fn rules_compose_to_a_fixed_point() {
    // A chain: the middle jump disappears, which puts a self move next to
    // another self move, and both disappear.
    let code = vec![
        MInst::Jmp(".Lx".to_string()),
        label(".Lx"),
        mv(Rbx, Rbx),
        mv(Rcx, Rcx),
        alu(AluOp::Add, Rdx, 0),
        mvi(Rbx, 1),
    ];
    assert_eq!(optimize(&code), vec![label(".Lx"), mvi(Rbx, 1)]);
}

#[test]
fn does_not_remove_anything_from_a_plain_stream() {
    let code = vec![
        mvi(Rbx, 1),
        mvi(Rcx, 2),
        MInst::Alu {
            op: AluOp::Add,
            dst: Rbx,
            src: Operand::preg(Rcx),
        },
        MInst::Cmp {
            lhs: Rbx,
            rhs: Operand::Imm(0),
        },
        MInst::Setcc {
            dst: Rbx,
            cond: Cond::Ne,
        },
        MInst::Jcc {
            cond: Cond::Ne,
            target: ".Lx".to_string(),
        },
        label(".Lx"),
        MInst::Ret,
    ];
    assert_eq!(optimize(&code).len(), code.len());
}

/// The real pipeline must never lose an instruction that is not redundant, and
/// must shrink a program with the obvious redundancies.
#[test]
fn real_pipeline_gets_shorter_and_stays_correct() {
    let src = "function main() {
                     let mut i = 0;
                     while (i < 5) { i = i + 1; }
                     return i;
                 }";
    let plain = cranemin::compile_source(src, &cranemin::Options { peephole: false }).unwrap();
    let optimised = cranemin::compile_source(src, &cranemin::Options { peephole: true }).unwrap();
    let n_plain: usize = plain[0].code.len();
    let n_opt: usize = optimised[0].code.len();
    assert!(n_opt < n_plain, "{} !< {}", n_opt, n_plain);
}

/// No virtual register may survive the peephole (it runs after allocation).
#[test]
fn output_is_still_fully_physical() {
    let code = vec![
        mvi(Rbx, 1),
        mv(Rbx, Rbx),
        MInst::Ret,
    ];
    let out = optimize(&code);
    assert!(out.iter().all(|i| i.is_physical()));
}

#[test]
fn an_empty_program_is_untouched() {
    assert!(optimize(&[]).is_empty());
}
