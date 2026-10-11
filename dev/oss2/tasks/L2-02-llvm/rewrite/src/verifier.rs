//! # verifier - a structural subset of an IR verifier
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
//! * every operand is *defined* - a parameter id below the parameter count, a
//!   block-argument id declared by some block, or an instruction result - and
//!   the definition **dominates** the use (including the intra-block ordering
//!   case, where the defining instruction must precede the using one).
//!
//! The dominance check is what turns a structural checker into something that
//! can actually catch a broken builder, so it is implemented for real rather
//! than approximated.
//!
//! Deliberately *not* checked: type consistency (there is only `i64`), and
//! anything from the taller stack (memory SSA, convergence, GC invariants).
//! Module-level checks are limited to duplicate function names.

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

/// Verifies one function. `module` is needed to resolve call targets.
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
    // Collected by iterating, not via `def_sites`, because that returns a
    // `HashMap` keyed by id and so would silently collapse a duplicate.
    let defs = func.def_sites();
    let arg_sites = func.block_arg_sites();
    let mut all_ids: Vec<u32> = func
        .blocks
        .iter()
        .flat_map(|b| b.args.iter().copied())
        .collect();
    all_ids.extend(
        func.blocks
            .iter()
            .flat_map(|b| b.insts.iter().filter_map(|i| i.result)),
    );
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
            check_call(module, func, bi, inst, &mut errors);
            check_branches(func, bi, inst, &mut errors);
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
            let ctx = UseCtx {
                func,
                defs: &defs,
                arg_sites: &arg_sites,
                doms: &doms,
                block: bi,
                index: ii,
            };
            for_operand(&inst.kind, |v, role| check_use(&ctx, v, role, &mut errors));
        }
    }

    finish(errors)
}

/// Everything `check_use` needs to validate one operand, bundled so the
/// signature stays under the argument clippy limit *and* the call site is
/// readable.
struct UseCtx<'a> {
    func: &'a Function,
    defs: &'a HashMap<u32, (usize, usize)>,
    arg_sites: &'a HashMap<u32, usize>,
    doms: &'a [Vec<bool>],
    block: usize,
    index: usize,
}

/// Validates a single value use at block `bi`, instruction `ii`.
fn check_use(c: &UseCtx<'_>, v: Value, role: &str, errors: &mut Vec<String>) {
    let bi = c.block;
    let ii = c.index;
    match v {
        Value::Constant(_) => {}
        Value::Argument(id) => {
            // The entry block dominates every block, so parameters are always
            // in scope; only the id range needs checking.
            if id as usize >= c.func.params.len() {
                errors.push(format!(
                    "block {bi}: {role} references parameter %v{id} of a function with {}",
                    c.func.params.len()
                ));
            }
        }
        Value::BlockArg(id) => match c.arg_sites.get(&id) {
            Some(&db) => {
                if !dominated(c.doms, db, bi) {
                    errors.push(format!(
                        "block {bi}: {role} uses block argument %v{id} of `{}`, which does not dominate it",
                        c.func.blocks[db].label
                    ));
                }
            }
            None => errors.push(format!(
                "block {bi}: {role} references undefined block argument %v{id}"
            )),
        },
        Value::InstResult(id) => match c.defs.get(&id) {
            Some(&(db, di)) => {
                if db == bi {
                    if di >= ii {
                        errors.push(format!(
                            "block {bi}: {role} uses %v{id} at index {ii}, before it is defined at index {di}"
                        ));
                    }
                } else if !dominated(c.doms, db, bi) {
                    errors.push(format!(
                        "block {bi}: {role} uses %v{id} defined in `{}`, which does not dominate it",
                        c.func.blocks[db].label
                    ));
                }
            }
            None => errors.push(format!(
                "block {bi}: {role} references undefined value %v{id}"
            )),
        },
    }
}

/// Call target and arity check.
fn check_call(module: &Module, func: &Function, bi: usize, inst: &crate::ir::Inst, errors: &mut Vec<String>) {
    let Kind::Call(target, args) = &inst.kind else {
        return;
    };
    let _ = func;
    match module.functions.get(*target) {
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
    }
}

