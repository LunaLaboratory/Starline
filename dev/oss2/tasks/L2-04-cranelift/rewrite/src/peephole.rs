//! Local peephole optimisations over the final machine instruction list.
//!
//! Each rule is a two-instruction rewrite that is valid because the pair is
//! *adjacent* in the emitted stream, so no other instruction can observe the
//! intermediate state:
//!
//! | # | pattern | action |
//! |---|---------|--------|
//! | 1 | `mov %rax, %rax` | delete (self move) |
//! | 2 | `add $0, %r` / `sub $0, %r` / `imul $1, %r` | delete |
//! | 3 | `mov %r,N(%rbp)` then `mov N(%rbp),%r` | delete the reload (store-to-load forwarding) |
//! | 4 | `mov N(%rbp),%r` then `mov %r,N(%rbp)` | delete the store |
//! | 5 | `jmp .Lx` then `.Lx:` | delete the jump (fall through) |
//!
//! The pass runs to a fixed point, which lets rules compose (e.g. rule 5
//! creating a new adjacent pair).
//!
//! These are the same *kind* of rewrite a real backend does after register
//! allocation, kept to the handful that are trivially safe to check by eye.

use super::regalloc::MInst;
use super::isel::{AluOp, Operand};

/// What a rule decided about the candidate instruction.
enum Action {
    /// Keep the candidate.
    Keep,
    /// Drop the candidate.
    Drop,
    /// Drop the candidate's successor and keep the candidate: used by the
    /// spill rules, where the *second* instruction of a pair is the redundant
    /// one.
    DropSuccessor,
}

/// Optimise until no rule applies (bounded, to keep the pass obviously
/// terminating).
pub fn optimize(code: &[MInst]) -> Vec<MInst> {
    let mut cur = code.to_vec();
    for _ in 0..32 {
        let next = pass_once(&cur);
        if next == cur {
            return next;
        }
        cur = next;
    }
    cur
}

/// One left-to-right pass. The pass walks the stream **backwards** so that
/// every rule can see the instruction that follows the candidate — which is
/// what makes a no-op removable even at the very end of the stream, where a
/// forward pass has no successor to look at.
fn pass_once(code: &[MInst]) -> Vec<MInst> {
    let mut out: Vec<MInst> = Vec::with_capacity(code.len());
    for inst in code.iter().rev() {
        match rule(inst, out.last()) {
            Action::Keep => out.push(inst.clone()),
            Action::Drop => {}
            Action::DropSuccessor => {
                // The successor was already emitted; take it back out and keep
                // the candidate instead.
                out.pop();
                out.push(inst.clone());
            }
        }
    }
    out.reverse();
    out
}

/// `cur` is the candidate, `next` the instruction that follows it (if any).
fn rule(cur: &MInst, next: Option<&MInst>) -> Action {
    use MInst as M;

    // 1. self move
    if let M::Mov { dst, src } = cur {
        if *src == Operand::preg(*dst) {
            return Action::Drop;
        }
    }
    // 2. identity ALU operations
    if let M::Alu { op, src, .. } = cur {
        if matches!(src, Operand::Imm(0)) && matches!(op, AluOp::Add | AluOp::Sub) {
            return Action::Drop;
        }
        if matches!(op, AluOp::Mul) && matches!(src, Operand::Imm(1)) {
            return Action::Drop;
        }
    }
    // 3. a store immediately followed by a reload of the same slot and
    //    register: the reload is redundant (forward the register value).
    if let M::SpillStore { src, slot } = cur {
        if let Some(M::SpillLoad { dst, slot: s2 }) = next {
            if src == dst && slot == s2 {
                return Action::DropSuccessor;
            }
        }
    }
    // 4. a reload immediately followed by a store of the same slot and
    //    register: the store is redundant (it writes back what was read).
    if let M::SpillLoad { dst, slot } = cur {
        if let Some(M::SpillStore { src, slot: s2 }) = next {
            if src == dst && slot == s2 {
                return Action::DropSuccessor;
            }
        }
    }
    // 5. jump to the very next label (fall through instead)
    if let M::Jmp(l) = cur {
        if let Some(M::Label(l2)) = next {
            if l == l2 {
                return Action::Drop;
            }
        }
    }
    Action::Keep
}

/// Total register mentions in the code, used by tests to describe a case.
pub fn count_mentions(code: &[MInst], r: crate::isel::PReg) -> usize {
    code.iter()
        .map(|i| i.mentioned_regs().iter().filter(|p| **p == r).count())
        .sum()
}
