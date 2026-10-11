//! Linear-scan register allocation with spill-to-stack.
//!
//! The allocator is a linear scan over the instruction sequence of one
//! function:
//!
//! 1. every virtual register gets a live interval `[first touch, last touch]`
//!    measured in instruction indices. A value live across a loop back edge
//!    has an interval that spans the whole loop, because the back edge is a
//!    later instruction in the emitted sequence — the scan never needs a
//!    separate loop analysis.
//! 2. intervals are visited in start order and the first free register of
//!    [`super::isel::POOL`] is taken; if none is free, the active interval
//!    that ends *last* is spilled (it is the one most likely to be free soon)
//!    and its register reused. A value that is spilled gets one 8-byte frame
//!    slot and lives there for its whole life: stored after its definition and
//!    reloaded before every use.
//! 3. the resulting code contains physical registers only.
//!
//! The pool deliberately holds only callee-saved registers. That makes `call`
//! free — nothing live can be clobbered by a callee — at the cost of a pool of
//! five and therefore more spills. `%rbp` is reserved as the frame pointer;
//! `%r10`/`%r11` are scratch and are only ever live inside the resolution of a
//! single instruction.

use super::ir::Cond;
use super::isel::{AluOp, Operand, PReg, Reg, ARG_REGS, POOL, SCRATCH};

/// Machine instruction: every operand is a physical register, an immediate, or
/// a frame slot. This is the type `peephole` and `emit` consume.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MInst {
    /// `dst = src` (`src` may be an immediate).
    Mov { dst: PReg, src: Operand },
    /// `dst = dst op src`
    Alu { op: AluOp, dst: PReg, src: Operand },
    /// `flags = lhs - rhs`
    Cmp { lhs: PReg, rhs: Operand },
    /// `dst = cond ? 1 : 0`
    Setcc { dst: PReg, cond: Cond },
    /// `dst = &sym`
    Lea { dst: PReg, sym: String },
    /// `dst = [sym + index*8]`
    LoadIdx { dst: PReg, index: PReg, sym: String },
    /// `[sym + index*8] = val`
    StoreIdx { index: PReg, val: Operand, sym: String },
    /// `dst = -dst`
    Neg { dst: PReg },
    /// `%rax = src`
    DivSetup { src: Operand },
    /// `%rdx:%rax` sign extension
    Cqo,
    /// `%rdx:%rax / rhs`
    Idiv { rhs: PReg },
    /// `dst = %rax`
    Quo { dst: PReg },
    /// `dst = %rdx`
    Rem { dst: PReg },
    /// Reload a frame slot into a register.
    SpillLoad { dst: PReg, slot: u32 },
    /// Write a register into a frame slot.
    SpillStore { src: PReg, slot: u32 },
    /// Write an immediate into a frame slot.
    SpillStoreI { imm: i64, slot: u32 },
    Call { name: String, args: Vec<PReg>, dst: Option<PReg> },
    Label(String),
    Jmp(String),
    Jcc { cond: Cond, target: String },
    Ret,
}

impl MInst {
    /// True when no operand is a virtual register any more. The allocator's
    /// output invariant; tests assert this for every instruction.
    pub fn is_physical(&self) -> bool {
        let mut ok = true;
        let mut check = |o: &Operand| {
            if let Operand::Reg(Reg::V(_)) = o {
                ok = false;
            }
        };
        match self {
            MInst::Mov { src, .. } | MInst::Alu { src, .. } => check(src),
            MInst::Cmp { rhs, .. } => check(rhs),
            MInst::StoreIdx { val, .. } => check(val),
            MInst::DivSetup { src } => check(src),
            _ => {}
        }
        ok
    }

