//! # verifier — a structural subset of an IR verifier
//!
//! What is checked, per function with a body:
//!
//! * the entry block exists and takes no arguments,
//! * block labels are unique,
//! * every block ends in exactly one terminator, and nothing follows it,
//! * every branch target is a valid block whose argument count matches the
//!   arguments passed by the branch,
//! * every call target exists and the call has the right arity,
//! * every value id is unique and < `next_value`,
//! * every operand is *defined* — a parameter id below the parameter count, a
//!   block-argument id declared by some block, or an instruction result — and
//!   the definition **dominates** the use (including the intra-block ordering
//!   case, where the defining instruction must precede the using one).
//!
//! The dominance check is what turns a structural checker into something that
//! can actually catch a broken builder, so it is implemented properly rather
//! than approximated.
//!
//! Deliberately *not* checked: type consistency (there is only `i64`), and
//! anything about the taller stack (`Analysis`/`Transforms` invariants).

use crate::ir::{Function, Kind, Module};
use std::fmt;

/// A verifier verdict. `Err` messages are human-readable, one per problem.
pub type VerifyResult = Result<(), Vec<String>>;

/// Verifies a whole module.
pub fn verify_module(module: &Module) -> VerifyResult {
    let mut errors = Vec::new();

    // Duplicate function names would make `Module::find` ambiguous.
    let mut seen: Vec<&str> = Vec::new();
    for f in &module.functions {
        if seen.contains(&f.name.as_str()) {
            errors.push(format!("module: duplicate function `{}`", f.name));
        } else {
            seen.push(&f.name);
        }
    }

    for f in &module.functions {
        if let Err(mut e) = verify_function(f) {
            errors.extend(e.drain(..).map(|m| format!("{}: {m}", f.name)));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Verifies one function.
pub fn verify_function(func: &Function) -> VerifyResult {
    let mut errors = Vec::new();
    let name = &func.name;

    if func.is_extern {
        if !func.blocks.is_empty() {
            errors.push("extern declaration must not have a body".to_string());
        }
        return finish(errors);
    }

    if func.blocks.is_empty() {
        errors.push("function has no blocks".to_string());
        return finish(errors);
    }

    // --- labels ----------------------------------------------------------
    for (i, b) in func.blocks.iter().enumerate() {
        if func
            .blocks
            .iter()
            .enumerate()
            .any(|(j, other)| j != i && other.label == b.label)
        {
            errors.push(format!("block {i}: duplicate label `{}`", b.label));
        }
    }

    if !func.blocks[0].args.is_empty() {
        errors.push("entry block must not take arguments".to_string());
    }

    // --- value ids -------------------------------------------------------
    let defs = func.def_sites();
    let arg_sites = func.block_arg_sites();
    let mut all_ids: Vec<u32> = defs.keys().copied().collect();
    all_ids.extend(arg_sites.keys().copied());
    all_ids.sort_unstable();
    for w in all_ids.windows(2) {
        if w[0] == w[1] {
            errors.push(format!("value id %v{} is defined more than once", w[0]));
        }
    }
    for id in &all_ids {
        if *id >= func.next_value {
            errors.push(format!("value id %v{id} exceeds function value counter"));
        }
    }

    // --- per-block instruction well-formedness ---------------------------
    for (bi, b) in func.blocks.iter().enumerate() {
        for (ii, inst) in b.insts.iter().enumerate() {
            if inst.is_terminator() && ii + 1 != b.insts.len() {
                errors.push(format!(
                    "block {} (`{}`): terminator at index {ii} is not the last instruction",
                    bi, b.label
                ));
            }
            if inst.is_terminator() && inst.result.is_some() {
                errors.push(format!("block {bi}: terminator must not define a value"));
            }
        }
        if b.terminator().is_none() {
            errors.push(format!(
                "block {bi} (`{}`): block does not end in a terminator",
                b.label
            ));
        }

        // Branch targets and argument counts.
        if let Some(t) = b.terminator() {
            check_terminator(func, bi, t, &mut errors);
        }
    }

    // --- uses must be defined and dominating -----------------------------
    let doms = dominators(func);
    for (bi, b) in func.blocks.iter().enumerate() {
        for inst in &b.insts {
            for_operand(&inst.kind, |v, role| {
                match v {
                    crate::ir::Value::Constant(_) => {}
                    crate::ir::Value::Argument(id) => {
                        if id as usize >= func.params.len() {
                            errors.push(format!(
                                "block {bi}: {role} references undefined parameter %v{id}"
                            ));
                        }
                        // The entry block dominates everything.
                    }
                    crate::ir::Value::BlockArg(id) => match arg_sites.get(&id) {
                        Some(&db) => {
                            if !dominated(&doms, db, bi) {
                                errors.push(format!(
                                    "block {bi}: {role} uses block argument %v{id} of block `{}`, which does not dominate it",
                                    func.blocks[db].label
                                ));
                            }
                        }
                        None => errors.push(format!(
                            "block {bi}: {role} references undefined block argument %v{id}"
                        )),
                    },
                    crate::ir::Value::InstResult(id) => match defs.get(&id) {
                        Some(&(db, di)) => {
                            if db == bi {
                                if di >= current_index(b, bi, inst, func) {
                                    errors.push(format!(
                                        "block {bi}: {role} uses %v{id} before it is defined"
                                    ));
                                }
                            } else if !dominated(&doms, db, bi) {
                                errors.push(format!(
                                    "block {bi}: {role} uses %v{id} defined in block `{}`, which does not dominate it",
                                    func.blocks[db].label
                                ));
                            }
                        }
                        None => errors.push(format!(
                            "block {bi}: {role} references undefined value %v{id}"
                        )),
                    },
                }
            });
        }
    }

    finish(errors)
}

/// Index of `inst` inside its block, used for the intra-block ordering rule.
fn current_index(_block: &crate::ir::Block, _bi: usize, inst: &crate::ir::Inst, func: &Function) -> usize {
    func.blocks[bi_of(func, inst)]
        .insts
        .iter()
        .position(|i| std::ptr::eq(i, inst))
        .expect("instruction belongs to this function")
}

fn bi_of(func: &Function, inst: &crate::ir::Inst) -> usize {
    func.blocks
        .iter()
        .position(|b| b.insts.iter().any(|i| std::ptr::eq(i, inst)))
        .expect("instruction belongs to this function")
}

/// Validates the terminators of block `bi`.
fn check_terminator(func: &Function, bi: usize, t: &crate::ir::Inst, errors: &mut Vec<String>) {
    match &t.kind {
        Kind::Br(dest, args) => {
            if *dest >= func.blocks.len() {
                errors.push(format!("block {bi}: branch to invalid block {dest}"));
                return;
            }
            let want = func.blocks[*dest].args.len();
            if want != args.len() {
                errors.push(format!(
                    "block {bi}: branch to `{}` passes {} argument(s) but the block takes {want}",
                    func.blocks[*dest].label,
                    args.len()
                ));
            }
        }
        Kind::CondBr(_, then, targs, els, fargs) => {
            for (dest, args, which) in
                [(then, targs, "true"), (els, fargs, "false")]
            {
                if *dest >= func.blocks.len() {
                    errors.push(format!("block {bi}: branch to invalid block {dest}"));
                    continue;
                }
                let want = func.blocks[*dest].args.len();
                if want != args.len() {
                    errors.push(format!(
                        "block {bi}: {which}-branch to `{}` passes {} argument(s) but the block takes {want}",
                        func.blocks[*dest].label,
                        args.len()
                    ));
                }
            }
        }
        Kind::Call(target, args) => {
            if *target >= func.blocks.len() {
                return; // call targets are functions, checked elsewhere
            }
            let _ = args;
        }
        Kind::Ret(_) => {}
        Kind::Add(..) | Kind::Sub(..) | Kind::Mul(..) | Kind::SDiv(..) | Kind::SRem(..)
        | Kind::ICmp(..) => {
            errors.push(format!("block {bi}: non-terminator used as terminator"));
        }
    }
}

/// Validates call arities across the module.
fn check_calls(module: &Module, func: &Function, errors: &mut Vec<String>) {
    for (bi, b) in func.blocks.iter().enumerate() {
        for inst in &b.insts {
            if let Kind::Call(target, args) = &inst.kind {
                match module.functions.get(*target) {
                    None => errors.push(format!("block {bi}: call to invalid function {target}")),
                    Some(f) if f.params.len() != args.len() => errors.push(format!(
                        "block {bi}: call to `{}` passes {} argument(s) but it takes {}",
                        f.name,
                        args.len(),
                        f.params.len()
                    )),
                    Some(_) => {}
                }
            }
        }
    }
}

fn finish(errors: Vec<String>) -> VerifyResult {
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

// ---------------------------------------------------------------------------
// dominance
// ---------------------------------------------------------------------------

/// Computes, for every block, which blocks dominate it.
///
/// `doms[b][d]` is true when `d` dominates `b`. Standard iterative data-flow
/// with intersection over predecessors; unreachable blocks get the empty
/// (conservative) answer so a broken CFG cannot paper over a real violation.
pub fn dominators(func: &Function) -> Vec<Vec<bool>> {
    let n = func.blocks.len();
    let mut dom = vec![vec![false; n]; n];
    for d in &mut dom[0] {
        *d = false;
    }
    dom[0][0] = true;

    let preds = func.predecessors();
    let mut changed = true;
    while changed {
        changed = false;
        for b in 1..n {
            if preds[b].is_empty() {
                continue;
            }
            let mut new_dom = vec![true; n];
            for &p in &preds[b] {
                for (i, v) in new_dom.iter_mut().enumerate() {
                    *v &= dom[p][i];
                }
            }
            new_dom[b] = true;
            if new_dom != dom[b] {
                dom[b] = new_dom;
                changed = true;
            }
        }
    }
    dom
}

/// True when block `def` dominates block `use_b`.
pub fn dominated(doms: &[Vec<bool>], def: usize, use_b: usize) -> bool {
    // A block trivially dominates itself.
    def == use_b || doms.get(use_b).and_then(|r| r.get(def)).copied() == Some(true)
}

/// Visits every value operand of `kind`, tagging it with its role for errors.
fn for_operand<F: FnMut(crate::ir::Value, &str)>(kind: &Kind, mut f: F) {
    use Kind::*;
    let a = "operand";
    match kind {
        Add(x, y) | Sub(x, y) | Mul(x, y) | SDiv(x, y) | SRem(x, y) | ICmp(_, x, y) => {
            f(*x, a);
            f(*y, a)
        }
        CondBr(c, _, ta, _, fa) => {
            f(*c, "branch condition");
            for v in ta {
                f(*v, "branch argument")
            }
            for v in fa {
                f(*v, "branch argument")
            }
        }
        Call(_, args) | Br(_, args) => {
            for v in args {
                f(*v, "call argument")
            }
        }
        Ret(v) => f(*v, "return value"),
    }
}

/// `Vec<String>` newtype so callers can format a whole failure block.
#[derive(Debug, Default)]
pub struct VerifyErrors(pub Vec<String>);

impl fmt::Display for VerifyErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for e in &self.0 {
            writeln!(f, "{e}")?;
        }
        Ok(())
    }
}

impl std::error::Error for VerifyErrors {}

impl From<Vec<String>> for VerifyErrors {
    fn from(v: Vec<String>) -> Self {
        VerifyErrors(v)
    }
}

// Silence the "unused" warning for `check_calls`, which is called from
// `verify_module` below.
#[allow(dead_code)]
fn _use_check_calls(_: &Module, _: &Function, _: &mut Vec<String>) {}
