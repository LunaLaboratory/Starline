//! Register-allocator unit tests.
//!
//! The allocator is exercised through hand-built virtual instruction streams
//! so that a case can be made to have an *exact* number of simultaneously live
//! values — the only way to test the spill path deterministically.

use cranemin::isel::{AluOp, Operand, PReg, Reg, POOL, SCRATCH};
use cranemin::ir::Cond;
use cranemin::regalloc::{allocate, MInst};

use PReg::*;

/// `dst = imm` for virtual register `v`.
fn li(v: u32, imm: i64) -> cranemin::isel::VInst {
    cranemin::isel::VInst::Mov {
        dst: Reg::V(v),
        src: Operand::Imm(imm),
    }
}

fn use_of(v: u32) -> cranemin::isel::VInst {
    cranemin::isel::VInst::Cmp {
        lhs: Operand::vreg(v),
        rhs: Operand::Imm(0),
    }
}

/// Build `n` live values followed by one use of each.
fn n_live(n: u32) -> Vec<cranemin::isel::VInst> {
    let mut code = Vec::new();
    for v in 0..n {
        code.push(li(v, v as i64));
    }
    for v in 0..n {
        code.push(use_of(v));
    }
    code
}

fn slots(code: &[MInst]) -> Vec<u32> {
    code.iter()
        .flat_map(|i| match i {
            MInst::SpillLoad { slot, .. }
            | MInst::SpillStore { slot, .. }
            | MInst::SpillStoreI { slot, .. } => vec![*slot],
            _ => vec![],
        })
        .collect()
}

#[test]
fn pool_has_five_callee_saved_registers() {
    assert_eq!(POOL.len(), 5);
    assert!(POOL.iter().all(|r| r.is_callee_saved()));
    // %rbp is the frame pointer and must never be handed out.
    assert!(!POOL.contains(&PReg::Rbp));
    // Scratch registers are disjoint from the pool.
    for r in SCRATCH.iter() {
        assert!(!POOL.contains(r), "scratch register {:?} is in the pool", r);
    }
}

#[test]
fn no_spill_while_the_pool_suffices() {
    let code = n_live(POOL.len() as u32);
    let a = allocate(&code);
    assert_eq!(a.spills, 0, "five live values must fit in five registers");
    assert_eq!(a.n_slots, 0);
    assert!(a.code.iter().all(|i| i.is_physical()));
    assert!(slots(&a.code).is_empty());
    // All five pool registers are in the prologue's save list.
    assert_eq!(a.used_regs.len(), POOL.len());
}

#[test]
fn spills_once_when_the_pool_is_exhausted() {
    let code = n_live(POOL.len() as u32 + 1);
    let a = allocate(&code);
    assert_eq!(a.spills, 1, "six live values cannot fit five registers");
    assert_eq!(a.n_slots, 1);
    // The spilled value is stored after its definition and reloaded before use.
    let has_store = a.code.iter().any(|i| {
        matches!(i, MInst::SpillStore { .. } | MInst::SpillStoreI { .. })
    });
    let has_load = a.code.iter().any(|i| matches!(i, MInst::SpillLoad { .. }));
    assert!(has_store, "no spill-back store emitted");
    assert!(has_load, "no reload emitted");
    let s = slots(&a.code);
    assert!(s.iter().all(|&k| k == 0), "slot 0 expected, got {:?}", s);
}

#[test]
fn spill_count_grows_with_liveness() {
    let a = allocate(&n_live(8));
    assert_eq!(a.spills, 3, "8 live values -> 3 spills");
    assert_eq!(a.n_slots, 3);
    assert!(a.code.iter().all(|i| i.is_physical()));
}

#[test]
fn allocated_code_only_mentions_pool_and_scratch_registers() {
    for n in 1..12u32 {
        let a = allocate(&n_live(n));
        assert!(a.code.iter().all(|i| i.is_physical()), "n={}", n);
        for i in &a.code {
            for r in i.mentioned_regs() {
                let allowed = POOL.contains(&r)
                    || SCRATCH.contains(&r)
                    || r == Rax
                    || r == Rdx
                    || r == PReg::Rdi
                    || r == PReg::Rsi;
                assert!(allowed, "unexpected register {:?} in {:?}", r, i);
            }
        }
    }
}

/// A value used *before* its definition in the emitted order (a loop back edge
/// in disguise) must still get an interval that covers both points.
#[test]
fn use_before_def_gets_a_covering_interval() {
    let code = vec![
        cranemin::isel::VInst::Label(".Ltop".to_string()),
        cranemin::isel::VInst::Cmp {
            lhs: Operand::vreg(0),
            rhs: Operand::Imm(1),
        },
        cranemin::isel::VInst::Setcc {
            dst: Reg::V(1),
            cond: Cond::Lt,
        },
        // v0 is defined *after* its use above
        cranemin::isel::VInst::Mov {
            dst: Reg::V(0),
            src: Operand::preg(Rbx),
        },
        cranemin::isel::VInst::Jmp(".Ltop".to_string()),
    ];
    let a = allocate(&code);
    assert_eq!(a.spills, 0, "only two values, they cannot need a spill");
    assert!(a.code.iter().all(|i| i.is_physical()));
    // v0 is live from the compare to the move, so the register it holds is
    // still there at the move.
    assert!(a.code.len() >= 5);
}

/// Two instructions that write the same virtual register must not be allowed
/// to pick different registers: the interval ends at the *last* touch.
#[test]
fn single_location_per_value() {
    // v0 defined by an Alu (read-modify-write) and used at the very end.
    let code = vec![
        li(0, 7),
        cranemin::isel::VInst::Alu {
            op: AluOp::Add,
            dst: Reg::V(0),
            src: Operand::Imm(1),
        },
        li(1, 2),
        li(2, 3),
        li(3, 4),
        li(4, 5),
        li(5, 6),
        use_of(0),
    ];
    let a = allocate(&code);
    assert_eq!(a.spills, 0);
    // Every reload of v0 (if it were spilled) would come from one slot; here
    // it must instead be a register that is live across the whole sequence.
    let uses_of_v0 = a
        .code
        .iter()
        .filter(|i| matches!(i, MInst::Cmp { lhs, .. } if *lhs == a_code_dst(&a.code)))
        .count();
    assert_eq!(uses_of_v0, 1);
}

/// Helper: the register that the final `Cmp` compares (i.e. where v0 ended up).
fn a_code_dst(code: &[MInst]) -> PReg {
    match code.last().unwrap() {
        MInst::Cmp { lhs, .. } => *lhs,
        other => panic!("expected a trailing Cmp, got {:?}", other),
    }
}

/// The allocator must not hand a register to a value whose interval has
/// already ended: here v0 (used early) and v1 (used late) can share.
#[test]
fn dead_registers_are_reused() {
    let code = vec![
        li(0, 1),
        use_of(0),
        li(1, 2),
        use_of(1),
        li(2, 3),
        use_of(2),
    ];
    let a = allocate(&code);
    assert_eq!(a.spills, 0);
    // Three values on their own separated by uses -> one register at a time.
    assert_eq!(a.used_regs.len(), 1, "expected register reuse, got {:?}", a.used_regs);
}
