//! The `builtin` dialect: the only op is `builtin.module`.

use super::Dialect;
use crate::dialect::DialectRegistry;
use crate::ir::{Ir, OpId, Operation, RegionKind, ROOT_OP_NAME};
use crate::parse::{ParseCtx, Parser};
use crate::print::{print_region_body, AsmState};

/// The builtin dialect (owns `builtin.module`).
pub struct BuiltinDialect;

impl Dialect for BuiltinDialect {
    fn name(&self) -> &str {
        "builtin"
    }

    fn owns(&self, op_name: &str) -> bool {
        op_name == ROOT_OP_NAME
    }

    fn print_op(
        &self,
        op: &Operation,
        ir: &Ir,
        registry: &DialectRegistry,
        st: &mut AsmState,
        level: usize,
        out: &mut String,
    ) -> Option<Result<(), String>> {
        if op.name != ROOT_OP_NAME {
            return None;
        }
        out.push_str("builtin.module");
        for &r in &op.regions {
            if let Err(e) = print_region_body(ir, registry, st, r, out, level, true) {
                return Some(Err(e));
            }
        }
        Some(Ok(()))
    }

    fn parse_op(&self, name: &str, p: &mut Parser, ctx: &mut ParseCtx) -> Option<Result<OpId, String>> {
        if name != ROOT_OP_NAME {
            return None;
        }
        Some(parse_module_op(p, ctx))
    }
}

/// Parse `{ op* }` into a freshly created `builtin.module` op.
pub fn parse_module_op(p: &mut Parser, ctx: &mut ParseCtx) -> Result<OpId, String> {
    let line = p.line();
    p.expect(&crate::parse::Tok::LBrace, "'{' to open module body")
        .map_err(|e| e.to_string())?;
    let op = ctx.ir.alloc_op_with_line(ROOT_OP_NAME, Some(line));
    let region = ctx.ir.alloc_region(RegionKind::Graph);
    ctx.ir.add_region_to_op(op, region);
    let block = ctx.ir.alloc_block();
    ctx.ir.add_block_to_region(region, block);
    ctx.push_block(block);
    ctx.parse_ops_until_rbrace(p)?;
    ctx.pop_block();
    ctx.push_current_block_op(op)?;
    Ok(op)
}
