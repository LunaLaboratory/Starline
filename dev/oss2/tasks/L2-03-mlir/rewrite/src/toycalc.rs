//! The `toycalc` dialect: a deliberately tiny calculator-like dialect.
//!
//! Ops (all custom-syntax):
//!
//! | op | form | semantics |
//! |----|------|-----------|
//! | `toycalc.const` | `toycalc.const 42 : i64` | integer constant |
//! | `toycalc.add`   | `toycalc.add %a, %b : i64` | i64 addition |
//! | `toycalc.mul`   | `toycalc.mul %a, %b : i64` | i64 multiplication |
//! | `toycalc.cmp`   | `toycalc.cmp slt, %a, %b : i64 -> i1` | compare -> i1 |
//! | `toycalc.return`| `toycalc.return %v : i64` / `toycalc.return` | terminator |
//! | `toycalc.func`  | `toycalc.func @f(%0: i64) -> i64 { ... }` | function |
//!
//! The function op isolates its body from the enclosing scope (like MLIR's
//! `IsolatedFromAbove`) and its region is an SSACFG region whose single block
//! carries the signature arguments.

use crate::dialect::{Dialect, DialectRegistry};
use crate::ir::{
    Attribute, BlockId, Ir, OpId, Operation, RegionKind, Type, Value,
};
use crate::parse::{ParseCtx, Parser, Tok};
use crate::print::{print_region_body, value_name, AsmState};

pub const CONST: &str = "toycalc.const";
pub const ADD: &str = "toycalc.add";
pub const MUL: &str = "toycalc.mul";
pub const CMP: &str = "toycalc.cmp";
pub const RETURN: &str = "toycalc.return";
pub const FUNC: &str = "toycalc.func";

/// Comparison predicates supported by `toycalc.cmp`.
pub const PREDICATES: &[&str] = &["eq", "ne", "slt", "sle", "sgt", "sge"];

/// Evaluate `a <pred> b` for i64 operands.
pub fn eval_predicate(pred: &str, a: i64, b: i64) -> Option<bool> {
    Some(match pred {
        "eq" => a == b,
        "ne" => a != b,
        "slt" => a < b,
        "sle" => a <= b,
        "sgt" => a > b,
        "sge" => a >= b,
        _ => return None,
    })
}

pub struct ToycalcDialect;

impl ToycalcDialect {
    pub fn new() -> Self {
        ToycalcDialect
    }
}

impl Dialect for ToycalcDialect {
    fn name(&self) -> &str {
        "toycalc"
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
        match op.name.as_str() {
            CONST => Some(print_const(op, ir, st, out)),
            ADD | MUL => Some(print_binary(op, st, out)),
            CMP => Some(print_cmp(op, st, out)),
            RETURN => Some(print_return(op, st, out)),
            FUNC => Some(print_func(op, ir, registry, st, level, out)),
            _ => None,
        }
    }

    fn parse_op(
        &self,
        name: &str,
        p: &mut Parser,
        ctx: &mut ParseCtx,
    ) -> Option<Result<OpId, String>> {
        let r = match name {
            CONST => parse_const(p, ctx),
            ADD => parse_add_like(p, ctx, ADD),
            MUL => parse_add_like(p, ctx, MUL),
            CMP => parse_cmp(p, ctx),
            RETURN => parse_return(p, ctx),
            FUNC => parse_func(p, ctx),
            _ => return None,
        };
        Some(r)
    }

    fn verify_op(&self, ir: &Ir, op: OpId) -> Vec<String> {
        verify_toycalc_op(ir, op)
    }

    fn terminator_ops(&self) -> &'static [&'static str] {
        &[RETURN]
    }

    fn isolated_from_above_ops(&self) -> &'static [&'static str] {
        &[FUNC]
    }
}

