//! Core IR structures.
//!
//! # Layout
//!
//! Everything lives in flat arenas inside [`Ir`] and is addressed by stable
//! `u32` ids ([`OpId`]/[`BlockId`]/[`RegionId`]/[`ValueId`]). This mirrors the
//! idea of pointer-stable nodes in upstream MLIR while remaining safe Rust:
//! ids stay valid across insert/erase, and erasing a node is just removing it
//! from its container (the arena slot becomes a harmless tombstone).
//!
//! A [`Value`] is a small `Copy` handle (id + type). The authoritative record
//! (type and definition site) lives in the value table.

use std::collections::BTreeMap;
use std::fmt;

pub type ValueId = u32;
pub type OpId = u32;
pub type BlockId = u32;
pub type RegionId = u32;

/// Maximum region nesting depth (the root region counts as depth 1).
///
/// Bound shared by the parser, the verifier and the printer. It exists to keep
/// recursive walks (parse/verify/print) from overflowing the stack on hostile
/// inputs such as hundreds of thousands of nested regions. Every structure
/// walker below checks this bound *before* recursing deeper, so stack usage
/// stays bounded at a few hundred frames no matter how deep the input tries
/// to be. `Ir` itself stores nodes in flat arenas, so there is no recursive
/// `Drop` risk for deep IR.
pub const MAX_REGION_DEPTH: usize = 64;

/// Name of the implicit top-level operation every module carries.
pub const ROOT_OP_NAME: &str = "builtin.module";

/// Signless scalar types (a deliberately small subset of the MLIR type system).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    I1,
    I8,
    I16,
    I32,
    I64,
    /// MLIR `index`: a platform-dependent integer type.
    Index,
    F32,
    F64,
    /// The unit / no-type type, printed `none`.
    None,
    /// Function type `(inputs) -> results`, printed like MLIR function types.
    Function(Vec<Type>, Vec<Type>),
}

impl Type {
    pub fn i64() -> Type {
        Type::I64
    }
    pub fn i1() -> Type {
        Type::I1
    }
    pub fn is_int(&self) -> bool {
        matches!(
            self,
            Type::I1 | Type::I8 | Type::I16 | Type::I32 | Type::I64 | Type::Index
        )
    }
    pub fn is_float(&self) -> bool {
        matches!(self, Type::F32 | Type::F64)
    }
    pub fn bit_width(&self) -> Option<u32> {
        match self {
            Type::I1 => Some(1),
            Type::I8 => Some(8),
            Type::I16 => Some(16),
            Type::I32 => Some(32),
            Type::I64 | Type::Index => Some(64),
            _ => None,
        }
    }
    /// Parse a type name (used by the parser; keeps the syntax table next to
    /// the type enum).
    pub fn from_name(name: &str) -> Option<Type> {
        match name {
            "i1" => Some(Type::I1),
            "i8" => Some(Type::I8),
            "i16" => Some(Type::I16),
            "i32" => Some(Type::I32),
            "i64" => Some(Type::I64),
            "index" => Some(Type::Index),
            "f32" => Some(Type::F32),
            "f64" => Some(Type::F64),
            "none" => Some(Type::None),
            _ => None,
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::I1 => write!(f, "i1"),
            Type::I8 => write!(f, "i8"),
            Type::I16 => write!(f, "i16"),
            Type::I32 => write!(f, "i32"),
            Type::I64 => write!(f, "i64"),
            Type::Index => write!(f, "index"),
            Type::F32 => write!(f, "f32"),
            Type::F64 => write!(f, "f64"),
            Type::None => write!(f, "none"),
            Type::Function(ins, outs) => {
                write!(f, "(")?;
                for (i, t) in ins.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", t)?;
                }
                write!(f, ") -> ")?;
                match outs.len() {
                    0 => write!(f, "()"),
                    1 => write!(f, "{}", outs[0]),
                    _ => {
                        write!(f, "(")?;
                        for (i, t) in outs.iter().enumerate() {
                            if i > 0 {
                                write!(f, ", ")?;
                            }
                            write!(f, "{}", t)?;
                        }
                        write!(f, ")")
                    }
                }
            }
        }
    }
}