    /// Every physical register this instruction mentions. Used to build the
    /// prologue's save list.
    pub fn mentioned_regs(&self) -> Vec<PReg> {
        let mut out = Vec::new();
        match self {
            MInst::Mov { dst, src } | MInst::Alu { dst, src, .. } => {
                out.push(*dst);
                if let Operand::Reg(Reg::P(p)) = src {
                    out.push(*p);
                }
            }
            MInst::Cmp { lhs, rhs } => {
                out.push(*lhs);
                if let Operand::Reg(Reg::P(p)) = rhs {
                    out.push(*p);
                }
            }
            MInst::Setcc { dst, .. }
            | MInst::Lea { dst, .. }
            | MInst::Neg { dst, .. }
            | MInst::Quo { dst }
            | MInst::Rem { dst } => out.push(*dst),
            MInst::LoadIdx { dst, index, .. } => out.extend_from_slice(&[*dst, *index]),
            MInst::StoreIdx { index, val, .. } => {
                out.push(*index);
                if let Operand::Reg(Reg::P(p)) = val {
                    out.push(*p);
                }
            }
            MInst::DivSetup { src } => {
                if let Operand::Reg(Reg::P(p)) = src {
                    out.push(*p);
                }
            }
            MInst::Idiv { rhs } => out.push(*rhs),
            MInst::SpillLoad { dst, .. } => out.push(*dst),
            MInst::SpillStore { src, .. } => out.push(*src),
            MInst::SpillStoreI { .. } => {}
            MInst::Call { args, dst, .. } => {
                out.extend_from_slice(args);
                if let Some(d) = dst {
                    out.push(*d);
                }
            }
            MInst::Label(_) | MInst::Jmp(_) | MInst::Jcc { .. } | MInst::Cqo | MInst::Ret => {}
        }
        out
    }
}

/// Result of [`allocate`].
pub struct Allocated {
    /// Physical instructions, in program order.
    pub code: Vec<MInst>,
    /// Number of 8-byte frame slots reserved below `%rbp`.
    pub n_slots: u32,
    /// Pool registers the function actually uses (drives the prologue).
    pub used_regs: Vec<PReg>,
    /// How many virtual registers were spilled.
    pub spills: u32,
}

/// Where a virtual register lives for its entire life.
enum Loc {
    Reg(PReg),
    Slot(u32),
}

/// Register-allocate one selected instruction sequence.
pub fn allocate(vcode: &[super::isel::VInst]) -> Allocated {
    let n = num_vregs(vcode) as usize;
    let mut first = vec![u32::MAX; n];
    let mut last = vec![0u32; n];
    for (i, inst) in vcode.iter().enumerate() {
        for v in touches(inst) {
            let v = v as usize;
            if (i as u32) < first[v] {
                first[v] = i as u32;
            }
            if (i as u32) > last[v] {
                last[v] = i as u32;
            }
        }
    }

    // ---- linear scan ---------------------------------------------------
    let mut order: Vec<u32> = (0..n as u32)
        .filter(|&v| first[v as usize] != u32::MAX)
        .collect();
    order.sort_by_key(|&v| (first[v as usize], last[v as usize]));

    let mut loc: Vec<Loc> = (0..n).map(|_| Loc::Slot(0)).collect();
    let mut free: Vec<PReg> = POOL.to_vec();
    // (value, end, register)
    let mut active: Vec<(u32, u32, PReg)> = Vec::new();
    let mut n_slots = 0u32;
    let mut spills = 0u32;

    for &v in &order {
        let start = first[v as usize];
        let mut i = 0;
        while i < active.len() {
            if active[i].1 < start {
                let (_, _, r) = active.swap_remove(i);
                free.push(r);
            } else {
                i += 1;
            }
        }
        if !free.is_empty() {
            // Always take the lowest-numbered free pool register: the
            // assignment then stays deterministic and a value reuses the
            // register of one that just died (`swap_remove(0)` would scramble
            // the order as soon as a register is pushed back).
            let mut best = 0usize;
            for k in 1..free.len() {
                if pool_index(free[k]) < pool_index(free[best]) {
                    best = k;
                }
            }
            let r = free.swap_remove(best);
            active.push((v, last[v as usize], r));
            loc[v as usize] = Loc::Reg(r);
        } else {
            // Spill the active interval that ends latest; keep its register
            // if it ends after this one, otherwise spill this value.
            let mut worst = 0usize;
            for k in 1..active.len() {
                if active[k].1 > active[worst].1 {
                    worst = k;
                }
            }
            let (ov, oend, oreg) = active[worst];
            if oend > last[v as usize] {
                active[worst] = (v, last[v as usize], oreg);
                loc[v as usize] = Loc::Reg(oreg);
                loc[ov as usize] = Loc::Slot(n_slots);
                n_slots += 1;
                spills += 1;
            } else {
                loc[v as usize] = Loc::Slot(n_slots);
                n_slots += 1;
                spills += 1;
            }
        }
    }

    // ---- resolve into physical form ------------------------------------
    let mut res = Resolver {
        loc,
        pre: Vec::new(),
        main: None,
        post: Vec::new(),
        scratch_next: 0,
    };
    let mut code = Vec::with_capacity(vcode.len());
    for inst in vcode {
        code.extend(res.resolve(inst));
    }

    let mut used_regs: Vec<PReg> = POOL
        .iter()
        .copied()
        .filter(|r| {
            code.iter()
                .any(|i| i.mentioned_regs().iter().any(|p| p == r))
        })
        .collect();
    used_regs.sort_by_key(|r| *r as u8);

    Allocated {
        code,
        n_slots,
        used_regs,
        spills,
    }
}