impl Default for ToycalcDialect {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------
// printing
// ------------------------------------------------------------------

/// Append a rendered type to `out` (Display could not be used directly
/// because some printers need to interleave literals).
fn push_ty(out: &mut String, ty: &Type) {
    out.push_str(&ty.to_string());
}

fn print_const(op: &Operation, _ir: &Ir, _st: &AsmState, out: &mut String) -> Result<(), String> {
    let v = op
        .attr("value")
        .ok_or_else(|| "toycalc.const is missing its 'value' attribute".to_string())?;
    out.push_str(CONST);
    out.push(' ');
    out.push_str(&v.to_string());
    out.push_str(" : ");
    push_ty(out, single_result_ty(op)?);
    Ok(())
}

fn print_binary(op: &Operation, st: &mut AsmState, out: &mut String) -> Result<(), String> {
    out.push_str(&op.name);
    for (i, v) in op.operands.iter().enumerate() {
        if i == 0 {
            out.push(' ');
        } else {
            out.push_str(", ");
        }
        out.push_str(&value_name(st, v)?);
    }
    // operands and result share the trailing type in this dialect
    out.push_str(" : ");
    push_ty(out, single_result_ty(op)?);
    Ok(())
}

fn print_cmp(op: &Operation, st: &mut AsmState, out: &mut String) -> Result<(), String> {
    let pred = match op.attr("predicate") {
        Some(Attribute::Str(s)) => s.clone(),
        _ => return Err("toycalc.cmp is missing its string 'predicate' attribute".into()),
    };
    if op.operands.len() != 2 {
        return Err(format!(
            "toycalc.cmp expects 2 operands, found {}",
            op.operands.len()
        ));
    }
    out.push_str(CMP);
    out.push(' ');
    out.push_str(&pred);
    for v in &op.operands {
        out.push_str(", ");
        out.push_str(&value_name(st, v)?);
    }
    out.push_str(" : ");
    push_ty(out, &op.operands[0].ty);
    let rt = single_result_ty(op)?;
    if rt != &op.operands[0].ty {
        out.push_str(" -> ");
        push_ty(out, rt);
    }
    Ok(())
}

fn print_return(op: &Operation, st: &mut AsmState, out: &mut String) -> Result<(), String> {
    out.push_str(RETURN);
    for v in &op.operands {
        out.push(' ');
        out.push_str(&value_name(st, v)?);
    }
    if !op.operands.is_empty() {
        out.push_str(" : ");
        push_ty(out, &op.operands[0].ty);
    }
    Ok(())
}

fn print_func(
    op: &Operation,
    ir: &Ir,
    registry: &DialectRegistry,
    st: &mut AsmState,
    level: usize,
    out: &mut String,
) -> Result<(), String> {
    let sym = match op.attr("sym_name") {
        Some(Attribute::Str(s)) => s.clone(),
        _ => return Err("toycalc.func is missing its 'sym_name' attribute".into()),
    };
    let (_ins, outs) = func_signature(op)?;
    if op.regions.len() != 1 {
        return Err("toycalc.func must have exactly one region".into());
    }
    out.push_str(FUNC);
    out.push_str(" @");
    out.push_str(&sym);
    out.push('(');
    let region = ir.region(op.regions[0]);
    if let Some(&b) = region.blocks.first() {
        for (i, v) in ir.block(b).args.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&value_name(st, v)?);
            out.push_str(": ");
            push_ty(out, &v.ty);
        }
    }
    out.push(')');
    out.push_str(" -> ");
    print_result_type_list(&outs, out);
    print_region_body(ir, registry, st, op.regions[0], out, level, false)?;
    Ok(())
}

fn print_result_type_list(outs: &[Type], out: &mut String) {
    match outs.len() {
        0 => out.push_str("()"),
        1 => push_ty(out, &outs[0]),
        _ => {
            out.push('(');
            for (i, t) in outs.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                push_ty(out, t);
            }
            out.push(')');
        }
    }
}

// ------------------------------------------------------------------
// parsing
// ------------------------------------------------------------------

fn push_and_bind(ctx: &mut ParseCtx, op: OpId) -> Result<OpId, String> {
    ctx.push_current_block_op(op)?;
    Ok(op)
}