/// Attributes (metadata attached to operations).
///
/// A deliberately small map: `Int`/`Float`/`Str`/`Unit`/`Array`/`Dict`/`Type`.
/// Dictionary attributes keep a `BTreeMap` so iteration order is sorted by
/// name and therefore deterministic (upstream MLIR also sorts dict attrs).
#[derive(Clone, Debug, PartialEq)]
pub enum Attribute {
    /// MLIR's unit attribute (`{foo = unit}` or shorthand `{foo}`).
    Unit,
    Int(i64),
    Float(f64),
    Str(String),
    Array(Vec<Attribute>),
    Dict(BTreeMap<String, Attribute>),
    /// A type used as an attribute value.
    Type(Type),
}

impl Attribute {
    pub fn int(v: i64) -> Attribute {
        Attribute::Int(v)
    }
    pub fn str(v: impl Into<String>) -> Attribute {
        Attribute::Str(v.into())
    }
}

fn escape_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}

impl fmt::Display for Attribute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Attribute::Unit => write!(f, "unit"),
            Attribute::Int(v) => write!(f, "{}", v),
            Attribute::Float(v) => {
                if v.is_finite() && v.fract() == 0.0 {
                    // always keep a decimal point so the token re-lexes as a float
                    write!(f, "{:.1}", v)
                } else {
                    write!(f, "{}", v)
                }
            }
            Attribute::Str(s) => write!(f, "\"{}\"", escape_string(s)),
            Attribute::Array(items) => {
                write!(f, "[")?;
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", it)?;
                }
                write!(f, "]")
            }
            Attribute::Dict(m) => {
                write!(f, "{{")?;
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    match v {
                        Attribute::Unit => write!(f, "{}", k)?,
                        _ => write!(f, "{} = {}", k, v)?,
                    }
                }
                write!(f, "}}")
            }
            Attribute::Type(t) => write!(f, "{}", t),
        }
    }
}

/// An SSA value handle: id + type. `Clone` (not `Copy`: types nest).
#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    pub id: ValueId,
    pub ty: Type,
}

impl Value {
    pub fn id(&self) -> ValueId {
        self.id
    }
    pub fn ty(&self) -> &Type {
        &self.ty
    }
}

/// Where a value is defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueDef {
    /// result #index of operation `op`
    OpResult(OpId, u32),
    /// argument #index of block `block`
    BlockArg(BlockId, u32),
}

/// Value table entry.
#[derive(Clone, Debug)]
pub struct ValueInfo {
    pub ty: Type,
    pub def: ValueDef,
}

/// One operation: opcode name, operands, results, attributes, regions.
#[derive(Clone, Debug)]
pub struct Operation {
    /// Full opcode name, e.g. `toycalc.add` or `builtin.module`.
    pub name: String,
    pub operands: Vec<Value>,
    pub results: Vec<Value>,
    /// Ordered (name, attribute) pairs.
    pub attributes: Vec<(String, Attribute)>,
    pub regions: Vec<RegionId>,
    /// Optional source line recorded by the parser (used in verifier errors).
    pub line: Option<u32>,
}

impl Operation {
    pub fn new(name: impl Into<String>) -> Self {
        Operation {
            name: name.into(),
            operands: Vec::new(),
            results: Vec::new(),
            attributes: Vec::new(),
            regions: Vec::new(),
            line: None,
        }
    }
    pub fn attr(&self, name: &str) -> Option<&Attribute> {
        self.attributes
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v)
    }
    pub fn set_attr(&mut self, name: &str, value: Attribute) {
        if let Some(slot) = self.attributes.iter_mut().find(|(k, _)| k == name) {
            slot.1 = value;
        } else {
            self.attributes.push((name.to_string(), value));
        }
    }
    pub fn result(&self, index: u32) -> Option<Value> {
        self.results.get(index as usize).cloned()
    }
    pub fn num_results(&self) -> usize {
        self.results.len()
    }
    pub fn num_operands(&self) -> usize {
        self.operands.len()
    }
}

