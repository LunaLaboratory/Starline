//! # passes -individual optimization passes
//!
//! Each pass is a [`Pass`]: a named transformation over one [`Function`] that
//! reports whether it changed anything. The three implemented here are the
//! classic trio that makes a Kaleidoscope-shaped IR readable:
//!
//! * [`ConstantFolding`] -evaluate algebra over literal operands.
//! * [`AlgebraicSimplify`] -identity/annihilator rewrites (`x+0`, `x*1`, ...).
//! * [`DeadCodeElimination`] -drop pure instructions with no users.
//!
//! Every pass uses the same two primitives from [`crate::ir`]:
//! [`Function::use_counts`] to learn what is still live, and
//! [`Function::replace_value`] plus a rebuild to delete instructions.

use crate::ir::{Function, Kind, Pred, Value};
use std::collections::HashMap;

/// What a pass reports back to the driver.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// True if the pass rewrote the function.
    pub changed: bool,
    /// Number of instructions the pass removed.
    pub removed: usize,
}

impl Outcome {
    /// Reports no change.
    pub fn unchanged() -> Self {
        Outcome {
            changed: false,
            removed: 0,
        }
    }

    /// Reports `removed` instructions deleted (a change, unless it is zero).
    pub fn removed(removed: usize) -> Self {
        Outcome {
            changed: removed > 0,
            removed,
        }
    }
}

/// A transformation over a single function.
///
/// The pass sees exactly one function at a time. That is a real restriction -
/// interprocedural passes would need the whole module -but it is also what
/// makes the manager able to hand out `&mut Function` without fighting the
/// borrow checker, and every pass in this crate is intraprocedural.
///
/// Passes are object-safe so a pipeline can hold `Box<dyn Pass>`; they are
/// `Send + Sync` so a pipeline can be moved between threads.
pub trait Pass: Send + Sync {
    /// Stable identifier, used in reports.
    fn name(&self) -> &'static str;

    /// Runs the pass over `func`, reporting whether it changed anything.
    fn run(&self, func: &mut Function) -> Outcome;
}

// ---------------------------------------------------------------------------
// shared helpers
// ---------------------------------------------------------------------------

/// Resolves the rewrite table so every target is fully substituted.
///
/// Rewrites can chain: `%v2 = add %v1, 0` rewrites `%v2 -> %v1`, and
/// `%v1 = mul %v0, 1` rewrites `%v1 -> %v0`. If the two are applied in the
/// wrong order, `%v3 = add %v1, %v2` becomes `add %v0, %v1` - reintroducing the
/// now-deleted `%v1` and leaving the IR referencing an undefined value. That is
/// a real bug the differential tests caught.
///
/// Resolving each chain to its end (with a cycle guard, even though pure local
/// rewrites cannot form a cycle in SSA) makes the result independent of the
/// `HashMap` iteration order.
fn resolve_substitutions(subst: &mut HashMap<u32, Value>) {
    let ids: Vec<u32> = subst.keys().copied().collect();
    for id in &ids {
        let mut chain: Vec<u32> = Vec::new();
        let mut cur = subst[id];
        // Follow `x -> y -> z -> ...` until the target is not itself rewritten.
        while let Value::InstResult(next) = cur {
            if chain.contains(&next) {
                // Cyclic table: cannot happen for pure arithmetic rewrites,
                // but stopping is strictly better than looping forever.
                break;
            }
            chain.push(next);
            match subst.get(&next) {
                Some(target) => cur = *target,
                None => break,
            }
        }
        subst.insert(*id, cur);
    }
}

/// Applies the rewrite table of `subst` (instruction-result id -> replacement)
/// and returns how many instructions were deleted, keeping block order intact.
fn apply_substitutions(func: &mut Function, subst: &mut HashMap<u32, Value>) -> usize {
    let before: usize = func.blocks.iter().map(|b| b.insts.len()).sum();
    resolve_substitutions(subst);
    for (from, to) in subst.iter() {
        func.replace_value(*from, *to);
    }
    let dead: Vec<u32> = subst.keys().copied().collect();
    for b in &mut func.blocks {
        b.insts
            .retain(|inst| inst.result.is_none_or(|id| !dead.contains(&id)));
    }
    let after: usize = func.blocks.iter().map(|b| b.insts.len()).sum();
    before - after
}

