//! Virtual machine instructions and instruction selection.
//!
//! This module owns the vocabulary the rest of the back end speaks:
//!
//! * [`PReg`] / [`Reg`] / [`Operand`] — a register is either a *physical*
//!   machine register or a *virtual* one (`v3`); an operand is a register or
//!   an immediate.
//! * [`VInst`] — the instruction type **before** register allocation. It is
//!   two-address in the x86 tradition (`dst op= src`) and may mention virtual
//!   registers.
//!
//! [`select`] is the instruction selector. It is a direct, per-IR-instruction
//! pattern match (no ISLE, no DAG matching, no legalisation), which is exactly
//! the scope this crate claims: an *AST-walk style* selection. Everything that
//! would be a separate lowering phase in a real backend (calling convention,
//! division sign handling, block-parameter passing) is done here so that the
//! later phases stay trivial.

use super::ir::{Cond, Function, Inst, Opcode};

/// The static memory object that `load`/`store` address, declared by `emit`.
pub const MEM_OBJ: &str = "cmem";

/// Physical registers, in the `reg` numbering used by System V AMD64.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PReg {
    Rax,
    Rcx,
    Rdx,
    Rbx,
    Rsp,
    Rbp,
    Rsi,
    Rdi,
    R8,
    R9,
    R10,
    R11,
    R12,
    R13,
    R14,
    R15,
}

pub use PReg::*;

impl PReg {
    /// 64-bit name, e.g. `%rbx`.
    pub fn q(self) -> &'static str {
        match self {
            Rax => "%rax",
            Rcx => "%rcx",
            Rdx => "%rdx",
            Rbx => "%rbx",
            Rsp => "%rsp",
            Rbp => "%rbp",
            Rsi => "%rsi",
            Rdi => "%rdi",
            R8 => "%r8",
            R9 => "%r9",
            R10 => "%r10",
            R11 => "%r11",
            R12 => "%r12",
            R13 => "%r13",
            R14 => "%r14",
            R15 => "%r15",
        }
    }

    /// 32-bit name, used to zero-extend after `setcc`.
    pub fn d(self) -> &'static str {
        match self {
            Rax => "%eax",
            Rcx => "%ecx",
            Rdx => "%edx",
            Rbx => "%ebx",
            Rsp => "%esp",
            Rbp => "%ebp",
            Rsi => "%esi",
            Rdi => "%edi",
            R8 => "%r8d",
            R9 => "%r9d",
            R10 => "%r10d",
            R11 => "%r11d",
            R12 => "%r12d",
            R13 => "%r13d",
            R14 => "%r14d",
            R15 => "%r15d",
        }
    }

    /// 8-bit low-byte name.
    pub fn b(self) -> &'static str {
        match self {
            Rax => "%al",
            Rcx => "%cl",
            Rdx => "%dl",
            Rbx => "%bl",
            Rsp => "%spl",
            Rbp => "%bpl",
            Rsi => "%sil",
            Rdi => "%dil",
            R8 => "%r8b",
            R9 => "%r9b",
            R10 => "%r10b",
            R11 => "%r11b",
            R12 => "%r12b",
            R13 => "%r13b",
            R14 => "%r14b",
            R15 => "%r15b",
        }
    }

    /// True for the registers the allocator may hand out.
    pub fn is_callee_saved(self) -> bool {
        matches!(self, Rbx | R12 | R13 | R14 | R15)
    }
}

/// Registers usable by the allocator. All are callee-saved, which is what
/// makes calls need no extra work: a value parked in one of these survives
/// `call` for free.
pub const POOL: [PReg; 5] = [Rbx, R12, R13, R14, R15];

/// Registers used to materialise spilled operands. Never live across an
/// instruction boundary, so being caller-saved is fine.
pub const SCRATCH: [PReg; 2] = [R10, R11];

/// Argument registers of the System V AMD64 ABI.
pub const ARG_REGS: [PReg; 6] = [Rdi, Rsi, Rdx, Rcx, R8, R9];

/// A register reference: virtual before allocation, physical afterwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reg {
    /// Virtual register `v<n>`, an SSA value id.
    V(u32),
    /// A physical register.
    P(PReg),
}

