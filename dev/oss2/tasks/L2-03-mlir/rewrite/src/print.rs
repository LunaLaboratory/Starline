//! Textual printing of the IR.
//!
//! Two forms are supported:
//!
//! * **generic assembly** (always available):
//!   `%0 = "dial.op"(%a, %b) {attr = 1} : (i64, i64) -> i64 ({ ... regions ... })`
//!   Unregistered dialects always print in this (quoted) form.
//! * **custom syntax**: if the dialect owning the op provides
//!   [`Dialect::print_op`], that is used instead. A custom printer prints the
//!   complete op, including any regions (via [`print_region_body`]).
//!
//! SSA value numbering is assigned by a deterministic pre-pass over the IR:
//! regions are numbered first (depth-first, blocks in order) and an op's
//! results are numbered after the values inside its own regions. The parser
//! allocates ids in exactly the same order, so `print(parse(s))` is stable.

use crate::dialect::DialectRegistry;
use crate::ir::{Ir, OpId, Operation, RegionId, Value, ValueId};
use std::collections::HashMap;
use std::fmt::Write;

/// Per-print value numbering state (analogue of MLIR's `AsmState`).
pub struct AsmState {
    numbers: HashMap<ValueId, usize>,
}

impl AsmState {
    pub fn new() -> Self {
        AsmState {
            numbers: HashMap::new(),
        }
    }

    /// Assign (or look up) the textual number of a value.
    pub fn assign(&mut self, v: ValueId) -> usize {
        if let Some(&n) = self.numbers.get(&v) {
            return n;
        }
        let n = self.numbers.len();
        self.numbers.insert(v, n);
        n
    }

    pub fn number_of(&self, v: ValueId) -> Option<usize> {
        self.numbers.get(&v).copied()
    }

    /// Number every reachable value, in printer order.
    pub fn assign_all(ir: &Ir) -> AsmState {
        fn walk(ir: &Ir, region: RegionId, st: &mut AsmState) {
            for &b in &ir.regions[region as usize].blocks {
                let args: Vec<Value> = ir.blocks[b as usize].args.clone();
                for a in args {
                    st.assign(a.id);
                }
                let ops = ir.blocks[b as usize].ops.clone();
                for op in ops {
                    let regions = ir.ops[op as usize].regions.clone();
                    for r in regions {
                        walk(ir, r, st);
                    }
                    let results = ir.ops[op as usize].results.clone();
                    for res in results {
                        st.assign(res.id);
                    }
                }
            }
        }
        let mut st = AsmState::new();
        walk(ir, ir.root_region(), &mut st);
        st
    }
}

impl Default for AsmState {
    fn default() -> Self {
        Self::new()
    }
}

fn indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push_str("  ");
    }
}

/// Textual name of a value (`%N`), or an error if it is unreachable.
pub fn value_name(st: &AsmState, v: &Value) -> Result<String, String> {
    match st.number_of(v.id) {
        Some(n) => Ok(format!("%{}", n)),
        None => Err(format!("value #{} is not reachable from the root op", v.id)),
    }
}

/// Print the whole module. Returns the text or an error.
pub fn print_module(ir: &Ir, registry: &DialectRegistry) -> Result<String, String> {
    let mut st = AsmState::assign_all(ir);
    let mut out = String::new();
    print_op(ir, registry, &mut st, ir.root, 0, &mut out)?;
    Ok(out)
}

/// Pretty-print one op (with trailing newline) at the given indent level.
pub fn print_op(
    ir: &Ir,
    registry: &DialectRegistry,
    st: &mut AsmState,
    op: OpId,
    level: usize,
    out: &mut String,
) -> Result<(), String> {
    indent(out, level);
    let opd = &ir.ops[op as usize];

    // result list prefix
    if !opd.results.is_empty() {
        let mut names = Vec::with_capacity(opd.results.len());
        for v in &opd.results {
            names.push(value_name(st, v)?);
        }
        out.push_str(&names.join(", "));
        out.push_str(" = ");
    }

    // custom syntax? (the custom printer owns the full op incl. its regions)
    if let Some(dialect) = registry.dialect_for_op(&opd.name) {
        if let Some(res) = dialect.print_op(opd, ir, registry, st, level, out) {
            res?;
            out.push('\n');
            return Ok(());
        }
    }

    print_op_generic(ir, registry, st, opd, level, out)?;
    out.push('\n');
    Ok(())
}

/// Generic assembly form (regions included).
fn print_op_generic(
    ir: &Ir,
    registry: &DialectRegistry,
    st: &mut AsmState,
    opd: &Operation,
    level: usize,
    out: &mut String,
) -> Result<(), String> {
    // Registered dialects print bare names; unknown ones are quoted so the
    // text re-parses.
    if registry.dialect_for_op(&opd.name).is_some() {
        out.push_str(&opd.name);
    } else {
        write!(out, "\"{}\"", opd.name).unwrap();
    }

    // (operands)
    out.push('(');
    for (i, v) in opd.operands.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&value_name(st, v)?);
    }
    out.push(')');

    // {attributes}
    if !opd.attributes.is_empty() {
        out.push_str(" {");
        for (i, (k, v)) in opd.attributes.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(k);
            if !matches!(v, crate::ir::Attribute::Unit) {
                out.push_str(" = ");
                out.push_str(&v.to_string());
            }
        }
        out.push('}');
    }

    // regions: always a parenthesized list `({ ... })` so the text is
    // unambiguous w.r.t. attribute dictionaries.
    if !opd.regions.is_empty() {
        out.push_str(" (");
        for (i, &r) in opd.regions.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            print_region_body(ir, registry, st, r, out, level, true)?;
        }
        out.push(')');
    }

    // : (inputs) -> results   (only when the op has results)
    if !opd.results.is_empty() {
        out.push_str(" : (");
        for (i, v) in opd.operands.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&v.ty.to_string());
        }
        out.push_str(") -> ");
        if opd.results.len() == 1 {
            out.push_str(&opd.results[0].ty.to_string());
        } else {
            out.push('(');
            for (i, v) in opd.results.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&v.ty.to_string());
            }
            out.push(')');
        }
    }

    Ok(())
}

/// Body of one region: `{` newline blocks indent `}`.
///
/// `level` is the indent level of the *enclosing op*; block args and ops are
/// printed at `level + 1` and the closing brace at `level`. When
/// `with_block_args` is false the caller printed the args itself (e.g. in a
/// function signature line).
pub fn print_region_body(
    ir: &Ir,
    registry: &DialectRegistry,
    st: &mut AsmState,
    region: RegionId,
    out: &mut String,
    level: usize,
    with_block_args: bool,
) -> Result<(), String> {
    out.push_str(" {\n");
    for &b in &ir.regions[region as usize].blocks {
        if with_block_args && !ir.blocks[b as usize].args.is_empty() {
            let mut names = Vec::with_capacity(ir.blocks[b as usize].args.len());
            for v in &ir.blocks[b as usize].args {
                names.push(format!("{}: {}", value_name(st, v)?, v.ty));
            }
            indent(out, level + 1);
            out.push_str(&names.join(", "));
            out.push('\n');
        }
        let ops = ir.blocks[b as usize].ops.clone();
        for child in ops {
            print_op(ir, registry, st, child, level + 1, out)?;
        }
    }
    indent(out, level);
    out.push('}');
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::Ir;

    #[test]
    fn empty_module_round_trips_textually() {
        let ir = Ir::new();
        let registry = DialectRegistry::with_defaults();
        let text = print_module(&ir, &registry).unwrap();
        assert_eq!(text, "builtin.module {\n}\n");
    }
}