/// Resolves one virtual instruction into zero or more physical ones.
struct Resolver {
    loc: Vec<Loc>,
    /// Emitted before the main instruction (operand reloads).
    pre: Vec<MInst>,
    /// The resolved instruction.
    main: Option<MInst>,
    /// Emitted after the main instruction (result spill-back).
    post: Vec<MInst>,
    scratch_next: usize,
}

impl Resolver {
    fn take_scratch(&mut self) -> PReg {
        let r = SCRATCH[self.scratch_next.min(SCRATCH.len() - 1)];
        self.scratch_next += 1;
        r
    }

    /// Physical register holding the value of `v`, reloading if spilled.
    fn value_reg(&mut self, v: u32) -> PReg {
        match self.loc[v as usize] {
            Loc::Reg(r) => r,
            Loc::Slot(s) => {
                let r = self.take_scratch();
                self.pre.push(MInst::SpillLoad { dst: r, slot: s });
                r
            }
        }
    }

    /// Physical register for a register reference, reloading if spilled.
    fn reg_p(&mut self, r: Reg) -> PReg {
        match r {
            Reg::P(p) => p,
            Reg::V(v) => self.value_reg(v),
        }
    }

    /// Operand for instructions that also accept an immediate.
    fn any_operand(&mut self, op: &Operand) -> Operand {
        match op {
            Operand::Imm(i) => Operand::Imm(*i),
            Operand::Reg(Reg::P(p)) => Operand::preg(*p),
            Operand::Reg(Reg::V(v)) => match self.loc[*v as usize] {
                Loc::Reg(r) => Operand::preg(r),
                Loc::Slot(s) => {
                    let r = self.take_scratch();
                    self.pre.push(MInst::SpillLoad { dst: r, slot: s });
                    Operand::preg(r)
                }
            },
        }
    }

    /// Physical register for an operand in a position that must be a register
    /// (index register, `idiv` divisor, `cmp` left side).
    fn reg_operand(&mut self, op: &Operand) -> PReg {
        match op {
            Operand::Imm(i) => {
                let r = self.take_scratch();
                self.pre.push(MInst::Mov {
                    dst: r,
                    src: Operand::Imm(*i),
                });
                r
            }
            Operand::Reg(Reg::P(p)) => *p,
            Operand::Reg(Reg::V(v)) => self.value_reg(*v),
        }
    }

    /// Destination register for a pure definition.
    fn def_reg(&mut self, dst: &Reg) -> PReg {
        match dst {
            Reg::P(p) => *p,
            Reg::V(v) => match self.loc[*v as usize] {
                Loc::Reg(r) => r,
                Loc::Slot(s) => {
                    let r = self.take_scratch();
                    self.post.push(MInst::SpillStore { src: r, slot: s });
                    r
                }
            },
        }
    }

    /// Destination register for a read-modify-write definition: the old value
    /// has to be reloaded first and the new one stored back.
    fn def_reg_rw(&mut self, dst: &Reg) -> PReg {
        match dst {
            Reg::P(p) => *p,
            Reg::V(v) => match self.loc[*v as usize] {
                Loc::Reg(r) => r,
                Loc::Slot(s) => {
                    let r = self.take_scratch();
                    self.pre.push(MInst::SpillLoad { dst: r, slot: s });
                    self.post.push(MInst::SpillStore { src: r, slot: s });
                    r
                }
            },
        }
    }

