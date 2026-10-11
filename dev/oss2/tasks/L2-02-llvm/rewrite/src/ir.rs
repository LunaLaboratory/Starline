//! # ir - in-memory SSA intermediate representation
//!
//! Design notes (full rationale in `DESIGN-NOTES.md`):
//!
//! * A [`Value`] is a small, `Copy`, hashable handle. It is one of
//!   [`Value::Argument`] (a function parameter), [`Value::BlockArg`] (an
//!   argument of a basic block, used *instead of* PHI nodes),
//!   [`Value::InstResult`] (the value produced by an instruction), or
//!   [`Value::Constant`] (an `i64` literal).
//! * Numeric ids are handed out from a single per-function counter, so every
//!   named value in a function can be printed as `%v<id>` without collisions.
//! * An [`Inst`] is simultaneously a *value* (it may define a result id) and a
//!   *user* (it references other values as operands). That flattens the
//!   llvm::Value / llvm::User split into one struct, which is the only shape
//!   needed for a whole-function in-memory IR.
//! * Merges are expressed by passing arguments along the branch
//!   (`br label %m(%a, %b)`); there is deliberately no PHI opcode.
//! * Only `i64` exists as a type, so types are not modelled.
//!
//! This IR is *inspired by* LLVM IR's shape. It is not LLVM IR and cannot be
//! consumed by `llvm-as` or any other LLVM tool.

use std::collections::HashMap;
use std::collections::HashSet;
use std::fmt;

/// The single scalar type of the IR. Every value is `i64`.
pub const WORD_TYPE: &str = "i64";

/// Index of a function inside [`Module::functions`].
pub type FuncRef = usize;
/// Index of a block inside [`Function::blocks`].
pub type BlockRef = usize;

/// An SSA value handle.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Value {
    /// A literal constant.
    Constant(i64),
    /// The `i`-th parameter of the enclosing function.
    Argument(u32),
    /// A basic-block argument, identified by its value id.
    BlockArg(u32),
    /// The value defined by an instruction result.
    InstResult(u32),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Value::Constant(c) => write!(f, "{c}"),
            Value::Argument(i) | Value::BlockArg(i) | Value::InstResult(i) => write!(f, "%v{i}"),
        }
    }
}

impl Value {
    /// Returns the literal, if this is a constant.
    pub fn as_constant(self) -> Option<i64> {
        match self {
            Value::Constant(c) => Some(c),
            _ => None,
        }
    }

    /// True if this is a literal constant.
    pub fn is_constant(self) -> bool {
        matches!(self, Value::Constant(_))
    }

    /// The value id if this is a named (non-constant) value.
    pub fn id(self) -> Option<u32> {
        match self {
            Value::Argument(i) | Value::BlockArg(i) | Value::InstResult(i) => Some(i),
            Value::Constant(_) => None,
        }
    }
}

/// Integer comparison predicate. The front end only ever produces [`Pred::Slt`]
/// (for `<`) and [`Pred::Ne`] (to test "is non-zero"), but the whole set is
/// modelled because constant folding and the verifier behave uniformly over it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pred {
    /// Signed less than.
    Slt,
    /// Signed greater than.
    Sgt,
    /// Signed less or equal.
    Sle,
    /// Signed greater or equal.
    Sge,
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
}

impl Pred {
    /// LLVM-IR-style mnemonic, e.g. `slt`.
    pub fn mnemonic(self) -> &'static str {
        match self {
            Pred::Slt => "slt",
            Pred::Sgt => "sgt",
            Pred::Sle => "sle",
            Pred::Sge => "sge",
            Pred::Eq => "eq",
            Pred::Ne => "ne",
        }
    }

    /// Evaluates the predicate, returning 0 or 1 like LLVM's `i1`.
    pub fn eval(self, l: i64, r: i64) -> i64 {
        let b = match self {
            Pred::Slt => l < r,
            Pred::Sgt => l > r,
            Pred::Sle => l <= r,
            Pred::Sge => l >= r,
            Pred::Eq => l == r,
            Pred::Ne => l != r,
        };
        i64::from(b)
    }
}

