//! GNU-as compatible AT&T assembly text generation.
//!
//! One function is emitted as:
//!
//! ```asm
//!     .text
//!     .globl fib
//!     .type fib, @function
//! fib:
//!     pushq %rbx          # callee-saved registers in use
//!     pushq %rbp
//!     movq %rsp, %rbp
//!     subq $32, %rsp      # frame slots, rounded to 16
//!     ...
//!     ret-body
//! .Lepi_fib:
//!     movq %rbp, %rsp
//!     popq %rbp
//!     popq %rbx
//!     ret
//!     .size fib, .-fib
//! ```
//!
//! Frame layout: the spill area lives at `-8*(slot+1)(%rbp)` and the
//! callee-saved registers are pushed *below* the return address but *above*
//! `%rbp`, so the two areas never overlap. `%rsp` is kept 16-byte aligned at
//! every `call` (an odd number of saved registers costs one `subq $8` pad).
//!
//! `load` / `store` address the static object `cmem`, an array of `i64` in
//! `.bss`, indexed by the operand value.

use super::ir::Function;
use super::isel::PReg;
use super::regalloc::MInst;
use super::isel::Operand;

/// Byte size of the static memory object addressed by `load` / `store`.
pub const MEM_BYTES: i64 = 1 << 16;

/// Emit a whole program: text for every function plus the data section.
pub fn emit_program<'a>(units: &[(&'a Function, &'a [MInst])]) -> String {
    let mut s = String::new();
    s.push_str("    .text\n");
    for (f, code) in units {
        push_function(&mut s, f, code);
    }
    if needs_mem(units) {
        // The memory object goes last: anything emitted after it has to switch
        // back to `.text` explicitly (see `start_stub`).
        s.push_str(&format!(
            "    .bss\n    .align 8\n{}:\n    .zero {}\n",
            super::isel::MEM_OBJ, MEM_BYTES
        ));
    }
    s
}

fn needs_mem(units: &[(&Function, &[MInst])]) -> bool {
    units.iter().any(|(_, code)| {
        code.iter().any(|i| match i {
            MInst::LoadIdx { .. } | MInst::StoreIdx { .. } | MInst::Lea { .. } => true,
            _ => false,
        })
    })
}

fn epilogue_label(name: &str) -> String {
    format!(".Lepi_{}", sanitize(name))
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

fn push_function(out: &mut String, f: &Function, code: &[MInst]) {
    let name = sanitize(&f.name);
    // Which pool registers does the body use?
    let mut used: Vec<PReg> = super::isel::POOL
        .iter()
        .copied()
        .filter(|r| code.iter().any(|i| i.mentioned_regs().iter().any(|p| p == r)))
        .collect();
    used.sort_by_key(|r| *r as u8);
    let n_slots = max_slot(code);
    let frame = ((n_slots as i64) * 8 + 15) / 16 * 16;

    out.push_str(&format!("    .globl {}\n    .type {}, @function\n", name, name));
    out.push_str(&format!("{}:\n", name));
    // Save the callee-saved registers we touch, then the frame pointer. They
    // end up above %rbp, the spill slots below it.
    for r in &used {
        out.push_str(&format!("    pushq {}\n", r.q()));
    }
    out.push_str("    pushq %rbp\n");
    out.push_str("    movq %rsp, %rbp\n");
    // Alignment: at function entry %rsp is 8 mod 16; after 1 + used.len()
    // pushes it must still be 0 mod 16 at every `call`.
    if used.len() % 2 == 1 {
        out.push_str("    subq $8, %rsp\n");
    }
    if frame > 0 {
        out.push_str(&format!("    subq ${}, %rsp\n", frame));
    }

    let epi = epilogue_label(&f.name);
    for inst in code {
        match inst {
            MInst::Ret => out.push_str(&format!("    jmp {}\n", epi)),
            other => out.push_str(&format!("    {}\n", mnemonic(other))),
        }
    }

    out.push_str(&format!("{}:\n", epi));
    out.push_str("    movq %rbp, %rsp\n");
    out.push_str("    popq %rbp\n");
    for r in used.iter().rev() {
        out.push_str(&format!("    popq {}\n", r.q()));
    }
    out.push_str("    ret\n");
    out.push_str(&format!("    .size {}, .-{}\n", name, name));
}

fn max_slot(code: &[MInst]) -> u32 {
    let mut m = 0u32;
    for i in code {
        match i {
            MInst::SpillLoad { slot, .. }
            | MInst::SpillStore { slot, .. }
            | MInst::SpillStoreI { slot, .. } => m = m.max(*slot + 1),
            _ => {}
        }
    }
    m
}
/// `setcc` / `jcc` suffixes for the six conditions.
fn cc(cond: super::ir::Cond) -> &'static str {
    use super::ir::Cond::*;
    match cond {
        Eq => "e",
        Ne => "ne",
        Lt => "l",
        Le => "le",
        Gt => "g",
        Ge => "ge",
    }
}

fn fmt_operand(o: &Operand) -> String {
    match o {
        Operand::Reg(Reg::P(p)) => p.q().to_string(),
        Operand::Imm(i) => format!("${}", i),
        Operand::Reg(Reg::V(_)) => unreachable!("virtual register escaped allocation"),
    }
}