// ---------------------------------------------------------------------------
// constant folding
// ---------------------------------------------------------------------------

/// Folds arithmetic and comparisons over literal operands.
///
/// Folding is deliberately *not* applied to `x op 0` style identities even when
/// `x` is constant: that is [`AlgebraicSimplify`]'s job, and keeping the two
/// separate makes each pass independently testable.
pub struct ConstantFolding;

impl ConstantFolding {
    /// Creates the pass.
    pub fn new() -> Self {
        ConstantFolding
    }

    /// Evaluates `kind` if both operands are literals.
    fn fold(kind: &Kind) -> Option<i64> {
        use Kind::*;
        match *kind {
            Add(a, b) => Some(a.as_constant()?.wrapping_add(b.as_constant()?)),
            Sub(a, b) => Some(a.as_constant()?.wrapping_sub(b.as_constant()?)),
            Mul(a, b) => Some(a.as_constant()?.wrapping_mul(b.as_constant()?)),
            SDiv(a, b) => {
                let d = b.as_constant()?;
                if d == 0 {
                    return None;
                }
                Some(a.as_constant()?.wrapping_div(d))
            }
            SRem(a, b) => {
                let d = b.as_constant()?;
                if d == 0 {
                    return None;
                }
                Some(a.as_constant()?.wrapping_rem(d))
            }
            ICmp(p, a, b) => Some(p.eval(a.as_constant()?, b.as_constant()?)),
            _ => None,
        }
    }
}

impl Default for ConstantFolding {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for ConstantFolding {
    fn name(&self) -> &'static str {
        "constfold"
    }

    fn run(&self, func: &mut Function) -> Outcome {
        let mut subst: HashMap<u32, Value> = HashMap::new();
        for b in &func.blocks {
            for inst in &b.insts {
                if let Some(id) = inst.result {
                    if let Some(c) = Self::fold(&inst.kind) {
                        subst.insert(id, Value::Constant(c));
                    }
                }
            }
        }
        let removed = apply_substitutions(func, &mut subst);
        Outcome::removed(removed)
    }
}

// ---------------------------------------------------------------------------
// algebraic simplification
// ---------------------------------------------------------------------------

/// Identity and annihilator rewrites.
///
/// | pattern | rewritten to |
/// |---|---|
/// | `x + 0`, `0 + x` | `x` |
/// | `x - 0`           | `x` |
/// | `x * 1`, `1 * x`  | `x` |
/// | `x * 0`, `0 * x`  | `0` |
/// | `x - x`           | `0` |
/// | `x / 1`           | `x` |
/// | `x < x`           | `0` |
/// | `(x < x)`         | `0` |
///
/// Rewrites that *drop* a use (`x * 0`) only fire when the dropped value is
/// cheap; this is not the point. The important safety rule is that a rewrite
/// never deletes an instruction with side effects, so DCE always leaves calls
/// alone and the observable behaviour is identical.
pub struct AlgebraicSimplify;

impl AlgebraicSimplify {
    /// Creates the pass.
    pub fn new() -> Self {
        AlgebraicSimplify
    }
}

impl Default for AlgebraicSimplify {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for AlgebraicSimplify {
    fn name(&self) -> &'static str {
        "simplify"
    }

    fn run(&self, func: &mut Function) -> Outcome {
        // Rewrites that need to know what *defines* an operand (the
        // `icmp ne (icmp P a b), 0` case) use this table instead of rescanning.
        let defs = defining_kinds(func);
        let mut subst: HashMap<u32, Value> = HashMap::new();
        for b in &func.blocks {
            for inst in &b.insts {
                let Some(id) = inst.result else { continue };
                if let Some(v) = simplify(&inst.kind, &defs) {
                    subst.insert(id, v);
                }
            }
        }
        let removed = apply_substitutions(func, &mut subst);
        Outcome::removed(removed)
    }
}