/// The opcode plus operands of one instruction.
#[derive(Clone, Debug)]
pub enum Kind {
    /// `l + r` (wrapping).
    Add(Value, Value),
    /// `l - r` (wrapping).
    Sub(Value, Value),
    /// `l * r` (wrapping).
    Mul(Value, Value),
    /// `l / r` (traps on division by zero).
    SDiv(Value, Value),
    /// `l % r` (traps on division by zero).
    SRem(Value, Value),
    /// Signed comparison; result is `0` or `1`.
    ICmp(Pred, Value, Value),
    /// Call to `functions[fref]`; always produces a value.
    Call(FuncRef, Vec<Value>),
    /// Unconditional branch, passing `args` to the target block.
    Br(BlockRef, Vec<Value>),
    /// `br i1 cond, label then(args), label else(args)`.
    CondBr(Value, BlockRef, Vec<Value>, BlockRef, Vec<Value>),
    /// `ret i64 v`.
    Ret(Value),
}

/// One instruction: an optional result id plus its opcode.
///
/// Keeping the result id on the instruction (rather than deriving it from
/// position) is what lets the passes talk about "the value defined by this
/// instruction" without threading around a location.
#[derive(Clone, Debug)]
pub struct Inst {
    /// Id of the value this instruction defines, if any.
    pub result: Option<u32>,
    /// Opcode and operands.
    pub kind: Kind,
}

impl Inst {
    /// Terminators and calls must never be deleted by DCE: removing them would
    /// change observable behaviour. Arithmetic and comparisons are pure.
    pub fn has_side_effects(&self) -> bool {
        matches!(
            self.kind,
            Kind::Call(..) | Kind::Br(..) | Kind::CondBr(..) | Kind::Ret(..)
        )
    }

    /// True for `br`, `condbr`, `ret`.
    pub fn is_terminator(&self) -> bool {
        matches!(self.kind, Kind::Br(..) | Kind::CondBr(..) | Kind::Ret(..))
    }

    /// True if the opcode defines a value. Used by the builder to auto-number.
    pub fn produces_value(kind: &Kind) -> bool {
        matches!(
            kind,
            Kind::Add(..)
                | Kind::Sub(..)
                | Kind::Mul(..)
                | Kind::SDiv(..)
                | Kind::SRem(..)
                | Kind::ICmp(..)
                | Kind::Call(..)
        )
    }
}

/// A basic block: a label, its arguments (the PHI replacement), and a
/// straight-line body ending in a terminator.
#[derive(Clone, Debug, Default)]
pub struct Block {
    /// Human-readable label, e.g. `entry`, `then`, `ifcont`.
    pub label: String,
    /// Value ids of the block arguments, in order.
    pub args: Vec<u32>,
    /// Instructions in program order; the last one must be a terminator.
    pub insts: Vec<Inst>,
}

impl Block {
    /// A labelled block with no arguments.
    pub fn new(label: &str) -> Self {
        Block {
            label: label.to_string(),
            args: Vec::new(),
            insts: Vec::new(),
        }
    }

    /// The terminator, if the block is well formed.
    pub fn terminator(&self) -> Option<&Inst> {
        self.insts.last().filter(|i| i.is_terminator())
    }
}

/// A function signature plus (for definitions) its blocks.
#[derive(Clone, Debug, Default)]
pub struct Function {
    /// Symbol name.
    pub name: String,
    /// Parameter names. `params.len()` is the arity; ids `0..len` are
    /// [`Value::Argument`] ids.
    pub params: Vec<String>,
    /// True for `extern` declarations, which have no blocks.
    pub is_extern: bool,
    /// Blocks in creation order; index 0 is the entry block.
    pub blocks: Vec<Block>,
    /// Next unused value id. Starts at `params.len()`.
    pub next_value: u32,
}

impl Function {
    /// A definition with `params` and no blocks yet.
    pub fn new(name: &str, params: Vec<String>) -> Self {
        let next = params.len() as u32;
        Function {
            name: name.to_string(),
            params,
            is_extern: false,
            blocks: Vec::new(),
            next_value: next,
        }
    }