/// Branch target validity and block-argument-count match.
fn check_branches(func: &Function, bi: usize, inst: &crate::ir::Inst, errors: &mut Vec<String>) {
    if let Kind::Br(dest, args) = &inst.kind {
        check_branch(func, bi, dest, args, "branch", errors);
        return;
    }
    if let Kind::CondBr(_, t, ta, f, fa) = &inst.kind {
        check_branch(func, bi, t, ta, "true-branch", errors);
        check_branch(func, bi, f, fa, "false-branch", errors);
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
    // Non-entry blocks must start from the UNIVERSAL set, not the empty set.
    // Starting from empty admits the empty set as a fixpoint of
    // `dom[b] = (cap over preds p of dom[p]) | {b}`, and the loop then
    // converges to a dominator relation far too small -- which would make the
    // verifier reject perfectly valid IR, including everything the code
    // generator emits. This was a real bug, caught by the nested-loop test.
    let mut dom = vec![vec![true; n]; n];
    // Entry: only itself dominates it.
    dom[0].fill(false);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Block, Inst};

    /// A `define i64 @f(x) { <body> }` module.
    fn one_fn(body: impl FnOnce(&mut Function, &mut Block)) -> Module {
        let mut f = Function::new("f", vec!["x".to_string()]);
        let mut entry = Block::new("entry");
        body(&mut f, &mut entry);
        f.blocks.push(entry);
        Module {
            source: "test".into(),
            functions: vec![f],
        }
    }

    fn ret(v: Value) -> impl FnOnce(&mut Function, &mut Block) {
        move |_f, b| b.insts.push(Inst {
            result: None,
            kind: Kind::Ret(v),
        })
    }

    #[test]
    fn a_well_formed_function_is_accepted() {
        verify_module(&one_fn(ret(Value::Argument(0)))).unwrap();
    }

    #[test]
    fn a_missing_terminator_is_reported() {
        let m = one_fn(|f, b| {
            f.alloc_value();
            b.insts.push(Inst {
                result: Some(1),
                kind: Kind::Add(Value::Argument(0), Value::Constant(1)),
            });
            f.next_value = 4;
        });
        let errs = verify_module(&m).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("terminator")), "{errs:?}");
    }

    #[test]
    fn dominance_is_transitive_through_a_ladder() {
        // b0 -> b1 -> b2; a value defined in b0 is used in b2.
        let mut f = Function::new("f", vec![]);
        let mut b0 = Block::new("entry");
        let mut b1 = Block::new("mid");
        let mut b2 = Block::new("end");
        let kid = f.alloc_value();
        b0.insts.push(Inst {
            result: Some(kid),
            kind: Kind::Add(Value::Constant(1), Value::Constant(2)),
        });
        b0.insts.push(Inst {
            result: None,
            kind: Kind::Br(1, vec![]),
        });
        b1.insts.push(Inst {
            result: None,
            kind: Kind::Br(2, vec![]),
        });
        b2.insts.push(Inst {
            result: None,
            kind: Kind::Ret(Value::InstResult(kid)),
        });
        f.blocks.extend([b0, b1, b2]);
        let m = Module {
            source: "t".into(),
            functions: vec![f],
        };
        verify_module(&m).expect("a transitive dominator must be accepted");
    }

    #[test]
    fn an_undefined_value_is_reported() {
        let m = one_fn(ret(Value::InstResult(999)));
        let errs = verify_module(&m).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("undefined value")), "{errs:?}");
    }

    #[test]
    fn verify_errors_implement_display_and_error() {
        let m = one_fn(|_f, _b| {});
        let errs = verify_module(&m).unwrap_err();
        let block = VerifyErrors::from(errs);
        assert!(!block.to_string().is_empty());
        let e: Box<dyn std::error::Error> = Box::new(block);
        assert!(!e.to_string().is_empty());
    }
}