fn parse_const(p: &mut Parser, ctx: &mut ParseCtx) -> Result<OpId, String> {
    let line = p.line();
    let value = match p.next().tok {
        Tok::Int(v) => Attribute::Int(v),
        Tok::Float(v) => Attribute::Float(v),
        other => return Err(format!("toycalc.const expects a literal value, found {:?}", other)),
    };
    p.expect(&Tok::Colon, "':' in toycalc.const")
        .map_err(|e| e.to_string())?;
    let ty = crate::parse::parse_type(p)?;
    let op = ctx.ir.alloc_op_with_line(CONST, Some(line));
    ctx.ir.op_mut(op).set_attr("value", value);
    ctx.ir.add_op_result(op, ty);
    push_and_bind(ctx, op)
}

fn parse_add_like(p: &mut Parser, ctx: &mut ParseCtx, name: &'static str) -> Result<OpId, String> {
    let line = p.line();
    let mut operands = Vec::new();
    loop {
        let v = match p.next().tok {
            Tok::ValueRef(n) => ctx.lookup(&n)?,
            other => return Err(format!("{} expects an operand (%%value), found {:?}", name, other)),
        };
        operands.push(v);
        if p.eat(&Tok::Comma) {
            continue;
        }
        break;
    }
    p.expect(&Tok::Colon, "':' in binary op")
        .map_err(|e| e.to_string())?;
    let ty = crate::parse::parse_type(p)?;
    let op = ctx.ir.alloc_op_with_line(name, Some(line));
    for v in operands {
        ctx.ir.op_mut(op).operands.push(v);
    }
    ctx.ir.add_op_result(op, ty);
    push_and_bind(ctx, op)
}

fn parse_cmp(p: &mut Parser, ctx: &mut ParseCtx) -> Result<OpId, String> {
    let line = p.line();
    let pred = match p.next().tok {
        Tok::Ident(s) => s,
        other => return Err(format!("toycalc.cmp expects a predicate keyword, found {:?}", other)),
    };
    p.expect(&Tok::Comma, "',' after the predicate")
        .map_err(|e| e.to_string())?;
    let mut operands = Vec::new();
    loop {
        let v = match p.next().tok {
            Tok::ValueRef(n) => ctx.lookup(&n)?,
            other => return Err(format!("toycalc.cmp expects an operand (%%value), found {:?}", other)),
        };
        operands.push(v);
        if p.eat(&Tok::Comma) {
            continue;
        }
        break;
    }
    p.expect(&Tok::Colon, "':' in toycalc.cmp")
        .map_err(|e| e.to_string())?;
    let in_ty = crate::parse::parse_type(p)?;
    // optional "-> i1"
    let out_ty = if p.eat(&Tok::Arrow) {
        crate::parse::parse_type(p)?
    } else {
        Type::I1
    };
    let op = ctx.ir.alloc_op_with_line(CMP, Some(line));
    ctx.ir.op_mut(op).set_attr("predicate", Attribute::Str(pred));
    for v in operands {
        ctx.ir.op_mut(op).operands.push(v);
    }
    ctx.ir.add_op_result(op, out_ty);
    let _ = in_ty;
    push_and_bind(ctx, op)
}

fn parse_return(p: &mut Parser, ctx: &mut ParseCtx) -> Result<OpId, String> {
    let line = p.line();
    let mut operands = Vec::new();
    loop {
        match p.peek().clone() {
            Tok::ValueRef(n) => {
                p.next();
                operands.push(ctx.lookup(&n)?);
                if p.eat(&Tok::Comma) {
                    continue;
                }
            }
            _ => {}
        }
        break;
    }
    // optional ": type" documenting the operand type
    if p.eat(&Tok::Colon) {
        let _ty = crate::parse::parse_type(p)?;
    }
    let op = ctx.ir.alloc_op_with_line(RETURN, Some(line));
    for v in operands {
        ctx.ir.op_mut(op).operands.push(v);
    }
    push_and_bind(ctx, op)
}