    /// An `extern` declaration.
    pub fn new_extern(name: &str, params: Vec<String>) -> Self {
        Function {
            next_value: params.len() as u32,
            is_extern: true,
            ..Function::new(name, params)
        }
    }

    /// Allocates a fresh value id.
    pub fn alloc_value(&mut self) -> u32 {
        let id = self.next_value;
        self.next_value += 1;
        id
    }

    /// The entry block (index 0).
    pub fn entry(&self) -> &Block {
        &self.blocks[0]
    }

    /// Looks a block up by label.
    pub fn block_index(&self, label: &str) -> Option<BlockRef> {
        self.blocks.iter().position(|b| b.label == label)
    }

    /// Appends `kind` to `block`, auto-numbering the result when the opcode
    /// produces one. This is the primitive the IR builder uses.
    pub fn push_inst(&mut self, block: BlockRef, kind: Kind) -> Option<Value> {
        let result = if Inst::produces_value(&kind) {
            Some(self.alloc_value())
        } else {
            None
        };
        self.blocks[block].insts.push(Inst { result, kind });
        result.map(Value::InstResult)
    }

    /// Rewrites every occurrence of instruction-result `from` to `to`.
    pub fn replace_value(&mut self, from: u32, to: Value) {
        self.map_values(|v| if v == Value::InstResult(from) { to } else { v });
    }

    /// Maps every value operand through `f`.
    pub fn map_values<F: Fn(Value) -> Value>(&mut self, f: F) {
        for b in &mut self.blocks {
            for inst in &mut b.insts {
                map_inst_values(inst, &f);
            }
        }
    }

    /// Use count per instruction-result id (how many operands reference it).
    pub fn use_counts(&self) -> HashMap<u32, usize> {
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for b in &self.blocks {
            for inst in &b.insts {
                for_each_value(&inst.kind, |v| {
                    if let Value::InstResult(id) = v {
                        *counts.entry(id).or_insert(0) += 1;
                    }
                });
            }
        }
        counts
    }

    /// Ids of instruction results whose definition must not be removed.
    pub fn pinned_results(&self) -> HashSet<u32> {
        let mut set = HashSet::new();
        for b in &self.blocks {
            for inst in &b.insts {
                if let Some(id) = inst.result {
                    if inst.has_side_effects() {
                        set.insert(id);
                    }
                }
            }
        }
        set
    }

    /// Maps an instruction-result id to `(block, instruction index)`.
    pub fn def_sites(&self) -> HashMap<u32, (BlockRef, usize)> {
        let mut map = HashMap::new();
        for (bi, b) in self.blocks.iter().enumerate() {
            for (ii, inst) in b.insts.iter().enumerate() {
                if let Some(id) = inst.result {
                    map.insert(id, (bi, ii));
                }
            }
        }
        map
    }

    /// Maps a block-argument id to the block that declares it.
    pub fn block_arg_sites(&self) -> HashMap<u32, BlockRef> {
        let mut map = HashMap::new();
        for (bi, b) in self.blocks.iter().enumerate() {
            for &id in &b.args {
                map.insert(id, bi);
            }
        }
        map
    }

    /// Successor blocks in program order (targets of all terminators).
    pub fn successors(&self, block: BlockRef) -> Vec<BlockRef> {
        let mut out = Vec::new();
        if let Some(t) = self.blocks[block].terminator() {
            match &t.kind {
                Kind::Br(d, _) => out.push(*d),
                Kind::CondBr(_, t0, _, f0, _) => {
                    out.push(*t0);
                    out.push(*f0);
                }
                _ => {}
            }
        }
        out
    }

    /// Predecessor lists, computed from terminators.
    ///
    /// Targets that are out of range are skipped rather than indexed: a
    /// verifier must be able to inspect malformed IR without panicking, and
    /// the dominator computation runs before the branch-target check.
    pub fn predecessors(&self) -> Vec<Vec<BlockRef>> {
        let mut preds = vec![Vec::new(); self.blocks.len()];
        for b in 0..self.blocks.len() {
            for s in self.successors(b) {
                if s < preds.len() {
                    preds[s].push(b);
                }
            }
        }
        preds
    }

