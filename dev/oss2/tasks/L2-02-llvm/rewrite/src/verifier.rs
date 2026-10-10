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
//! * every value id is unique and below the function's value counter,
//! * every operand is *defined* — a parameter id below the parameter count, a
//!   block-argument id declared by some block, or an instruction result — and
//!   the definition **dominates** the use (including the intra-block ordering
//!   case, where the defining instruction must precede the using one).
//!
//! The dominance check is what turns a structural checker into something that
//! can actually catch a broken builder, so it is implemented for real rather
//! than approximated.
//!
//! Deliberately *not* checked: type consistency (there is only `i64`), and
//! anything from the taller stack (memory SSA, convergence, GC invariants).

use crate::ir::{Function, Kind, Module, Value};
use std::collections::HashMap;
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
        if let Err(mut e) = verify_function(module, f) {
            errors.extend(e.drain(..).map(|m| format!("{}: {m}", f.name)));
        }
    }

    finish(errors)
}

/// Verifies one function. `module` is needed to check call targets and arity.
pub fn verify_function(module: &Module, func: &Function) -> VerifyResult {
    let mut errors = Vec::new();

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
        let dup = func
            .blocks
            .iter()
            .enumerate()
            .any(|(j, other)| j != i && other.label == b.label);
        if dup {
            errors.push(format!("block {i}: duplicate label `{}`", b.label));
        }
    }

    if !func.blocks[0].args.is_empty() {
        errors.push("entry block must not take arguments".to_string());
    }

    // --- value ids: unique, and inside the id space ----------------------
    let defs = func.def_sites();
    let arg_sites = func.block_arg_sites();
    let mut all_ids: Vec<u32> = defs.keys().copied().collect();
    all_ids.extend(arg_sites.keys().copied());
    all_ids.sort_unstable();
    for pair in all_ids.windows(2) {
        if pair[0] == pair[1] {
            errors.push(format!("value %v{} is defined more than once", pair[0]));
        }
    }
    for id in &all_ids {
        if *id >= func.next_value {
            errors.push(format!("value %v{id} exceeds the function value counter"));
        }
    }

    // --- per-block static checks ----------------------------------------
    for (bi, b) in func.blocks.iter().enumerate() {
        for (ii, inst) in b.insts.iter().enumerate() {
            if inst.is_terminator() {
                if ii + 1 != b.insts.len() {
                    errors.push(format!(
                        "block {bi} (`{}`): terminator at index {ii} is not the last instruction",
                        b.label
                    ));
                }
                if inst.result.is_some() {
                    errors.push(format!("block {bi}: terminator must not define a value"));
                }
            }
            check_terminator(module, func, bi, inst, &mut errors);
        }
        if b.terminator().is_none() {
            errors.push(format!(
                "block {bi} (`{}`): block does not end in a terminator",
                b.label
            ));
        }
    }

    // --- uses must be defined and dominating -----------------------------
    let doms = dominators(func);
    for (bi, b) in func.blocks.iter().enumerate() {
        for (ii, inst) in b.insts.iter().enumerate() {
            for_operand(&inst.kind, |v, role| {
                check_use(func, &defs, &arg_sites, &doms, bi, ii, v, role, &mut errors)
            });
        }
    }

    finish(errors)
}

