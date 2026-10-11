//! Structural + semantic verifier.
//!
//! Checks performed (per operation, top-down):
//!
//! 1. region structure:
//!    * graph regions must contain exactly one block;
//!    * SSACFG regions must end every block with a terminator op (dialects
//!      declare their terminator names; unknown dialects are lenient);
//!    * region nesting depth is bounded by [`MAX_REGION_DEPTH`].
//! 2. op semantics via [`Dialect::verify_op`] (arity, types, attributes,
//!    function signature vs block arguments, terminator shape, ...).
//! 3. SSA visibility: an operand must be defined by an earlier op, by a
//!    block argument of an enclosing block, or by an enclosing op that has
//!    completed -- *lexical* dominance. Ops declared isolated-from-above
//!    (e.g. `toycalc.func`) start a fresh scope: their regions cannot
//!    capture values from outside.
//!
//! Every error carries the op name and, when available, the source line
//! recorded by the parser (MLIR-style reporting, without column info).

use crate::dialect::DialectRegistry;
use crate::ir::{Ir, MAX_REGION_DEPTH, RegionId, ValueId};
use std::collections::HashSet;
use std::fmt;

#[derive(Clone, Debug)]
pub struct VerifyError {
    /// op that owns the error (if known)
    pub op: Option<String>,
    /// source line recorded by the parser (if any)
    pub line: Option<u32>,
    pub message: String,
}

impl VerifyError {
    pub fn new(message: impl Into<String>) -> Self {
        VerifyError {
            op: None,
            line: None,
            message: message.into(),
        }
    }
    pub fn at(op: Option<String>, line: Option<u32>, message: impl Into<String>) -> Self {
        VerifyError {
            op,
            line,
            message: message.into(),
        }
    }
    /// MLIR-ish rendering: `error: line 3: [toycalc.func]: message`
    pub fn render(&self) -> String {
        let mut s = String::from("error");
        if let Some(line) = self.line {
            s.push_str(&format!(": line {}", line));
        }
        if let Some(op) = &self.op {
            s.push_str(&format!(": [{}]", op));
        }
        s.push_str(": ");
        s.push_str(&self.message);
        s
    }
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.render())
    }
}

/// Run all verification passes. An empty result means the IR is valid.
pub fn verify(ir: &Ir, registry: &DialectRegistry) -> Vec<VerifyError> {
    let mut errors = Vec::new();

    let root = ir.op(ir.root);
    if root.name != crate::ir::ROOT_OP_NAME {
        errors.push(VerifyError::at(
            Some(root.name.clone()),
            root.line,
            format!(
                "root operation must be '{}', found '{}'",
                crate::ir::ROOT_OP_NAME,
                root.name
            ),
        ));
    }
    if root.regions.len() != 1 {
        errors.push(VerifyError::at(
            Some(root.name.clone()),
            root.line,
            format!(
                "root operation must have exactly one region, found {}",
                root.regions.len()
            ),
        ));
        return errors;
    }

    walk_region(ir, registry, root.regions[0], 1, &[], &mut errors);
    errors
}