fn parse_func(p: &mut Parser, ctx: &mut ParseCtx) -> Result<OpId, String> {
    let line = p.line();
    let sym = match p.next().tok {
        Tok::SymbolRef(s) => s,
        other => return Err(format!("toycalc.func expects @name, found {:?}", other)),
    };
    p.expect(&Tok::LParen, "'(' after the function name")
        .map_err(|e| e.to_string())?;
    // signature args
    let mut ins: Vec<Type> = Vec::new();
    let mut arg_names: Vec<(String, Type)> = Vec::new();
    if !p.eat(&Tok::RParen) {
        loop {
            let arg = match p.next().tok {
                Tok::ValueRef(n) => n,
                other => return Err(format!("toycalc.func expects %arg: type, found {:?}", other)),
            };
            p.expect(&Tok::Colon, "':' after the argument name")
                .map_err(|e| e.to_string())?;
            let ty = crate::parse::parse_type(p)?;
            ins.push(ty.clone());
            arg_names.push((arg, ty));
            if p.eat(&Tok::Comma) {
                continue;
            }
            p.expect(&Tok::RParen, "')' after the signature arguments")
                .map_err(|e| e.to_string())?;
            break;
        }
    }
    p.expect(&Tok::Arrow, "'->' in the function signature")
        .map_err(|e| e.to_string())?;
    let outs = if matches!(p.peek(), Tok::LParen) {
        p.next();
        let mut outs = Vec::new();
        if !p.eat(&Tok::RParen) {
            loop {
                outs.push(crate::parse::parse_type(p)?);
                if p.eat(&Tok::Comma) {
                    continue;
                }
                p.expect(&Tok::RParen, "')' after the result type list")
                    .map_err(|e| e.to_string())?;
                break;
            }
        }
        outs
    } else {
        vec![crate::parse::parse_type(p)?]
    };

    // build the op + region + block + args (arg value ids come before body ids)
    let op = ctx.ir.alloc_op_with_line(FUNC, Some(line));
    ctx.ir.op_mut(op).set_attr("sym_name", Attribute::Str(sym));
    ctx.ir.op_mut(op).set_attr(
        "function_type",
        Attribute::Type(Type::Function(ins, outs)),
    );
    let region = ctx.ir.alloc_region(RegionKind::SsaCfg);
    ctx.ir.add_region_to_op(op, region);
    let block = ctx.ir.alloc_block();
    ctx.ir.add_block_to_region(region, block);
    for (name, ty) in arg_names {
        let v = ctx.ir.add_block_arg(block, ty);
        ctx.define(&name, v.id)?;
    }
    if ctx.nesting_would_exceed() {
        return Err(format!(
            "region nesting depth exceeds the maximum of {}",
            crate::ir::MAX_REGION_DEPTH
        ));
    }
    ctx.push_block(block);
    let body = ctx.parse_brace_body(p);
    ctx.pop_block();
    body?;
    push_and_bind(ctx, op)
}

// ------------------------------------------------------------------
// verification
// ------------------------------------------------------------------

fn single_result_ty(op: &Operation) -> Result<&Type, String> {
    if op.results.len() != 1 {
        return Err(format!(
            "op '{}' must have exactly one result, found {}",
            op.name,
            op.results.len()
        ));
    }
    Ok(&op.results[0].ty)
}

fn func_signature(op: &Operation) -> Result<(Vec<Type>, Vec<Type>), String> {
    match op.attr("function_type") {
        Some(Attribute::Type(Type::Function(ins, outs))) => Ok((ins.clone(), outs.clone())),
        _ => Err("toycalc.func is missing its 'function_type' attribute".into()),
    }
}