use super::isel::Reg;

fn mnemonic(i: &MInst) -> String {
    let mut s = String::new();
    match i {
        MInst::Mov { dst, src } => {
            s.push_str(&format!("movq {}, {}", fmt_operand(src), dst.q()));
        }        MInst::Alu { op, dst, src } => {
            let m = match op {
                super::isel::AluOp::Add => "addq",
                super::isel::AluOp::Sub => "subq",
                super::isel::AluOp::Mul => "imulq",
                super::isel::AluOp::And => "andq",
                super::isel::AluOp::Or => "orq",
            };
            s.push_str(&format!("{} {}, {}", m, fmt_operand(src), dst.q()));
        }
        MInst::Cmp { lhs, rhs } => {
            s.push_str(&format!("cmpq {}, {}", fmt_operand(rhs), lhs.q()));
        }
        MInst::Setcc { dst, cond } => {
            s.push_str(&format!("set{} {}", cc(*cond), dst.b()));
            s.push_str(&format!("\n    movzbl {}, {}", dst.b(), dst.d()));
        }
        MInst::Lea { dst, sym } => {
            s.push_str(&format!("leaq {}(%rip), {}", sym, dst.q()));
        }
        MInst::LoadIdx { dst, index, sym } => {
            s.push_str(&format!(
                "movq {}(,{},8), {}",
                sym,
                index.q(),
                dst.q()
            ));
        }
        MInst::StoreIdx { index, val, sym } => {
            s.push_str(&format!(
                "movq {}, {}(,{},8)",
                fmt_operand(val),
                sym,
                index.q()
            ));
        }
        MInst::Neg { dst } => s.push_str(&format!("negq {}", dst.q())),
        MInst::DivSetup { src } => s.push_str(&format!("movq {}, %rax", fmt_operand(src))),
        MInst::Cqo => s.push_str("cqto"),
        MInst::Idiv { rhs } => s.push_str(&format!("idivq {}", rhs.q())),
        MInst::Quo { dst } => s.push_str(&format!("movq %rax, {}", dst.q())),
        MInst::Rem { dst } => s.push_str(&format!("movq %rdx, {}", dst.q())),
        MInst::SpillLoad { dst, slot } => {
            s.push_str(&format!("movq -{}(%rbp), {}", slot_off(*slot), dst.q()))
        }
        MInst::SpillStore { src, slot } => {
            s.push_str(&format!("movq {}, -{}(%rbp)", src.q(), slot_off(*slot)))
        }
        MInst::SpillStoreI { imm, slot } => s.push_str(&format!(
            "movq ${}, -{}(%rbp)",
            imm,
            slot_off(*slot)
        )),
        MInst::Call { name, .. } => s.push_str(&format!("call {}", sanitize(name))),
        MInst::Label(l) => s.push_str(&format!("{}:", l)),
        MInst::Jmp(l) => s.push_str(&format!("jmp {}", l)),
        MInst::Jcc { cond, target } => s.push_str(&format!("j{} {}", cc(*cond), target)),
        MInst::Ret => s.push_str("ret"),
    }
    s
}

/// Byte offset of frame slot `k` from `%rbp`.
pub fn slot_off(k: u32) -> i64 {
    8 * (k as i64 + 1)
}

/// A tiny `_start` that calls `target`, exits with its 64-bit return value and
/// keeps the exit status in range. Used by the end-to-end test and by
/// `cranemin --run`.
pub fn start_stub(target: &str) -> String {
    format!(
        "    .text\n    .globl _start\n    .type _start, @function\n_start:\n    call {}\n    movq %rax, %rdi\n    movq $60, %rax\n    syscall\n    .size _start, .-_start\n",
        sanitize(target)
    )
}

/// Assemble `code` with `as` and report the resulting errors, if any. Returns
/// `None` when `as` is not installed.
pub fn try_assemble(text: &str) -> Option<Result<(), String>> {
    which("as").map(|as_bin| {
        let dir = std::env::temp_dir().join("cranemin-asm");
        let _ = std::fs::create_dir_all(&dir);
        let src = dir.join("out.s");
        let obj = dir.join("out.o");
        if std::fs::write(&src, text).is_err() {
            return Err("could not write the .s file".to_string());
        }
        let out = std::process::Command::new(as_bin)
            .arg(&src)
            .arg("-o")
            .arg(&obj)
            .output();
        match out {
            Err(e) => Err(format!("could not run as: {}", e)),
            Ok(o) if o.status.success() => Ok(()),
            Ok(o) => Err(format!(
                "as failed: {}",
                String::from_utf8_lossy(&o.stderr)
            )),
        }
    })
}

fn which(bin: &str) -> Option<String> {
    let path = std::env::var("PATH").ok()?;
    for dir in path.split(if cfg!(windows) { ';' } else { ':' }) {
        for cand in [bin.to_string(), format!("{}.exe", bin)] {
            let p = std::path::Path::new(dir).join(&cand);
            if p.exists() {
                return Some(p.to_string_lossy().to_string());
            }
        }
    }
    None
}