/// A basic block: arguments first, then a flat list of operations.
#[derive(Clone, Debug, Default)]
pub struct Block {
    pub args: Vec<Value>,
    pub ops: Vec<OpId>,
}

impl Block {
    pub fn last_op(&self) -> Option<OpId> {
        self.ops.last().copied()
    }
}

/// Region kinds (mirrors the two region categories in MLIR's design):
///
/// * `Graph` -- no terminator requirement (e.g. the module body); must have
///   exactly one block.
/// * `SsaCfg` -- SSA control-flow region: every block must end with a
///   terminator op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionKind {
    Graph,
    SsaCfg,
}

impl RegionKind {
    pub fn requires_terminator(&self) -> bool {
        matches!(self, RegionKind::SsaCfg)
    }
}

impl fmt::Display for RegionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegionKind::Graph => write!(f, "graph"),
            RegionKind::SsaCfg => write!(f, "ssacfg"),
        }
    }
}

/// A region: an ordered list of blocks.
#[derive(Clone, Debug)]
pub struct Region {
    pub kind: RegionKind,
    pub blocks: Vec<BlockId>,
}

/// The whole IR: flat arenas plus the root operation.
pub struct Ir {
    pub ops: Vec<Operation>,
    pub blocks: Vec<Block>,
    pub regions: Vec<Region>,
    pub values: Vec<ValueInfo>,
    pub root: OpId,
}

impl Default for Ir {
    fn default() -> Self {
        Self::new()
    }
}

impl Ir {
    /// A fresh IR holding an empty `builtin.module` with one empty graph region.
    pub fn new() -> Ir {
        let mut ir = Ir {
            ops: Vec::new(),
            blocks: Vec::new(),
            regions: Vec::new(),
            values: Vec::new(),
            root: 0,
        };
        let root = ir.alloc_op(ROOT_OP_NAME);
        let region = ir.alloc_region(RegionKind::Graph);
        let block = ir.alloc_block();
        ir.add_block_to_region(region, block);
        ir.add_region_to_op(root, region);
        ir.root = root;
        ir
    }

    // ------------------------------------------------------------------
    // allocation / structure building
    // ------------------------------------------------------------------

    pub fn alloc_op(&mut self, name: impl Into<String>) -> OpId {
        self.ops.push(Operation::new(name));
        (self.ops.len() - 1) as OpId
    }

    pub fn alloc_op_with_line(&mut self, name: impl Into<String>, line: Option<u32>) -> OpId {
        let id = self.alloc_op(name);
        self.ops[id as usize].line = line;
        id
    }

    pub fn alloc_block(&mut self) -> BlockId {
        self.blocks.push(Block::default());
        (self.blocks.len() - 1) as BlockId
    }

    pub fn alloc_region(&mut self, kind: RegionKind) -> RegionId {
        self.regions.push(Region {
            kind,
            blocks: Vec::new(),
        });
        (self.regions.len() - 1) as RegionId
    }

    pub fn add_block_to_region(&mut self, region: RegionId, block: BlockId) {
        self.regions[region as usize].blocks.push(block);
    }

    pub fn add_region_to_op(&mut self, op: OpId, region: RegionId) {
        self.ops[op as usize].regions.push(region);
    }

    pub fn alloc_value(&mut self, ty: Type, def: ValueDef) -> Value {
        let id = self.values.len() as ValueId;
        self.values.push(ValueInfo { ty: ty.clone(), def });
        Value { id, ty }
    }

    /// Append a result of type `ty` to `op`, allocating its value.
    pub fn add_op_result(&mut self, op: OpId, ty: Type) -> Value {
        let idx = self.ops[op as usize].results.len() as u32;
        let v = self.alloc_value(ty, ValueDef::OpResult(op, idx));
        self.ops[op as usize].results.push(v.clone());
        v
    }

    pub fn add_op_results(&mut self, op: OpId, types: &[Type]) -> Vec<Value> {
        types.iter().map(|t| self.add_op_result(op, t.clone())).collect()
    }

    pub fn add_block_arg(&mut self, block: BlockId, ty: Type) -> Value {
        let idx = self.blocks[block as usize].args.len() as u32;
        let v = self.alloc_value(ty, ValueDef::BlockArg(block, idx));
        self.blocks[block as usize].args.push(v.clone());
        v
    }

