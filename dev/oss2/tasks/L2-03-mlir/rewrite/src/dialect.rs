//! Dialect abstraction and registry.
//!
//! A dialect owns a namespace of operations (`toycalc.add` belongs to the
//! `toycalc` dialect, `builtin.module` to `builtin`) and may provide:
//!
//! * custom text printing (falling back to the generic assembly form),
//! * custom parsing (falling back to the generic assembly form),
//! * op-specific verification,
//! * the set of terminator ops (for SSACFG regions),
//! * the set of ops isolated from above (regions that cannot capture values
//!   from enclosing scopes).

use crate::parse::{ParseCtx, Parser};
use crate::print::AsmState;
use crate::ir::{OpId, Operation, Ir};
use std::collections::HashMap;

pub mod builtin;

/// A dialect: a namespace of ops plus optional hooks.
pub trait Dialect {
    fn name(&self) -> &str;

    /// Does this dialect own the (full, dotted) op name?
    fn owns(&self, op_name: &str) -> bool {
        op_name == self.name()
            || op_name
                .strip_prefix(self.name())
                .map(|rest| rest.starts_with('.'))
                .unwrap_or(false)
    }

    /// Custom printer. `None` (the default) means "use the generic form".
    ///
    /// A custom printer prints the complete op including any regions and is
    /// expected to *not* append the trailing newline. `level` is the indent
    /// level of the op itself (regions inside print their content at
    /// `level + 1`). Nested ops can be printed through
    /// [`crate::print::print_op`] with `registry`.
    fn print_op(
        &self,
        _op: &Operation,
        _ir: &Ir,
        _registry: &DialectRegistry,
        _st: &mut AsmState,
        _level: usize,
        _out: &mut String,
    ) -> Option<Result<(), String>> {
        None
    }

    /// Custom parser for the op *body* (everything after the op name; the
    /// result-name prefix has already been consumed). Returns the new op id,
    /// or `None` to fall back to the generic form.
    fn parse_op(
        &self,
        _name: &str,
        _p: &mut Parser,
        _ctx: &mut ParseCtx,
    ) -> Option<Result<OpId, String>> {
        None
    }

    /// Op-semantic checks beyond generic structural ones.
    fn verify_op(&self, _ir: &Ir, _op: OpId) -> Vec<String> {
        Vec::new()
    }

    /// Terminator op names (last op of a block in an SSACFG region).
    fn terminator_ops(&self) -> &'static [&'static str] {
        &[]
    }

    /// Ops whose regions cannot capture values from enclosing scopes
    /// (MLIR's `IsolatedFromAbove`).
    fn isolated_from_above_ops(&self) -> &'static [&'static str] {
        &[]
    }
}

/// Registry mapping dialect namespaces to dialect implementations.
pub struct DialectRegistry {
    dialects: HashMap<String, Box<dyn Dialect>>,
}

impl Default for DialectRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl DialectRegistry {
    pub fn new() -> Self {
        DialectRegistry {
            dialects: HashMap::new(),
        }
    }

    /// A registry pre-loaded with `builtin` and `toycalc`.
    pub fn with_defaults() -> Self {
        let mut r = Self::new();
        r.register(Box::new(builtin::BuiltinDialect));
        r.register(Box::new(crate::toycalc::ToycalcDialect::new()));
        r
    }

    pub fn register(&mut self, dialect: Box<dyn Dialect>) {
        self.dialects.insert(dialect.name().to_string(), dialect);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Dialect> {
        self.dialects.get(name).map(|b| b.as_ref())
    }

    /// Look up the dialect owning a full op name (`toycalc.add` -> `toycalc`).
    pub fn dialect_for_op(&self, op_name: &str) -> Option<&dyn Dialect> {
        let prefix = op_name.split('.').next().unwrap_or(op_name);
        self.get(prefix)
    }
}

pub use crate::dialect::builtin::BuiltinDialect;