    /// Move `src` into `dst`, honouring spills on either side.
    fn move_to(&mut self, dst: &Reg, src: &Operand) {
        match dst {
            Reg::P(p) => {
                let s = self.any_operand(src);
                self.main = Some(MInst::Mov { dst: *p, src: s });
            }
            Reg::V(v) => match self.loc[*v as usize] {
                Loc::Reg(r) => {
                    let s = self.any_operand(src);
                    self.main = Some(MInst::Mov { dst: r, src: s });
                }
                Loc::Slot(slot) => {
                    let s = self.any_operand(src);
                    self.main = Some(match s {
                        Operand::Imm(i) => MInst::SpillStoreI { imm: i, slot: slot },
                        Operand::Reg(Reg::P(p)) => MInst::SpillStore { src: p, slot: slot },
                        Operand::Reg(Reg::V(_)) => unreachable!(),
                    });
                }
            },
        }
    }

    fn resolve(&mut self, inst: &super::isel::VInst) -> Vec<MInst> {
        use super::isel::VInst as V;
        self.pre.clear();
        self.post.clear();
        self.scratch_next = 0;
        self.main = None;
        match inst {
            V::Mov { dst, src } => self.move_to(dst, src),
            V::Alu { op, dst, src } => {
                let d = self.def_reg_rw(dst);
                let s = self.any_operand(src);
                self.main = Some(MInst::Alu { op: *op, dst: d, src: s });
            }
            V::Cmp { lhs, rhs } => {
                let l = self.reg_operand(lhs);
                let r = self.any_operand(rhs);
                self.main = Some(MInst::Cmp { lhs: l, rhs: r });
            }
            V::Setcc { dst, cond } => {
                let d = self.def_reg(dst);
                self.main = Some(MInst::Setcc { dst: d, cond: *cond });
            }
            V::Lea { dst, sym } => {
                let d = self.def_reg(dst);
                self.main = Some(MInst::Lea { dst: d, sym: sym.clone() });
            }
            V::LoadIdx { dst, index, sym } => {
                let i = self.reg_p(*index);
                let d = self.def_reg(dst);
                self.main = Some(MInst::LoadIdx { dst: d, index: i, sym: sym.clone() });
            }
            V::StoreIdx { index, val, sym } => {
                let i = self.reg_p(*index);
                let v = self.any_operand(val);
                self.main = Some(MInst::StoreIdx { index: i, val: v, sym: sym.clone() });
            }
            V::Neg { dst } => {
                let d = self.def_reg_rw(dst);
                self.main = Some(MInst::Neg { dst: d });
            }
            V::DivSetup { src } => {
                let s = self.any_operand(src);
                self.main = Some(MInst::DivSetup { src: s });
            }
            V::Cqo => self.main = Some(MInst::Cqo),
            V::Idiv { rhs } => {
                let r = self.reg_operand(rhs);
                self.main = Some(MInst::Idiv { rhs: r });
            }
            V::Quo { dst } => {
                let d = self.def_reg(dst);
                self.main = Some(MInst::Quo { dst: d });
            }
            V::Rem { dst } => {
                let d = self.def_reg(dst);
                self.main = Some(MInst::Rem { dst: d });
            }
            V::Call { name, args, dst } => {
                let mut phys = Vec::with_capacity(args.len());
                for (i, a) in args.iter().enumerate() {
                    let ad = ARG_REGS[i];
                    match a {
                        Operand::Imm(v) => self.pre.push(MInst::Mov {
                            dst: ad,
                            src: Operand::Imm(*v),
                        }),
                        Operand::Reg(Reg::P(p)) => self.pre.push(MInst::Mov {
                            dst: ad,
                            src: Operand::preg(*p),
                        }),
                        Operand::Reg(Reg::V(v)) => match self.loc[*v as usize] {
                            Loc::Reg(r) => self.pre.push(MInst::Mov {
                                dst: ad,
                                src: Operand::preg(r),
                            }),
                            Loc::Slot(s) => self.pre.push(MInst::SpillLoad { dst: ad, slot: s }),
                        },
                    }
                    phys.push(ad);
                }
                self.main = Some(MInst::Call {
                    name: name.clone(),
                    args: phys,
                    dst: None,
                });
                if let Some(d) = dst {
                    match d {
                        Reg::P(p) => self.post.push(MInst::Mov {
                            dst: *p,
                            src: Operand::preg(PReg::Rax),
                        }),
                        Reg::V(v) => match self.loc[*v as usize] {
                            Loc::Reg(r) => self.post.push(MInst::Mov {
                                dst: r,
                                src: Operand::preg(PReg::Rax),
                            }),
                            Loc::Slot(s) => self.post.push(MInst::SpillStore {
                                src: PReg::Rax,
                                slot: s,
                            }),
                        },
                    }
                }
            }
            V::Label(l) => self.main = Some(MInst::Label(l.clone())),
            V::Jmp(l) => self.main = Some(MInst::Jmp(l.clone())),
            V::Jcc { cond, target } => self.main = Some(MInst::Jcc {
                cond: *cond,
                target: target.clone(),
            }),
            V::Ret(op) => match op {
                None => self.main = Some(MInst::Ret),
                Some(o) => {
                    // The move to %rax must happen *before* the return.
                    let s = self.any_operand(o);
                    self.pre.push(MInst::Mov {
                        dst: PReg::Rax,
                        src: s,
                    });
                    self.main = Some(MInst::Ret);
                }
            },
        }
        let mut out = Vec::with_capacity(self.pre.len() + self.post.len() + 1);
        out.append(&mut self.pre);
        if let Some(m) = self.main.take() {
            out.push(m);
        }
        out.append(&mut self.post);
        out
    }
}