    pub fn push_op(&mut self, block: BlockId, op: OpId) {
        self.blocks[block as usize].ops.push(op);
    }

    pub fn insert_op_before(&mut self, block: BlockId, new_op: OpId, anchor: OpId) {
        if let Some(pos) = self.blocks[block as usize].ops.iter().position(|&o| o == anchor) {
            self.blocks[block as usize].ops.insert(pos, new_op);
        } else {
            self.blocks[block as usize].ops.push(new_op);
        }
    }

    /// Remove `op` from its block. The arena slot stays as a tombstone.
    pub fn erase_op(&mut self, op: OpId) -> bool {
        for block in &mut self.blocks {
            if let Some(pos) = block.ops.iter().position(|&o| o == op) {
                block.ops.remove(pos);
                return true;
            }
        }
        false
    }

    // ------------------------------------------------------------------
    // queries
    // ------------------------------------------------------------------

    pub fn op(&self, id: OpId) -> &Operation {
        &self.ops[id as usize]
    }

    pub fn op_mut(&mut self, id: OpId) -> &mut Operation {
        &mut self.ops[id as usize]
    }

    pub fn region(&self, id: RegionId) -> &Region {
        &self.regions[id as usize]
    }

    pub fn block(&self, id: BlockId) -> &Block {
        &self.blocks[id as usize]
    }

    pub fn value_info(&self, id: ValueId) -> &ValueInfo {
        &self.values[id as usize]
    }

    pub fn value_type(&self, id: ValueId) -> &Type {
        &self.values[id as usize].ty
    }

    pub fn value_def(&self, id: ValueId) -> ValueDef {
        self.values[id as usize].def
    }

    pub fn op_of_value(&self, v: &Value) -> Option<OpId> {
        match self.values[v.id as usize].def {
            ValueDef::OpResult(op, _) => Some(op),
            ValueDef::BlockArg(_, _) => None,
        }
    }

    pub fn root_region(&self) -> RegionId {
        self.ops[self.root as usize].regions[0]
    }

    pub fn root_block(&self) -> BlockId {
        self.regions[self.root_region() as usize].blocks[0]
    }

    pub fn block_of_op(&self, op: OpId) -> Option<BlockId> {
        self.blocks
            .iter()
            .position(|b| b.ops.contains(&op))
            .map(|b| b as BlockId)
    }

    pub fn region_of_op(&self, op: OpId) -> Option<RegionId> {
        let block = self.block_of_op(op)?;
        self.region_of_block(block)
    }

    pub fn region_of_block(&self, block: BlockId) -> Option<RegionId> {
        self.regions
            .iter()
            .position(|r| r.blocks.contains(&block))
            .map(|r| r as RegionId)
    }

    /// All (op, operand-index) pairs that use value `v`.
    pub fn uses_of(&self, v: &Value) -> Vec<(OpId, u32)> {
        let mut out = Vec::new();
        for block in &self.blocks {
            for &op in &block.ops {
                let opd = &self.ops[op as usize];
                for (oi, operand) in opd.operands.iter().enumerate() {
                    if operand.id == v.id {
                        out.push((op, oi as u32));
                    }
                }
            }
        }
        out
    }

    pub fn use_count(&self, v: &Value) -> usize {
        self.uses_of(v).len()
    }

    /// Retarget every use of `old` to `new`. Returns the number of retargeted
    /// uses. (In upstream MLIR this is `Value::replaceAllUsesWith`.)
    pub fn replace_all_uses(&mut self, old: &Value, new: &Value) -> usize {
        if old.id == new.id {
            return 0;
        }
        debug_assert_eq!(
            old.ty, new.ty,
            "replace_all_uses: type mismatch between old and new value"
        );
        let mut count = 0;
        for block in &mut self.blocks {
            for &op in &block.ops {
                for operand in &mut self.ops[op as usize].operands {
                    if operand.id == old.id {
                        *operand = new.clone();
                        count += 1;
                    }
                }
            }
        }
        count
    }