    /// Looks a function up by name inside a module.
    pub fn find(module: &Module, name: &str) -> Option<FuncRef> {
        module.functions.iter().position(|f| f.name == name)
    }
}

/// A whole compilation unit.
#[derive(Clone, Debug, Default)]
pub struct Module {
    /// Origin of the module (a file name or `<string>`), used in diagnostics.
    pub source: String,
    /// Functions in declaration order.
    pub functions: Vec<Function>,
}

impl Module {
    /// Looks a function up by name.
    pub fn find(&self, name: &str) -> Option<FuncRef> {
        self.functions.iter().position(|f| f.name == name)
    }
}

/// Applies `f` to every value operand of `kind`.
pub(crate) fn for_each_value<F: FnMut(Value)>(kind: &Kind, mut f: F) {
    use Kind::*;
    match kind {
        Add(a, b) | Sub(a, b) | Mul(a, b) | SDiv(a, b) | SRem(a, b) => {
            f(*a);
            f(*b);
        }
        ICmp(_, a, b) => {
            f(*a);
            f(*b);
        }
        CondBr(c, _, ta, _, fa) => {
            f(*c);
            for v in ta {
                f(*v)
            }
            for v in fa {
                f(*v)
            }
        }
        Call(_, args) | Br(_, args) => {
            for v in args {
                f(*v)
            }
        }
        Ret(v) => f(*v),
    }
}

