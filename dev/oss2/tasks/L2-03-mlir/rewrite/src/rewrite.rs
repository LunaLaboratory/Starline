//! Pattern-rewrite driver with fixpoint iteration.
//!
//! Design (a lightweight analogue of MLIR's PatternRewriter/RewriteDriver):
//!
//! * A [`RewritePattern`] matches one op and either rewrites it
//!   ([`PatternResult::Applied`]), declines ([`PatternResult::NoMatch`]) or
//!   explicitly abstains ([`PatternResult::MatchFailure`], e.g. because
//!   preconditions failed — the driver then tries the next pattern).
//! * Each pattern carries a **benefit**; the driver tries patterns sorted by
//!   descending benefit, mirroring MLIR's "highest benefit first" rule
//!   (here it is a plain integer, no pattern-specificity ordering).
//! * The driver loops: snapshot the ops in pre-order, try every pattern on
//!   every op, and repeat until a full pass applies nothing (fixpoint) or
//!   `max_iterations` is hit (reported as *not converged*).
//! * Afterwards a dead-op cleanup pass removes pure ops (constants,
//!   arithmetic, comparisons) whose results are all unused — the same idea
//!   as MLIR's canonicalizer removing dead ops, minus the side-effect
//!   analysis machinery (only a fixed whitelist of pure ops is erased).

use crate::ir::{Attribute, Ir, OpId, Value};
use crate::toycalc::{self, eval_predicate};

/// Outcome of applying a pattern to one op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternResult {
    /// The pattern does not apply to this op.
    NoMatch,
    /// The pattern applies and rewrote the IR.
    Applied,
    /// The pattern matched the op but abstained from rewriting (precondition
    /// failed); the driver keeps trying other patterns.
    MatchFailure,
}

/// A rewrite pattern.
pub trait RewritePattern {
    fn name(&self) -> &str;
    /// Higher benefits are tried first (MLIR's `PatternBenefit`).
    fn benefit(&self) -> i64 {
        1
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult;
}

/// Summary of a driver run.
#[derive(Clone, Debug)]
pub struct RewriteReport {
    /// number of full passes performed
    pub iterations: usize,
    /// number of successful pattern applications
    pub rewrites_applied: usize,
    /// pure ops removed by the cleanup pass
    pub dead_ops_removed: usize,
    /// true if a full pass applied nothing (fixpoint reached)
    pub converged: bool,
}

impl std::fmt::Display for RewriteReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.converged {
            write!(
                f,
                "converged after {} iteration(s): {} rewrite(s) applied, {} dead op(s) removed",
                self.iterations, self.rewrites_applied, self.dead_ops_removed
            )
        } else {
            write!(
                f,
                "did NOT converge within {} iteration(s): {} rewrite(s) applied",
                self.iterations, self.rewrites_applied
            )
        }
    }
}

/// The driver: a set of patterns plus an iteration cap.
pub struct RewriteDriver {
    patterns: Vec<Box<dyn RewritePattern>>,
    max_iterations: usize,
}

impl Default for RewriteDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl RewriteDriver {
    pub fn new() -> Self {
        RewriteDriver {
            patterns: Vec::new(),
            max_iterations: 100,
        }
    }

    pub fn with_max_iterations(mut self, n: usize) -> Self {
        self.max_iterations = n.max(1);
        self
    }