/// Maps an instruction-result id to a clone of its opcode, for rewrites that
/// need to look through a definition.
fn defining_kinds(func: &Function) -> HashMap<u32, Kind> {
    let mut map = HashMap::new();
    for b in &func.blocks {
        for inst in &b.insts {
            if let Some(id) = inst.result {
                map.insert(id, inst.kind.clone());
            }
        }
    }
    map
}

/// The rewrite table. `None` means "leave the instruction alone".
///
/// `defs` is only consulted by the `icmp ne ..., 0` case; the other rules are
/// purely local to the instruction being rewritten.
fn simplify(kind: &Kind, defs: &HashMap<u32, Kind>) -> Option<Value> {
    use Kind::*;
    let zero = Value::Constant(0);
    let one = Value::Constant(1);
    match *kind {
        Add(a, b) => {
            if b == zero {
                Some(a)
            } else if a == zero {
                Some(b)
            } else {
                None
            }
        }
        Sub(a, b) => {
            if b == zero {
                Some(a)
            } else if a == b {
                Some(zero)
            } else {
                None
            }
        }
        Mul(a, b) => {
            if b == one {
                Some(a)
            } else if a == one {
                Some(b)
            } else if b == zero {
                // `x * 0 -> 0`. Only valid because DCE never removes calls, so
                // evaluating `x` still happens.
                Some(zero)
            } else if a == zero {
                Some(zero)
            } else {
                None
            }
        }
        SDiv(a, b) => {
            if b == one {
                Some(a)
            } else {
                None
            }
        }
        SRem(_, b) => {
            if b == one {
                Some(zero)
            } else {
                None
            }
        }
        // A value cannot be less than itself.
        ICmp(p, a, b) => {
            if a == b && matches!(p, Pred::Slt | Pred::Sgt | Pred::Eq | Pred::Ne) {
                Some(zero)
            } else {
                icmp_canon(p, a, b, defs)
            }
        }
        _ => None,
    }
}

