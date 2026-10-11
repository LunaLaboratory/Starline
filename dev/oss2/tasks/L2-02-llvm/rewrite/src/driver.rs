//! # driver - one-call facade plus the CLI surface
//!
//! The pipeline is: source -> [`crate::parser`] -> [`crate::codegen`] ->
//! [`crate::verifier`] -> [`crate::passmgr`] -> [`crate::emit`] ->
//! [`crate::interp`]. Everything in this module is a thin composition of those
//! stages, kept separate so the CLI and the tests share one code path.

use crate::codegen::CodegenError;
use crate::ir::Module;
use crate::parser::ParseError;
use crate::passmgr::{PassManager, PipelineReport};
use std::fmt;

/// Compilation failure, with the stage that produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompileError {
    /// Lexing or parsing failed.
    Parse(ParseError),
    /// Lowering failed.
    Codegen(CodegenError),
    /// The verifier rejected freshly built IR (a bug in this crate).
    Verify(Vec<String>),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompileError::Parse(e) => write!(f, "{e}"),
            CompileError::Codegen(e) => write!(f, "{e}"),
            CompileError::Verify(e) => {
                write!(f, "IR failed verification: {}", e.join("; "))
            }
        }
    }
}

impl std::error::Error for CompileError {}

/// Source plus the IR it lowers to.
pub struct Compiled {
    /// The module, verified but not yet optimized.
    pub module: Module,
    /// The `PassManager` the caller should use, cloned from the standard one.
    pub pipeline: PassManager,
}

/// Compiles `src`, verifying the result.
pub fn compile(src: &str) -> Result<Module, CompileError> {
    let tops = crate::parser::parse(src).map_err(CompileError::Parse)?;
    let module = crate::codegen::codegen(src, &tops).map_err(CompileError::Codegen)?;
    crate::verifier::verify_module(&module).map_err(CompileError::Verify)?;
    Ok(module)
}

/// Compiles and optimizes `src`, returning the module and the pipeline report.
pub fn compile_optimized(src: &str) -> Result<(Module, PipelineReport), CompileError> {
    let mut module = compile(src)?;
    let pm = PassManager::standard();
    let report = pm.run_to_fixpoint(&mut module, 100);
    crate::verifier::verify_module(&module).map_err(CompileError::Verify)?;
    Ok((module, report))
}

/// The standard optimisation pipeline.
pub fn standard_pipeline() -> PassManager {
    PassManager::standard()
}

/// Renders the IR text of `src` after the standard pipeline runs.
pub fn emit_optimized(src: &str) -> Result<String, CompileError> {
    let (module, _) = compile_optimized(src)?;
    Ok(crate::emit::emit_module(&module))
}

/// `(plain, optimized)` IR text for `src`, for side-by-side comparison.
pub fn emit_pair(src: &str) -> Result<(String, String), CompileError> {
    let plain = compile(src)?;
    let plain_text = crate::emit::emit_module(&plain);
    let (optimized, _) = compile_optimized(src)?;
    Ok((plain_text, crate::emit::emit_module(&optimized)))
}