    pub fn add_pattern<P: RewritePattern + 'static>(&mut self, pattern: P) {
        self.patterns.push(Box::new(pattern));
    }

    /// The default toycalc pattern set: constant folding (benefit 10),
    /// mul-by-zero (6) and the x+0 / x*1 identities (5).
    pub fn toycalc_default() -> Self {
        let mut d = Self::new();
        d.add_pattern(FoldAdd);
        d.add_pattern(FoldMul);
        d.add_pattern(FoldCmp);
        d.add_pattern(MulZero);
        d.add_pattern(AddZero);
        d.add_pattern(MulOne);
        d
    }

    pub fn run(&self, ir: &mut Ir) -> RewriteReport {
        // highest benefit first (stable for equal benefits)
        let mut patterns: Vec<&dyn RewritePattern> =
            self.patterns.iter().map(|b| b.as_ref()).collect();
        patterns.sort_by(|a, b| b.benefit().cmp(&a.benefit()));

        let mut iterations = 0usize;
        let mut rewrites_applied = 0usize;
        let mut converged = false;

        while iterations < self.max_iterations {
            iterations += 1;
            let mut applied_any = false;
            for op in ir.ops_in_preorder() {
                if ir.block_of_op(op).is_none() {
                    continue; // tombstone (erased by an earlier pattern)
                }
                for pat in &patterns {
                    match pat.apply(ir, op) {
                        PatternResult::Applied => {
                            applied_any = true;
                            rewrites_applied += 1;
                            break;
                        }
                        PatternResult::NoMatch | PatternResult::MatchFailure => {}
                    }
                }
            }
            if !applied_any {
                converged = true;
                break;
            }
        }

        let dead_ops_removed = cleanup_dead_ops(ir);
        RewriteReport {
            iterations,
            rewrites_applied,
            dead_ops_removed,
            converged,
        }
    }
}

// ------------------------------------------------------------------
// helpers for patterns
// ------------------------------------------------------------------