fn verify_toycalc_op(ir: &Ir, op: OpId) -> Vec<String> {
    let mut errs = Vec::new();
    let opd = ir.op(op);
    match opd.name.as_str() {
        CONST => {
            if opd.num_operands() != 0 {
                errs.push(format!("toycalc.const expects 0 operands, found {}", opd.num_operands()));
            }
            if !opd.regions.is_empty() {
                errs.push("toycalc.const must not have regions".into());
            }
            match opd.attr("value") {
                Some(Attribute::Int(_)) | Some(Attribute::Float(_)) => {}
                _ => errs.push("toycalc.const needs a numeric 'value' attribute".into()),
            }
            match opd.results.first() {
                // integer constants of any width (incl. i1, like MLIR's
                // arith.constant on signless integers)
                Some(v) if v.ty.is_int() => {}
                Some(v) => errs.push(format!(
                    "toycalc.const with an integer value must have an integer result type, found {}",
                    v.ty
                )),
                None => errs.push("toycalc.const must have one result".into()),
            }
        }
        ADD | MUL => {
            if opd.num_operands() != 2 {
                errs.push(format!("{} expects 2 operands, found {}", opd.name, opd.num_operands()));
            }
            if opd.num_results() != 1 {
                errs.push(format!("{} expects 1 result, found {}", opd.name, opd.num_results()));
            }
            for v in &opd.operands {
                if v.ty != Type::I64 {
                    errs.push(format!("{} operands must be i64, found {}", opd.name, v.ty));
                }
            }
            if let Some(v) = opd.results.first() {
                if v.ty != Type::I64 {
                    errs.push(format!("{} result must be i64, found {}", opd.name, v.ty));
                }
            }
            if !opd.regions.is_empty() {
                errs.push(format!("{} must not have regions", opd.name));
            }
        }
        CMP => {
            if opd.num_operands() != 2 {
                errs.push(format!("toycalc.cmp expects 2 operands, found {}", opd.num_operands()));
            }
            for v in &opd.operands {
                if v.ty != Type::I64 {
                    errs.push(format!("toycalc.cmp operands must be i64, found {}", v.ty));
                }
            }
            match opd.attr("predicate") {
                Some(Attribute::Str(s)) if PREDICATES.contains(&s.as_str()) => {}
                Some(Attribute::Str(s)) => errs.push(format!(
                    "toycalc.cmp predicate '{}' is not one of {:?}", s, PREDICATES
                )),
                _ => errs.push("toycalc.cmp needs a string 'predicate' attribute".into()),
            }
            match opd.results.first() {
                Some(v) if v.ty == Type::I1 => {}
                Some(v) => errs.push(format!("toycalc.cmp result must be i1, found {}", v.ty)),
                None => errs.push("toycalc.cmp must have one result".into()),
            }
            if !opd.regions.is_empty() {
                errs.push("toycalc.cmp must not have regions".into());
            }
        }
        RETURN => {
            if opd.num_results() != 0 {
                errs.push(format!("toycalc.return must have no results, found {}", opd.num_results()));
            }
            if opd.num_operands() > 1 {
                errs.push(format!("toycalc.return expects 0 or 1 operands, found {}", opd.num_operands()));
            }
            // NOTE: the operand's *type* is validated against the enclosing
            // function signature by the toycalc.func check below, so it is
            // not constrained here (it may legitimately be i1).
            if !opd.regions.is_empty() {
                errs.push("toycalc.return must not have regions".into());
            }
        }
        FUNC => {
            match opd.attr("sym_name") {
                Some(Attribute::Str(_)) => {}
                _ => errs.push("toycalc.func needs a string 'sym_name' attribute".into()),
            }
            let (ins, outs) = match func_signature(opd) {
                Ok(sig) => sig,
                Err(e) => {
                    errs.push(e);
                    return errs;
                }
            };
            if opd.regions.len() != 1 {
                errs.push(format!("toycalc.func expects 1 region, found {}", opd.regions.len()));
                return errs;
            }
            let region = ir.region(opd.regions[0]);
            if region.kind != RegionKind::SsaCfg {
                errs.push("toycalc.func region must be an SSACFG region".into());
            }
            if region.blocks.len() != 1 {
                errs.push(format!(
                    "toycalc.func body must be a single block, found {}",
                    region.blocks.len()
                ));
                return errs;
            }
            let block = ir.block(region.blocks[0]);
            if block.args.len() != ins.len() {
                errs.push(format!(
                    "toycalc.func body has {} block argument(s) but the signature declares {}",
                    block.args.len(),
                    ins.len()
                ));
            } else {
                for (i, (arg, want)) in block.args.iter().zip(ins.iter()).enumerate() {
                    if &arg.ty != want {
                        errs.push(format!(
                            "toycalc.func block argument {} has type {} but the signature declares {}",
                            i, arg.ty, want
                        ));
                    }
                }
            }
            match block.last_op() {
                Some(last) => {
                    let last = ir.op(last);
                    if last.name != RETURN {
                        errs.push(format!(
                            "toycalc.func body must end with toycalc.return, found '{}'",
                            last.name
                        ));
                    } else if last.num_operands() != outs.len() {
                        errs.push(format!(
                            "toycalc.return returns {} value(s) but the signature declares {}",
                            last.num_operands(),
                            outs.len()
                        ));
                    } else if let (Some(v), Some(want)) = (last.operands.first(), outs.first()) {
                        if &v.ty != want {
                            errs.push(format!(
                                "toycalc.return value has type {} but the signature declares {}",
                                v.ty, want
                            ));
                        }
                    }
                }
                None => errs.push("toycalc.func body block is empty: missing toycalc.return".into()),
            }
        }
        _ => {}
    }
    errs
}