/// An instruction operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    Reg(Reg),
    Imm(i64),
}

impl Operand {
    pub fn vreg(v: u32) -> Operand {
        Operand::Reg(Reg::V(v))
    }
    pub fn preg(p: PReg) -> Operand {
        Operand::Reg(Reg::P(p))
    }
}

/// The ALU operations `VInst` can express directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AluOp {
    Add,
    Sub,
    Mul,
    And,
    Or,
}

/// Instruction *before* register allocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VInst {
    /// `dst = src`
    Mov { dst: Reg, src: Operand },
    /// `dst = dst op src`
    Alu { op: AluOp, dst: Reg, src: Operand },
    /// compare, sets flags only
    Cmp { lhs: Operand, rhs: Operand },
    /// `dst = (flags match cond) ? 1 : 0`
    Setcc { dst: Reg, cond: Cond },
    /// `dst = &sym`
    Lea { dst: Reg, sym: String },
    /// `dst = [mem + index*8]`
    LoadIdx { dst: Reg, index: Reg, sym: String },
    /// `[mem + index*8] = val`
    StoreIdx { index: Reg, val: Operand, sym: String },
    /// `dst = -dst`
    Neg { dst: Reg },
    /// Load the dividend for `idiv` into `%rax`.
    DivSetup { src: Operand },
    /// Sign-extend `%rax` into `%rdx:%rax`.
    Cqo,
    /// `%rdx:%rax / rhs`
    Idiv { rhs: Operand },
    /// `dst = %rax`
    Quo { dst: Reg },
    /// `dst = %rdx`
    Rem { dst: Reg },
    /// `dst = callee(args...)` — the ABI work is done by the allocator.
    Call { name: String, args: Vec<Operand>, dst: Option<Reg> },
    Label(String),
    Jmp(String),
    Jcc { cond: Cond, target: String },
    /// `%rax = val`, then return
    Ret(Option<Operand>),
}

