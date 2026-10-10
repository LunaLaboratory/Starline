//! # passes — individual optimization passes
//!
//! Each pass is a [`Pass`]: a named transformation over one [`Function`] that
//! reports whether it changed anything. The three implemented here are the
//! classic trio that makes a Kaleidoscope-shaped IR readable:
//!
//! * [`ConstantFolding`] — evaluate algebra over literal operands.
//! * [`AlgebraicSimplify`] — identity/annihilator rewrites (`x+0`, `x*1`, ...).
//! * [`DeadCodeElimination`] — drop pure instructions with no users.
//!
//! Every pass uses the same two primitives from [`crate::ir`]:
//! [`Function::use_counts`] to learn what is still live, and
//! [`Function::replace_value`] plus a rebuild to delete instructions.

use crate::ir::{Function, Kind, Module, Pred, Value};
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
/// Passes are object-safe so a pipeline can hold `Box<dyn Pass>`; they are
/// `Send + Sync` so a pipeline can be moved between threads.
pub trait Pass: Send + Sync {
    /// Stable identifier, used in reports.
    fn name(&self) -> &'static str;

    /// Runs the pass over `func`. `module` is available for resolving
    /// `Kind::Call` targets.
    fn run(&self, func: &mut Function, module: &Module) -> Outcome;
}

// ---------------------------------------------------------------------------
// shared helpers
// ---------------------------------------------------------------------------

/// Applies the rewrite table of `subst` (instruction-result id -> replacement)
/// and returns the deleted instructions, keeping block order intact.
fn apply_substitutions(func: &mut Function, subst: &HashMap<u32, Value>) -> usize {
    let before: usize = func.blocks.iter().map(|b| b.insts.len()).sum();
    for (from, to) in subst {
        func.replace_value(*from, *to);
    }
    let dead: Vec<u32> = subst.keys().copied().collect();
    for b in &mut func.blocks {
        b.insts
            .retain(|inst| inst.result.map_or(true, |id| !dead.contains(&id)));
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

    fn run(&self, func: &mut Function, _module: &Module) -> Outcome {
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
        let removed = apply_substitutions(func, &subst);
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

    fn run(&self, func: &mut Function, _module: &Module) -> Outcome {
        let mut subst: HashMap<u32, Value> = HashMap::new();
        for b in &func.blocks {
            for inst in &b.insts {
                let Some(id) = inst.result else { continue };
                if let Some(v) = simplify(&inst.kind) {
                    subst.insert(id, v);
                }
            }
        }
        let removed = apply_substitutions(func, &subst);
        Outcome::removed(removed)
    }
}

/// The rewrite table. `None` means "leave the instruction alone".
fn simplify(kind: &Kind) -> Option<Value> {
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
            if a == b && matches!(p, Pred::Slt | Pred::Sgt | Pred::Eq) {
                Some(zero)
            } else if a == b && p == Pred::Ne {
                Some(zero)
            } else {
                None
            }
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// dead code elimination
// ---------------------------------------------------------------------------

/// Removes instructions whose result is never used and which are pure.
///
/// Terminators and calls are never removed. Removal is a single sweep, so a
/// chain of dead instructions is cleaned up over several fixes — that is what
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

    fn run(&self, func: &mut Function, _module: &Module) -> Outcome {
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