/// Validates a single value use at block `bi`, instruction `ii`.
fn check_use(
    func: &Function,
    defs: &std::collections::HashMap<u32, (usize, usize)>,
    arg_sites: &std::collections::HashMap<u32, usize>,
    doms: &[Vec<bool>],
    bi: usize,
    ii: usize,
    v: Value,
    role: &str,
    errors: &mut Vec<String>,
) {
    match v {
        Value::Constant(_) => {}
        Value::Argument(id) => {
            // The entry block dominates every block, so parameters are always
            // in scope; only the id range needs checking.
            if id as usize >= func.params.len() {
                errors.push(format!(
                    "block {bi}: {role} references parameter %v{id} of a function with {}",
                    func.params.len()
                ));
            }
        }
        Value::BlockArg(id) => match arg_sites.get(&id) {
            Some(&db) => {
                if !dominated(doms, db, bi) {
                    errors.push(format!(
                        "block {bi}: {role} uses block argument %v{id} of `{}`, which does not dominate it",
                        func.blocks[db].label
                    ));
                }
            }
            None => errors.push(format!(
                "block {bi}: {role} references undefined block argument %v{id}"
            )),
        },
        Value::InstResult(id) => match defs.get(&id) {
            Some(&(db, di)) => {
                if db == bi {
                    if di >= ii {
                        errors.push(format!(
                            "block {bi}: {role} uses %v{id} at index {ii}, before it is defined at index {di}"
                        ));
                    }
                } else if !dominated(doms, db, bi) {
                    errors.push(format!(
                        "block {bi}: {role} uses %v{id} defined in `{}`, which does not dominate it",
                        func.blocks[db].label
                    ));
                }
            }
            None => errors.push(format!(
                "block {bi}: {role} references undefined value %v{id}"
            )),
        },
    }
}

/// Branch target, arity and block-argument-count checks for one instruction.
fn check_terminator(module: &Module, func: &Function, bi: usize, inst: &crate::ir::Inst, errors: &mut Vec<String>) {
    match &inst.kind {
        Kind::Br(dest, args) => {
            check_branch(func, bi, dest, args, "branch", errors);
        }
        Kind::CondBr(_, t, targs, f, fargs) => {
            check_branch(func, bi, t, targs, "true-branch", errors);
            check_branch(func, bi, f, fargs, "false-branch", errors);
        }
        Kind::Call(target, args) => match module.functions.get(*target) {
            None => errors.push(format!("block {bi}: call to invalid function {target}")),
            Some(f) => {
                if f.params.len() != args.len() {
                    errors.push(format!(
                        "block {bi}: call to `{}` passes {} argument(s) but its arity is {}",
                        f.name,
                        args.len(),
                        f.params.len()
                    ));
                }
            }
        },
        Kind::Ret(_)
        | Kind::Add(..)
        | Kind::Sub(..)
        | Kind::Mul(..)
        | Kind::SDiv(..)
        | Kind::SRem(..)
        | Kind::ICmp(..) => {}
    }
}

fn check_branch(
    func: &Function,
    bi: usize,
    dest: &usize,
    args: &[Value],
    which: &str,
    errors: &mut Vec<String>,
) {
    if *dest >= func.blocks.len() {
        errors.push(format!("block {bi}: {which} to invalid block {dest}"));
        return;
    }
    let want = func.blocks[*dest].args.len();
    if want != args.len() {
        errors.push(format!(
            "block {bi}: {which} to `{}` passes {} argument(s) but the block takes {want}",
            func.blocks[*dest].label,
            args.len()
        ));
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

/// Computes, for every block, the set of blocks that dominate it.
///
/// `doms[b][d]` is true when `d` dominates `b`. Standard iterative data-flow
/// with intersection over predecessors. Unreachable blocks keep the empty
/// answer, so a broken CFG cannot be used to paper over a real violation.
pub fn dominators(func: &Function) -> Vec<Vec<bool>> {
    let n = func.blocks.len();
    if n == 0 {
        return Vec::new();
    }
    let mut dom = vec![vec![false; n]; n];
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
                for (i, v) in dom[p].iter().enumerate() {
                    new_dom[i] &= *v;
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

/// True when block `def` dominates block `user`. A block dominates itself.
pub fn dominated(doms: &[Vec<bool>], def: usize, user: usize) -> bool {
    def == user || doms.get(user).and_then(|r| r.get(def)).copied() == Some(true)
}

/// Visits every value operand of `kind`, tagging it with its role for errors.
fn for_operand<F: FnMut(Value, &str)>(kind: &Kind, mut f: F) {
    use Kind::*;
    let op = "operand";
    match kind {
        Add(x, y) | Sub(x, y) | Mul(x, y) | SDiv(x, y) | SRem(x, y) | ICmp(_, x, y) => {
            f(*x, op);
            f(*y, op);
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

/// A convenience newtype for formatting a whole failure block.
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