/// Assembler label for a block.
pub fn label(func: &str, block: usize) -> String {
    format!(".L{}_b{}", sanitize(func), block)
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// Select instructions for one SSA function.
pub fn select(f: &Function) -> Result<Vec<VInst>, String> {
    let mut out = Vec::new();
    for (bi, b) in f.blocks.iter().enumerate() {
        out.push(VInst::Label(label(&f.name, bi)));
        if bi == 0 {
            // Entry block: parameters arrive in the argument registers.
            if b.params.len() > ARG_REGS.len() {
                return Err(format!(
                    "function `{}`: more than {} parameters is not supported",
                    f.name,
                    ARG_REGS.len()
                ));
            }
            for (i, p) in b.params.iter().enumerate() {
                out.push(VInst::Mov {
                    dst: Reg::V(*p),
                    src: Operand::preg(ARG_REGS[i]),
                });
            }
        }
        for inst in &b.insts {
            sel_inst(f, inst, &mut out)?;
        }
    }
    Ok(out)
}

fn sel_inst(f: &Function, inst: &Inst, out: &mut Vec<VInst>) -> Result<(), String> {
    match inst.opcode {
        Opcode::Iconst => out.push(VInst::Mov {
            dst: Reg::V(inst.result.unwrap()),
            src: Operand::Imm(inst.imm.unwrap_or(0)),
        }),
        Opcode::Iadd | Opcode::Isub | Opcode::Imul | Opcode::Band | Opcode::Bor => {
            let op = match inst.opcode {
                Opcode::Iadd => AluOp::Add,
                Opcode::Isub => AluOp::Sub,
                Opcode::Imul => AluOp::Mul,
                Opcode::Band => AluOp::And,
                _ => AluOp::Or,
            };
            emit_rmw(
                out,
                op,
                inst.args[0],
                inst.args[1],
                inst.result.unwrap(),
            );
        }
        Opcode::Ineg => emit_rmw_void(out, inst.args[0], inst.result.unwrap(), |r| {
            VInst::Neg { dst: r }
        }),
        Opcode::Idiv | Opcode::Irem => {
            let r = inst.result.unwrap();
            out.push(VInst::DivSetup {
                src: Operand::vreg(inst.args[0]),
            });
            out.push(VInst::Cqo);
            out.push(VInst::Idiv {
                rhs: Operand::vreg(inst.args[1]),
            });
            if inst.opcode == Opcode::Idiv {
                out.push(VInst::Quo { dst: Reg::V(r) });
            } else {
                out.push(VInst::Rem { dst: Reg::V(r) });
            }
        }
        Opcode::Icmp => {
            let r = inst.result.unwrap();
            out.push(VInst::Mov {
                dst: Reg::V(r),
                src: Operand::vreg(inst.args[0]),
            });
            out.push(VInst::Cmp {
                lhs: Operand::vreg(r),
                rhs: Operand::vreg(inst.args[1]),
            });
            out.push(VInst::Setcc {
                dst: Reg::V(r),
                cond: inst.cond.unwrap(),
            });
        }
        Opcode::Bnot => {
            let r = inst.result.unwrap();
            out.push(VInst::Mov {
                dst: Reg::V(r),
                src: Operand::vreg(inst.args[0]),
            });
            out.push(VInst::Cmp {
                lhs: Operand::vreg(r),
                rhs: Operand::Imm(0),
            });
            out.push(VInst::Setcc {
                dst: Reg::V(r),
                cond: Cond::Eq,
            });
        }
        Opcode::Load => out.push(VInst::LoadIdx {
            dst: Reg::V(inst.result.unwrap()),
            index: Reg::V(inst.args[0]),
            sym: MEM_OBJ.to_string(),
        }),
        Opcode::Store => out.push(VInst::StoreIdx {
            index: Reg::V(inst.args[0]),
            val: Operand::vreg(inst.args[1]),
            sym: MEM_OBJ.to_string(),
        }),
        Opcode::Call => {
            let mut args = Vec::with_capacity(inst.args.len());
            for a in &inst.args {
                args.push(Operand::vreg(*a));
            }
            out.push(VInst::Call {
                name: inst.callee.clone().unwrap_or_default(),
                args,
                dst: inst.result.map(Reg::V),
            });
        }
        Opcode::Jump => {
            let (target, args) = &inst.blocks[0];
            pass_args(f, *target, args, out);
            out.push(VInst::Jmp(label(&f.name, *target)));
        }
        Opcode::Brif => {
            let (t, targs) = &inst.blocks[0];
            let (fb, fargs) = &inst.blocks[1];
            // The condition is a *value*, so the flags have to be set
            // explicitly: comparing against zero is what `jne` then tests.
            out.push(VInst::Cmp {
                lhs: Operand::vreg(inst.args[0]),
                rhs: Operand::Imm(0),
            });
            pass_args(f, *t, targs, out);
            out.push(VInst::Jcc {
                cond: Cond::Ne,
                target: label(&f.name, *t),
            });
            pass_args(f, *fb, fargs, out);
            out.push(VInst::Jmp(label(&f.name, *fb)));
        }
        Opcode::Return => {
            let r = VInst::Ret(inst.args.first().map(|v| Operand::vreg(*v)));
            out.push(r);
        }
    }
    Ok(())
}

/// `dst = a` followed by `dst op= b`, the two-address form of every binary op.
fn emit_rmw(out: &mut Vec<VInst>, op: AluOp, a: u32, b: u32, result: u32) {
    out.push(VInst::Mov {
        dst: Reg::V(result),
        src: Operand::vreg(a),
    });
    out.push(VInst::Alu {
        op,
        dst: Reg::V(result),
        src: Operand::vreg(b),
    });
}

/// `dst = a` followed by a unary operation on `dst`.
fn emit_rmw_void<F>(out: &mut Vec<VInst>, a: u32, result: u32, mk: F)
where
    F: FnOnce(Reg) -> VInst,
{
    out.push(VInst::Mov {
        dst: Reg::V(result),
        src: Operand::vreg(a),
    });
    out.push(mk(Reg::V(result)));
}

/// Copy each argument into the matching parameter of `target` before jumping.
fn pass_args(f: &Function, target: usize, args: &[u32], out: &mut Vec<VInst>) {
    for (i, a) in args.iter().enumerate() {
        let p = f.blocks[target].params[i];
        out.push(VInst::Mov {
            dst: Reg::V(p),
            src: Operand::vreg(*a),
        });
    }
}
