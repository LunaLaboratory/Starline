//! mlirmini -- a clean-room, MLIR-inspired IR core.
//!
//! This crate is an **independent implementation** written from publicly
//! documented MLIR concepts (see DESIGN-NOTES.md). No LLVM/MLIR source code
//! was read, copied or translated for this work.
//!
//! # Scope (per task L2-03 facet W)
//!
//! * Generic IR core: [`Operation`], [`Region`], [`Block`] (with arguments),
//!   [`Value`] handles, [`Type`] and [`Attribute`].
//! * Dialect registry plus a toy dialect `toycalc` (const/add/mul/cmp/return/func).
//! * Text round-trip: generic assembly format (`"dial.op"(%a) {attrs} : (t) -> r`)
//!   plus dialect-specific custom syntax.
//! * Verifier with MLIR-style errors (op name + line number).
//! * Pattern-rewrite driver with simplified benefit semantics and fixpoint
//!   iteration, plus dead-op cleanup.
//!
//! # Non-goals
//!
//! TableGen/ODS, traits/interfaces, bufferization, LLVM lowering, Python
//! bindings, and full op compatibility with upstream MLIR.

pub mod dialect;
pub mod ir;
pub mod parse;
pub mod print;
pub mod rewrite;
pub mod toycalc;
pub mod verify;

pub use ir::{
    Attribute, Block, BlockId, Ir, MAX_REGION_DEPTH, OpId, Operation, Region, RegionId, RegionKind,
    ROOT_OP_NAME, Type, Value, ValueDef, ValueId, ValueInfo,
};
pub use dialect::DialectRegistry;
pub use verify::{verify, VerifyError};

/// Result type used across the crate: errors are plain ASCII strings so they
/// survive cp932 consoles and logs unscathed.
pub type MResult<T> = Result<T, String>;