/// Position of `r` in the allocator pool; registers outside the pool sort
/// last so they are never chosen by mistake.
fn pool_index(r: PReg) -> u8 {
    POOL.iter().position(|p| *p == r).map(|i| i as u8).unwrap_or(255)
}

fn num_vregs(code: &[super::isel::VInst]) -> u32 {    let mut n = 0u32;
    for inst in code {
        for v in touches(inst) {
            n = n.max(v + 1);
        }
    }
    n
}

/// Virtual registers an instruction reads and/or writes. Drives both the
/// live-interval scan and the value count.
fn touches(inst: &super::isel::VInst) -> Vec<u32> {
    use super::isel::VInst as V;
    let mut out = Vec::new();
    match inst {
        V::Mov { dst, src } | V::Alu { dst, src, .. } => {
            push_reg(dst, &mut out);
            push_op(src, &mut out);
        }
        V::Cmp { lhs, rhs } => {
            push_op(lhs, &mut out);
            push_op(rhs, &mut out);
        }
        V::Setcc { dst, .. } | V::Lea { dst, .. } | V::Neg { dst } => push_reg(dst, &mut out),
        V::LoadIdx { dst, index, .. } => {
            push_reg(dst, &mut out);
            push_reg(index, &mut out);
        }
        V::StoreIdx { index, val, .. } => {
            push_reg(index, &mut out);
            push_op(val, &mut out);
        }
        V::DivSetup { src } | V::Idiv { rhs: src } => push_op(src, &mut out),
        V::Cqo => {}
        V::Quo { dst } | V::Rem { dst } => push_reg(dst, &mut out),
        V::Call { args, dst, .. } => {
            for a in args {
                push_op(a, &mut out);
            }
            if let Some(d) = dst {
                push_reg(d, &mut out);
            }
        }
        V::Label(_) | V::Jmp(_) | V::Jcc { .. } => {}
        V::Ret(o) => {
            if let Some(o) = o {
                push_op(o, &mut out);
            }
        }
    }
    out
}

fn push_reg(r: &Reg, out: &mut Vec<u32>) {
    if let Reg::V(v) = r {
        out.push(*v);
    }
}

fn push_op(o: &Operand, out: &mut Vec<u32>) {
    if let Operand::Reg(Reg::V(v)) = o {
        out.push(*v);
    }
}