/// If `v` is produced by a `toycalc.const` with an integer value, return it.
pub fn const_int_of(ir: &Ir, v: &Value) -> Option<i64> {
    match ir.value_def(v.id) {
        crate::ir::ValueDef::OpResult(op, _) => {
            let opd = ir.op(op);
            if opd.name == toycalc::CONST {
                match opd.attr("value") {
                    Some(Attribute::Int(n)) => Some(*n),
                    _ => None,
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Replace all uses of `op`'s (single) result with `with` and erase `op`.
fn replace_result_with(ir: &mut Ir, op: OpId, with: Value) -> PatternResult {
    let result = match ir.op(op).results.first() {
        Some(v) => v.clone(),
        None => return PatternResult::NoMatch,
    };
    ir.replace_all_uses(&result, &with);
    ir.erase_op(op);
    PatternResult::Applied
}

/// Fold a 2-operand/1-result integer op into a new `toycalc.const`.
fn fold_int_op(ir: &mut Ir, op: OpId, f: impl FnOnce(i64, i64) -> i64) -> PatternResult {
    let (a, b, result, ty) = {
        let opd = ir.op(op);
        if opd.operands.len() != 2 || opd.results.len() != 1 {
            return PatternResult::NoMatch;
        }
        let a = match const_int_of(ir, &opd.operands[0]) {
            Some(v) => v,
            None => return PatternResult::NoMatch,
        };
        let b = match const_int_of(ir, &opd.operands[1]) {
            Some(v) => v,
            None => return PatternResult::NoMatch,
        };
        (a, b, opd.results[0].clone(), opd.results[0].ty.clone())
    };
    let block = match ir.block_of_op(op) {
        Some(b) => b,
        None => return PatternResult::NoMatch,
    };
    let new_op = ir.alloc_op(toycalc::CONST);
    ir.op_mut(new_op).set_attr("value", Attribute::Int(f(a, b)));
    let new_v = ir.add_op_result(new_op, ty);
    ir.insert_op_before(block, new_op, op);
    ir.replace_all_uses(&result, &new_v);
    ir.erase_op(op);
    PatternResult::Applied
}

// ------------------------------------------------------------------
// built-in patterns
// ------------------------------------------------------------------

/// `toycalc.add(c1, c2) -> const(c1 + c2)` (wrapping arithmetic).
pub struct FoldAdd;

impl RewritePattern for FoldAdd {
    fn name(&self) -> &str {
        "toycalc.fold-add"
    }
    fn benefit(&self) -> i64 {
        10
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult {
        if ir.op(op).name != toycalc::ADD {
            return PatternResult::NoMatch;
        }
        fold_int_op(ir, op, |a, b| a.wrapping_add(b))
    }
}

/// `toycalc.mul(c1, c2) -> const(c1 * c2)`.
pub struct FoldMul;

impl RewritePattern for FoldMul {
    fn name(&self) -> &str {
        "toycalc.fold-mul"
    }
    fn benefit(&self) -> i64 {
        10
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult {
        if ir.op(op).name != toycalc::MUL {
            return PatternResult::NoMatch;
        }
        fold_int_op(ir, op, |a, b| a.wrapping_mul(b))
    }
}

/// `toycalc.cmp P(c1, c2) -> const(0 or 1)`.
pub struct FoldCmp;

impl RewritePattern for FoldCmp {
    fn name(&self) -> &str {
        "toycalc.fold-cmp"
    }
    fn benefit(&self) -> i64 {
        10
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult {
        let opd = ir.op(op);
        if opd.name != toycalc::CMP || opd.operands.len() != 2 || opd.results.len() != 1 {
            return PatternResult::NoMatch;
        }
        let pred = match opd.attr("predicate") {
            Some(Attribute::Str(s)) => s.clone(),
            _ => return PatternResult::MatchFailure,
        };
        let a = match const_int_of(ir, &opd.operands[0]) {
            Some(v) => v,
            None => return PatternResult::NoMatch,
        };
        let b = match const_int_of(ir, &opd.operands[1]) {
            Some(v) => v,
            None => return PatternResult::NoMatch,
        };
        let result = opd.results[0].clone();
        let ty = opd.results[0].ty.clone();
        let block = match ir.block_of_op(op) {
            Some(b) => b,
            None => return PatternResult::NoMatch,
        };
        let folded = match eval_predicate(&pred, a, b) {
            Some(v) => v,
            None => return PatternResult::MatchFailure,
        } as i64;
        let new_op = ir.alloc_op(toycalc::CONST);
        ir.op_mut(new_op).set_attr("value", Attribute::Int(folded));
        let new_v = ir.add_op_result(new_op, ty);
        ir.insert_op_before(block, new_op, op);
        ir.replace_all_uses(&result, &new_v);
        ir.erase_op(op);
        PatternResult::Applied
    }
}

/// `toycalc.add %x, 0 -> %x` and `toycalc.add 0, %x -> %x`.
pub struct AddZero;

impl RewritePattern for AddZero {
    fn name(&self) -> &str {
        "toycalc.add-zero"
    }
    fn benefit(&self) -> i64 {
        5
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult {
        let opd = ir.op(op);
        if opd.name != toycalc::ADD || opd.operands.len() != 2 {
            return PatternResult::NoMatch;
        }
        if const_int_of(ir, &opd.operands[1]) == Some(0) {
            return replace_result_with(ir, op, opd.operands[0].clone());
        }
        if const_int_of(ir, &opd.operands[0]) == Some(0) {
            return replace_result_with(ir, op, opd.operands[1].clone());
        }
        PatternResult::NoMatch
    }
}

/// `toycalc.mul %x, 1 -> %x` and `toycalc.mul 1, %x -> %x`.
pub struct MulOne;

impl RewritePattern for MulOne {
    fn name(&self) -> &str {
        "toycalc.mul-one"
    }
    fn benefit(&self) -> i64 {
        5
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult {
        let opd = ir.op(op);
        if opd.name != toycalc::MUL || opd.operands.len() != 2 {
            return PatternResult::NoMatch;
        }
        if const_int_of(ir, &opd.operands[1]) == Some(1) {
            return replace_result_with(ir, op, opd.operands[0].clone());
        }
        if const_int_of(ir, &opd.operands[0]) == Some(1) {
            return replace_result_with(ir, op, opd.operands[1].clone());
        }
        PatternResult::NoMatch
    }
}

/// `toycalc.mul %x, 0 -> 0` (replace with the zero constant itself).
pub struct MulZero;

impl RewritePattern for MulZero {
    fn name(&self) -> &str {
        "toycalc.mul-zero"
    }
    fn benefit(&self) -> i64 {
        6
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult {
        let opd = ir.op(op);
        if opd.name != toycalc::MUL || opd.operands.len() != 2 {
            return PatternResult::NoMatch;
        }
        if const_int_of(ir, &opd.operands[1]) == Some(0) {
            return replace_result_with(ir, op, opd.operands[1].clone());
        }
        if const_int_of(ir, &opd.operands[0]) == Some(0) {
            return replace_result_with(ir, op, opd.operands[0].clone());
        }
        PatternResult::NoMatch
    }
}

// ------------------------------------------------------------------
// dead-op cleanup
// ------------------------------------------------------------------

/// Ops considered pure and therefore erasable when their results are unused.
pub fn is_pure_op(name: &str) -> bool {
    matches!(
        name,
        toycalc::CONST | toycalc::ADD | toycalc::MUL | toycalc::CMP
    )
}

/// Repeatedly erase pure ops whose results all have zero uses.
pub fn cleanup_dead_ops(ir: &mut Ir) -> usize {
    let mut removed = 0usize;
    loop {
        let mut any = false;
        for op in ir.ops_in_preorder() {
            let (name, results) = {
                let opd = ir.op(op);
                (opd.name.clone(), opd.results.clone())
            };
            if results.is_empty() || !is_pure_op(&name) {
                continue;
            }
            if results.iter().all(|v| ir.use_count(v) == 0) {
                ir.erase_op(op);
                removed += 1;
                any = true;
            }
        }
        if !any {
            break;
        }
    }
    removed
}

// ------------------------------------------------------------------
// test-only patterns (exposed for integration tests)
// ------------------------------------------------------------------

/// A pattern that always reports Applied without touching the IR; used to
/// exercise the iteration cap / "not converged" reporting.
pub struct NoOpPattern;

impl RewritePattern for NoOpPattern {
    fn name(&self) -> &str {
        "test.noop"
    }
    fn benefit(&self) -> i64 {
        1
    }
    fn apply(&self, _ir: &mut Ir, op: OpId) -> PatternResult {
        // pretend we rewrote every op
        let _ = op;
        PatternResult::Applied
    }
}

/// `toycalc.add(x, 0) -> x` with configurable benefit (benefit-ordering test).
pub struct AddZeroKeepLeft {
    pub benefit: i64,
}

impl RewritePattern for AddZeroKeepLeft {
    fn name(&self) -> &str {
        "test.add-zero-keep-left"
    }
    fn benefit(&self) -> i64 {
        self.benefit
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult {
        let opd = ir.op(op);
        if opd.name != toycalc::ADD || opd.operands.len() != 2 {
            return PatternResult::NoMatch;
        }
        if const_int_of(ir, &opd.operands[1]) == Some(0) {
            return replace_result_with(ir, op, opd.operands[0].clone());
        }
        PatternResult::NoMatch
    }
}

/// `toycalc.add(x, 0) -> the zero constant` with configurable benefit.
pub struct AddZeroKeepRight {
    pub benefit: i64,
}

impl RewritePattern for AddZeroKeepRight {
    fn name(&self) -> &str {
        "test.add-zero-keep-right"
    }
    fn benefit(&self) -> i64 {
        self.benefit
    }
    fn apply(&self, ir: &mut Ir, op: OpId) -> PatternResult {
        let opd = ir.op(op);
        if opd.name != toycalc::ADD || opd.operands.len() != 2 {
            return PatternResult::NoMatch;
        }
        if const_int_of(ir, &opd.operands[1]) == Some(0) {
            return replace_result_with(ir, op, opd.operands[1].clone());
        }
        PatternResult::NoMatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::Type;
    use crate::toycalc::ToycalcBuilder;

    #[test]
    fn cleanup_removes_only_pure_dead_ops() {
        let mut ir = Ir::new();
        {
            let root = ir.root_block();
            let mut b = ToycalcBuilder::new(&mut ir);
            let _c = b.const_i64(root, 1); // unused, pure -> removed
            let (_op, body) = b.func("f", &[Type::I64], &[Type::I64]);
            let arg = b.ir.block(body).args[0].clone();
            let a = b.add(body, arg.clone(), arg);
            b.ret(body, Some(a));
        }
        let removed = cleanup_dead_ops(&mut ir);
        assert_eq!(removed, 1, "exactly the unused constant should go, got {}", removed);
    }
}