/// Applies `f` to every value operand of `inst`, in place.
pub(crate) fn map_inst_values<F: Fn(Value) -> Value>(inst: &mut Inst, f: F) {
    let g = &f;
    match &mut inst.kind {
        Kind::Add(a, b) | Kind::Sub(a, b) | Kind::Mul(a, b) | Kind::SDiv(a, b)
        | Kind::SRem(a, b) | Kind::ICmp(_, a, b) => {
            *a = g(*a);
            *b = g(*b);
        }
        Kind::CondBr(c, _, ta, _, fa) => {
            *c = g(*c);
            for v in ta.iter_mut() {
                *v = g(*v)
            }
            for v in fa.iter_mut() {
                *v = g(*v)
            }
        }
        Kind::Call(_, args) | Kind::Br(_, args) => {
            for v in args.iter_mut() {
                *v = g(*v)
            }
        }
        Kind::Ret(v) => *v = g(*v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_display_is_stable_and_unambiguous() {
        assert_eq!(Value::Constant(42).to_string(), "42");
        assert_eq!(Value::Constant(-1).to_string(), "-1");
        assert_eq!(Value::Argument(0).to_string(), "%v0");
        assert_eq!(Value::BlockArg(7).to_string(), "%v7");
        assert_eq!(Value::InstResult(3).to_string(), "%v3");
    }

    #[test]
    fn constants_and_named_values_are_distinguished() {
        assert!(Value::Constant(1).is_constant());
        assert!(!Value::Argument(1).is_constant());
        assert_eq!(Value::Constant(1).as_constant(), Some(1));
        assert_eq!(Value::Argument(1).as_constant(), None);
        assert_eq!(Value::InstResult(5).id(), Some(5));
        assert_eq!(Value::Constant(5).id(), None);
    }

    #[test]
    fn predicate_mnemonics_match_llvm_style() {
        assert_eq!(Pred::Slt.mnemonic(), "slt");
        assert_eq!(Pred::Ne.mnemonic(), "ne");
        assert_eq!(Pred::Eq.eval(3, 3), 1);
        assert_eq!(Pred::Eq.eval(3, 4), 0);
        assert_eq!(Pred::Sle.eval(3, 3), 1);
        // Comparisons yield 0 or 1, never arbitrary booleans.
        assert_eq!(Pred::Ne.eval(3, 3), 0);
    }

    #[test]
    fn value_ids_are_allocated_from_the_parameter_count() {
        let f = Function::new("t", vec!["a".into(), "b".into()]);
        assert_eq!(f.next_value, 2, "params occupy ids 0 and 1");
        let mut f = f;
        assert_eq!(f.alloc_value(), 2);
        assert_eq!(f.alloc_value(), 3);
        assert_eq!(f.next_value, 4);
    }

    #[test]
    fn push_inst_numbers_only_value_producing_opcodes() {
        let mut f = Function::new("t", vec![]);
        f.blocks.push(Block::new("entry"));
        let r = f.push_inst(0, Kind::Add(Value::Argument(0), Value::Constant(1)));
        assert_eq!(r, Some(Value::InstResult(0)));
        let r = f.push_inst(0, Kind::Ret(Value::InstResult(0)));
        assert_eq!(r, None, "a terminator defines no value");
    }

    #[test]
    fn use_counts_sees_operands_across_blocks() {
        let mut f = Function::new("t", vec!["x".into()]);
        f.blocks.push(Block::new("entry"));
        f.blocks.push(Block::new("other"));
        let r = f.push_inst(0, Kind::Add(Value::Argument(0), Value::Argument(0)));
        let id = r.expect("add defines a value").id().expect("named");
        // Used in a different block by a `ret`, and again as a branch argument.
        f.push_inst(1, Kind::Ret(Value::InstResult(id)));
        f.push_inst(1, Kind::Br(0, vec![Value::InstResult(id)]));
        let counts = f.use_counts();
        assert_eq!(counts.get(&id).copied(), Some(2));
        assert_eq!(counts.values().sum::<usize>(), 2);
    }

    #[test]
    fn predecessors_and_successors_skip_terminatorless_blocks() {
        let mut f = Function::new("t", vec!["x".into()]);
        for b in ["entry", "a", "b"] {
            f.blocks.push(Block::new(b));
        }
        f.push_inst(0, Kind::CondBr(Value::Argument(0), 1, vec![], 2, vec![]));
        // `a` has no terminator, so it has no successors.
        f.push_inst(2, Kind::Ret(Value::Argument(0)));
        assert_eq!(f.successors(0), vec![1, 2]);
        assert!(f.successors(1).is_empty());
        assert!(f.successors(2).is_empty());
        let preds = f.predecessors();
        assert_eq!(preds[1], vec![0]);
        assert_eq!(preds[2], vec![0]);
    }

    #[test]
    fn replace_value_rewrites_every_operand_including_branch_args() {
        let mut f = Function::new("t", vec![]);
        f.blocks.push(Block::new("entry"));
        f.blocks.push(Block::new("merge"));
        // A value used as an arithmetic operand, a branch argument, and a
        // return operand.
        let r = f.push_inst(0, Kind::Add(Value::Constant(0), Value::Constant(0)));
        let id = r.expect("add defines a value").id().expect("named value");
        f.push_inst(0, Kind::Br(1, vec![Value::InstResult(id)]));
        f.push_inst(1, Kind::Ret(Value::InstResult(id)));

        f.replace_value(id, Value::Constant(9));

        match &f.blocks[1].insts[0].kind {
            Kind::Ret(v) => assert_eq!(*v, Value::Constant(9), "the `ret` operand"),
            other => panic!("expected a ret, got {other:?}"),
        }
        match &f.blocks[0].insts[1].kind {
            Kind::Br(_, args) => assert_eq!(args, &[Value::Constant(9)]),
            other => panic!("expected a br, got {other:?}"),
        }
    }

    #[test]
    fn block_arg_sites_and_def_sites_locate_a_definition() {
        let mut f = Function::new("t", vec![]);
        f.blocks.push(Block::new("entry"));
        f.blocks.push(Block::new("merge"));
        let arg_id = f.alloc_value();
        f.blocks[1].args.push(arg_id);
        let r = f.push_inst(0, Kind::Add(Value::Constant(1), Value::Constant(2)));
        let id = r.expect("add defines a value").id().expect("named value");
        assert_eq!(f.block_arg_sites()[&arg_id], 1);
        assert_eq!(f.def_sites()[&id], (0, 0));
    }
}