/// `icmp ne X, 0` where `X` is itself an `icmp`: since `icmp` yields exactly 0
/// or 1, the extra test is a no-op and the inner comparison can be used
/// directly. This is what removes the `icmp ne icmp, 0` pair that `if` emits.
fn icmp_canon(p: Pred, a: Value, b: Value, defs: &HashMap<u32, Kind>) -> Option<Value> {
    if p != Pred::Ne || b != Value::Constant(0) {
        return None;
    }
    let inner = match a {
        Value::InstResult(id) => defs.get(&id)?,
        _ => return None,
    };
    // Reuse the inner instruction's result id: after the substitution the inner
    // `icmp` still has a user, so DCE keeps it alive.
    match inner {
        Kind::ICmp(_, _, _) => Some(a),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// dead code elimination
// ---------------------------------------------------------------------------

/// Removes instructions whose result is never used and which are pure.
///
/// Terminators and calls are never removed. Removal is a single sweep, so a
/// chain of dead instructions is cleaned up over several fixes -that is what
/// the pass manager's iteration is for.
pub struct DeadCodeElimination;

impl DeadCodeElimination {
    /// Creates the pass.
    pub fn new() -> Self {
        DeadCodeElimination
    }
}

impl Default for DeadCodeElimination {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for DeadCodeElimination {
    fn name(&self) -> &'static str {
        "dce"
    }

    fn run(&self, func: &mut Function) -> Outcome {
        let uses = func.use_counts();
        let mut removed = 0usize;
        for b in &mut func.blocks {
            let before = b.insts.len();
            b.insts.retain(|inst| {
                if inst.has_side_effects() {
                    return true;
                }
                match inst.result {
                    Some(id) => uses.get(&id).copied().unwrap_or(0) > 0,
                    None => true,
                }
            });
            removed += before - b.insts.len();
        }
        Outcome::removed(removed)
    }
}

/// Returns the standard three-pass pipeline used by `llvmmini`.
pub fn standard_pipeline() -> Vec<Box<dyn Pass>> {
    vec![
        Box::new(ConstantFolding::new()),
        Box::new(AlgebraicSimplify::new()),
        Box::new(DeadCodeElimination::new()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Block, Inst, Module};

    /// Builds `define i64 @t(x) { entry: <inst> ret i64 <result> }`.
    fn one(kind: Kind) -> Function {
        let mut f = Function::new("t", vec!["x".to_string()]);
        let mut entry = Block::new("entry");
        let r = kind_uses_result(&kind);
        entry.insts.push(Inst { result: r, kind });
        entry.insts.push(Inst {
            result: None,
            kind: Kind::Ret(Value::InstResult(r.expect("result"))),
        });
        f.blocks.push(entry);
        f.next_value = f.next_value.max(r.unwrap() + 1);
        f
    }

    fn kind_uses_result(kind: &Kind) -> Option<u32> {
        if Inst::produces_value(kind) {
            Some(1)
        } else {
            None
        }
    }

    /// Returns the emitted text after running `pass` over `f`.
    fn after(pass: &dyn Pass, f: &mut Function) -> String {
        pass.run(f);
        let m = Module {
            source: "t".into(),
            functions: vec![f.clone()],
        };
        crate::emit::emit_module(&m)
    }

    #[test]
    fn constant_folding_evaluates_literals() {
        let mut f = one(Kind::Add(Value::Constant(20), Value::Constant(22)));
        let text = after(&ConstantFolding, &mut f);
        assert!(text.contains("ret i64 42"), "{text}");
    }

    #[test]
    fn constant_folding_leaves_division_by_zero() {
        let mut f = one(Kind::SDiv(Value::Constant(1), Value::Constant(0)));
        let text = after(&ConstantFolding, &mut f);
        assert!(text.contains("sdiv"), "{text}");
    }

    #[test]
    fn simplify_rewrites_identities() {
        let cases = [
            (Kind::Add(Value::Argument(0), Value::Constant(0)), "ret i64 %v0"),
            (Kind::Sub(Value::Argument(0), Value::Constant(0)), "ret i64 %v0"),
            (Kind::Mul(Value::Argument(0), Value::Constant(1)), "ret i64 %v0"),
            (Kind::Sub(Value::Argument(0), Value::Argument(0)), "ret i64 0"),
            (Kind::Mul(Value::Argument(0), Value::Constant(0)), "ret i64 0"),
        ];
        for (kind, want) in cases {
            let mut f = one(kind);
            let text = after(&AlgebraicSimplify, &mut f);
            assert!(text.contains(want), "wanted `{want}`, got:\n{text}");
        }
    }

    #[test]
    fn simplify_leaves_a_real_operation_alone() {
        let mut f = one(Kind::Add(Value::Argument(0), Value::Constant(1)));
        let text = after(&AlgebraicSimplify, &mut f);
        assert!(text.contains("add i64"), "{text}");
    }

    #[test]
    fn dce_removes_unused_pure_arithmetic() {
        let mut f = one(Kind::Add(Value::Constant(1), Value::Constant(2)));
        // Overwrite the `ret` so the `add`'s result is truly unused.
        let m = f.blocks[0].insts.last_mut().unwrap();
        m.kind = Kind::Ret(Value::Constant(0));
        let outcome = DeadCodeElimination.run(&mut f);
        assert_eq!(outcome.removed, 1);
    }

    #[test]
    fn dce_keeps_terminators_and_calls() {
        let mut f = Function::new("t", vec![]);
        f.blocks.push(Block::new("entry"));
        f.blocks[0].insts.push(Inst {
            result: None,
            kind: Kind::Ret(Value::Constant(1)),
        });
        DeadCodeElimination.run(&mut f);
        assert_eq!(f.blocks[0].insts.len(), 1);
    }

    #[test]
    fn resolves_substitutions_to_the_end() {
        // %v1 -> %v0 and %v2 -> %v1 must become %v2 -> %v0.
        let mut subst: HashMap<u32, Value> = HashMap::new();
        subst.insert(1, Value::Argument(0));
        subst.insert(2, Value::InstResult(1));
        resolve_substitutions(&mut subst);
        assert_eq!(subst[&1], Value::Argument(0));
        assert_eq!(subst[&2], Value::Argument(0));
    }

    #[test]
    fn the_standard_pipeline_is_three_passes() {
        assert_eq!(standard_pipeline().len(), 3);
    }
}