/// Walk a region. `frames` holds the value scopes of enclosing blocks (each
/// frame is a set of value ids visible in that block so far). Checks bail out
/// immediately at excessive depth, before recursing further, so stack usage
/// stays bounded.
fn walk_region(
    ir: &Ir,
    registry: &DialectRegistry,
    region: RegionId,
    depth: usize,
    frames: &[HashSet<ValueId>],
    errors: &mut Vec<VerifyError>,
) {
    if depth > MAX_REGION_DEPTH {
        errors.push(VerifyError::new(format!(
            "region nesting depth {} exceeds the maximum of {}",
            depth, MAX_REGION_DEPTH
        )));
        return;
    }
    let r = ir.region(region);
    if r.blocks.is_empty() {
        errors.push(VerifyError::new("region contains no blocks"));
        return;
    }
    if r.kind == crate::ir::RegionKind::Graph && r.blocks.len() != 1 {
        errors.push(VerifyError::new(format!(
            "graph region must contain exactly one block, found {}",
            r.blocks.len()
        )));
    }

    for (bi, &b) in r.blocks.iter().enumerate() {
        let block = ir.block(b);
        let mut visible: HashSet<ValueId> = frames.iter().flatten().copied().collect();
        let arg_ids: Vec<ValueId> = block.args.iter().map(|v| v.id).collect();
        visible.extend(arg_ids.iter().copied());

        let ops = block.ops.clone();
        for (oi, &op) in ops.iter().enumerate() {
            let (name, line) = {
                let opd = ir.op(op);
                (opd.name.clone(), opd.line)
            };

            // 1. dialect-specific semantics
            if let Some(dialect) = registry.dialect_for_op(&name) {
                for msg in dialect.verify_op(ir, op) {
                    errors.push(VerifyError::at(Some(name.clone()), line, msg));
                }
            }

            // 2. SSA visibility of operands
            for operand in &ir.op(op).operands {
                if !visible.contains(&operand.id) {
                    errors.push(VerifyError::at(
                        Some(name.clone()),
                        line,
                        format!(
                            "operand %{} is not visible at this point (not dominated by its definition, or escapes an isolated region)",
                            operand.id
                        ),
                    ));
                }
            }

            // 3. terminator of the final op in SSACFG regions
            if oi + 1 == ops.len() && r.kind.requires_terminator() {
                let known = registry.dialect_for_op(&name);
                let is_terminator = match known {
                    Some(d) => d.terminator_ops().contains(&name.as_str()),
                    None => true, // unknown dialect: cannot judge
                };
                if !is_terminator {
                    errors.push(VerifyError::at(
                        Some(name.clone()),
                        line,
                        format!(
                            "block {} of an SSACFG region must end with a terminator op",
                            bi
                        ),
                    ));
                }
            }

            // 4. recurse into child regions; isolated ops start a fresh scope
            let child_isolated = registry
                .dialect_for_op(&name)
                .map(|d| d.isolated_from_above_ops().contains(&name.as_str()))
                .unwrap_or(false);
            let mut child_frames: Vec<HashSet<ValueId>> =
                if child_isolated { Vec::new() } else { frames.to_vec() };
            // values defined so far are visible in nested regions of this op
            // (except for isolated-from-above ops: they see nothing outside)
            child_frames.push(if child_isolated {
                HashSet::new()
            } else {
                visible.clone()
            });
            let region_ids = ir.op(op).regions.clone();
            for cr in region_ids {
                walk_region(ir, registry, cr, depth + 1, &child_frames, errors);
            }

            // 5. results become visible for later ops
            let result_ids: Vec<ValueId> = ir.op(op).results.iter().map(|v| v.id).collect();
            for rid in result_ids {
                visible.insert(rid);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::Type;
    use crate::parse::parse_module_text;
    use crate::print::print_module;
    use crate::toycalc::ToycalcBuilder;

    fn registry() -> DialectRegistry {
        DialectRegistry::with_defaults()
    }

    fn parse_ok(text: &str) -> Ir {
        parse_module_text(text, &registry()).expect("parse should succeed")
    }

    #[test]
    fn valid_func_verifies() {
        let text = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    %2 = toycalc.add %0, %1 : i64\n    toycalc.return %2 : i64\n  }\n}\n";
        let ir = parse_ok(text);
        let errs = verify(&ir, &registry());
        assert!(errs.is_empty(), "unexpected errors: {:?}", errs);
    }

    #[test]
    fn block_arg_count_mismatch_is_reported() {
        // signature declares 2 inputs; add a third block arg by hand
        let mut ir = Ir::new();
        {
            let mut b = ToycalcBuilder::new(&mut ir);
            let (_op, body) = b.func("f", &[Type::I64, Type::I64], &[Type::I64]);
            b.ir.add_block_arg(body, Type::I64);
            let c = b.const_i64(body, 7);
            b.ret(body, Some(c));
        }
        let errs = verify(&ir, &registry());
        assert!(
            errs.iter()
                .any(|e| e.message.contains("block argument") && e.message.contains("declares 2")),
            "expected a block-argument-count error, got {:?}",
            errs.iter().map(|e| e.to_string()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn missing_terminator_is_reported() {
        let mut ir = Ir::new();
        {
            let mut b = ToycalcBuilder::new(&mut ir);
            let (_op, body) = b.func("f", &[], &[]);
            let _ = body;
            // no toycalc.return at all
        }
        let errs = verify(&ir, &registry());
        assert!(
            errs.iter().any(|e| e.message.contains("missing toycalc.return")),
            "expected a terminator error, got {:?}",
            errs.iter().map(|e| e.to_string()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn wrong_arity_from_text_is_reported() {
        // toycalc.add with one operand
        let text = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    %2 = toycalc.add %0 : i64\n    toycalc.return %2 : i64\n  }\n}\n";
        let ir = parse_ok(text);
        let errs = verify(&ir, &registry());
        assert!(
            errs.iter()
                .any(|e| e.op.as_deref() == Some("toycalc.add") && e.message.contains("2 operands")),
            "expected an arity error on toycalc.add, got {:?}",
            errs.iter().map(|e| e.to_string()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn bad_predicate_is_reported() {
        let text = "builtin.module {\n  toycalc.func @f(%0: i64, %1: i64) -> i1 {\n    %2 = toycalc.cmp lt, %0, %1 : i64 -> i1\n    toycalc.return %2 : i1\n  }\n}\n";
        let ir = parse_ok(text);
        let errs = verify(&ir, &registry());
        assert!(
            errs.iter().any(|e| e.message.contains("predicate")),
            "expected a predicate error, got {:?}",
            errs.iter().map(|e| e.to_string()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn return_arity_mismatch_is_reported() {
        let text = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    toycalc.return\n  }\n}\n";
        let ir = parse_ok(text);
        let errs = verify(&ir, &registry());
        assert!(
            errs.iter().any(|e| e.message.contains("toycalc.return returns 0")),
            "expected a return-arity error, got {:?}",
            errs.iter().map(|e| e.to_string()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn forward_reference_parse_fails() {
        // %1 used before it is defined -> the parser must reject it
        let text = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %2 = toycalc.add %1, %0 : i64\n    %1 = toycalc.const 1 : i64\n    toycalc.return %2 : i64\n  }\n}\n";
        assert!(parse_module_text(text, &registry()).is_err());
    }

    #[test]
    fn isolation_violation_is_reported() {
        // capture a module-level value from inside a func body
        let mut ir = Ir::new();
        {
            let root = ir.root_block();
            let mut b = ToycalcBuilder::new(&mut ir);
            let outer = b.const_i64(root, 5);
            let (_op, body) = b.func("f", &[Type::I64], &[Type::I64]);
            let arg = b.ir.block(body).args[0].clone();
            let v = b.add(body, outer, arg);
            b.ret(body, Some(v));
        }
        let errs = verify(&ir, &registry());
        assert!(
            errs.iter().any(|e| e.message.contains("not visible")),
            "expected a scope/isolation error, got {:?}",
            errs.iter().map(|e| e.to_string()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn roundtrip_shape_helper() {
        let text = "builtin.module {\n  toycalc.func @f(%0: i64) -> i64 {\n    %1 = toycalc.const 1 : i64\n    toycalc.return %1 : i64\n  }\n}\n";
        let ir = parse_ok(text);
        assert_eq!(print_module(&ir, &registry()).unwrap(), text);
    }
}