// ------------------------------------------------------------------
// builder helpers (used by tests and the CLI demo)
// ------------------------------------------------------------------

pub struct ToycalcBuilder<'a> {
    pub ir: &'a mut Ir,
}

impl<'a> ToycalcBuilder<'a> {
    pub fn new(ir: &'a mut Ir) -> Self {
        ToycalcBuilder { ir }
    }

    pub fn const_i64(&mut self, block: BlockId, v: i64) -> Value {
        let op = self.ir.alloc_op(CONST);
        self.ir.op_mut(op).set_attr("value", Attribute::Int(v));
        let value = self.ir.add_op_result(op, Type::I64);
        self.ir.push_op(block, op);
        value
    }

    pub fn add(&mut self, block: BlockId, a: Value, b: Value) -> Value {
        let op = self.ir.alloc_op(ADD);
        self.ir.op_mut(op).operands.push(a);
        self.ir.op_mut(op).operands.push(b);
        let value = self.ir.add_op_result(op, Type::I64);
        self.ir.push_op(block, op);
        value
    }

    pub fn mul(&mut self, block: BlockId, a: Value, b: Value) -> Value {
        let op = self.ir.alloc_op(MUL);
        self.ir.op_mut(op).operands.push(a);
        self.ir.op_mut(op).operands.push(b);
        let value = self.ir.add_op_result(op, Type::I64);
        self.ir.push_op(block, op);
        value
    }

    pub fn cmp(&mut self, block: BlockId, pred: &str, a: Value, b: Value) -> Value {
        let op = self.ir.alloc_op(CMP);
        self.ir.op_mut(op).set_attr("predicate", Attribute::Str(pred.to_string()));
        self.ir.op_mut(op).operands.push(a);
        self.ir.op_mut(op).operands.push(b);
        let value = self.ir.add_op_result(op, Type::I1);
        self.ir.push_op(block, op);
        value
    }

    pub fn ret(&mut self, block: BlockId, v: Option<Value>) {
        let op = self.ir.alloc_op(RETURN);
        if let Some(v) = v {
            self.ir.op_mut(op).operands.push(v);
        }
        self.ir.push_op(block, op);
    }

    /// Create a `toycalc.func` in the module block; returns (op, body block).
    pub fn func(&mut self, name: &str, inputs: &[Type], outputs: &[Type]) -> (OpId, BlockId) {
        let op = self.ir.alloc_op(FUNC);
        self.ir.op_mut(op).set_attr("sym_name", Attribute::Str(name.to_string()));
        self.ir.op_mut(op).set_attr(
            "function_type",
            Attribute::Type(Type::Function(inputs.to_vec(), outputs.to_vec())),
        );
        let region = self.ir.alloc_region(RegionKind::SsaCfg);
        self.ir.add_region_to_op(op, region);
        let block = self.ir.alloc_block();
        self.ir.add_block_to_region(region, block);
        for ty in inputs {
            self.ir.add_block_arg(block, ty.clone());
        }
        let module_block = self.ir.root_block();
        self.ir.push_op(module_block, op);
        (op, block)
    }
}