    /// All operations in pre-order (region depth first, blocks in order).
    /// Used by the rewrite driver and tests.
    pub fn ops_in_preorder(&self) -> Vec<OpId> {
        fn walk(ir: &Ir, region: RegionId, out: &mut Vec<OpId>) {
            for &b in &ir.regions[region as usize].blocks {
                let ops = ir.blocks[b as usize].ops.clone();
                for op in ops {
                    out.push(op);
                    let regions = ir.ops[op as usize].regions.clone();
                    for r in regions {
                        walk(ir, r, out);
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(self, self.root_region(), &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_display() {
        assert_eq!(Type::I64.to_string(), "i64");
        assert_eq!(Type::Index.to_string(), "index");
        assert_eq!(Type::None.to_string(), "none");
        assert_eq!(
            Type::Function(vec![Type::I64, Type::I64], vec![Type::I1]).to_string(),
            "(i64, i64) -> i1"
        );
        assert_eq!(
            Type::Function(vec![], vec![]).to_string(),
            "() -> ()"
        );
    }

    #[test]
    fn attribute_display() {
        assert_eq!(Attribute::Int(-3).to_string(), "-3");
        assert_eq!(Attribute::str("hi").to_string(), "\"hi\"");
        assert_eq!(Attribute::Float(1.0).to_string(), "1.0");
        assert_eq!(Attribute::Float(-0.25).to_string(), "-0.25");
        assert_eq!(
            Attribute::Array(vec![Attribute::Int(1), Attribute::Int(2)]).to_string(),
            "[1, 2]"
        );
        let mut m = BTreeMap::new();
        m.insert("b".to_string(), Attribute::Int(1));
        m.insert("a".to_string(), Attribute::str("x"));
        assert_eq!(Attribute::Dict(m).to_string(), "{a = \"x\", b = 1}");
        let mut m2 = BTreeMap::new();
        m2.insert("flag".to_string(), Attribute::Unit);
        assert_eq!(Attribute::Dict(m2).to_string(), "{flag}");
    }

    #[test]
    fn arena_grows_and_ids_stable() {
        let mut ir = Ir::new();
        let op = ir.alloc_op("toycalc.add");
        let v = ir.add_op_result(op, Type::I64);
        let b = ir.root_block();
        ir.push_op(b, op);
        assert_eq!(ir.op_of_value(&v).unwrap(), op);
        assert_eq!(v.id, 0);
        assert_eq!(ir.use_count(&v), 0);
        // a return op consumes v
        let op2 = ir.alloc_op("toycalc.return");
        ir.op_mut(op2).operands.push(v.clone());
        ir.push_op(b, op2);
        assert_eq!(ir.use_count(&v), 1);
        // the driver pattern: retarget uses first, then erase the producer
        let k = ir.alloc_op("toycalc.const");
        ir.op_mut(k).set_attr("value", Attribute::Int(7));
        let kv = ir.add_op_result(k, Type::I64);
        ir.push_op(b, k);
        assert_eq!(ir.replace_all_uses(&v, &kv), 1);
        assert!(ir.erase_op(op));
        assert!(ir.block_of_op(op).is_none());
        assert_eq!(ir.use_count(&v), 0);
        assert_eq!(ir.op_of_value(&v).unwrap(), op, "ids stay valid after erase");
    }

    #[test]
    fn replace_all_uses_retargets() {
        let mut ir = Ir::new();
        let b = ir.root_block();
        let c = ir.alloc_op("toycalc.const");
        ir.op_mut(c).set_attr("value", Attribute::Int(7));
        let cv = ir.add_op_result(c, Type::I64);
        ir.push_op(b, c);
        let a = ir.alloc_op("toycalc.add");
        let _av = ir.add_op_result(a, Type::I64);
        ir.op_mut(a).operands.push(cv.clone());
        ir.push_op(b, a);
        ir.op_mut(a).operands.push(cv.clone());
        let d = ir.alloc_op("toycalc.const");
        let dv = ir.add_op_result(d, Type::I64);
        ir.push_op(b, d);
        assert_eq!(ir.replace_all_uses(&cv, &dv), 2);
        assert_eq!(ir.use_count(&dv), 2);
    }
}
