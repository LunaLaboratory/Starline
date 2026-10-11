//! `cranemin` — a tiny, self-contained x86-64 code generator.
//!
//! The pipeline is:
//!
//! ```text
//! source text ─▶ lexer ─▶ parser ─▶ ast
//! ast ─▶ ssa::build ─▶ ir::Function      (block params, no PHI)
//! ir  ─▶ isel::select ─▶ isel::VInst     (two-address, virtual regs)
//! VInst ─▶ regalloc::allocate ─▶ MInst    (linear scan, spill to %rbp slots)
//! MInst ─▶ peephole::optimize
//! MInst ─▶ emit::emit_program ─▶ GNU as text (AT&T)
//! ```
//!
//! Each stage is independently testable and each takes exactly the output of
//! the previous one, which is the only "architecture" this crate claims.
//!
//! ```
//! use cranemin::{compile_to_asm, Options};
//! let asm = compile_to_asm("function fib(n){ if (n < 2) { return n; } return fib(n-1) + fib(n-2); }", &Options::default()).unwrap();
//! assert!(asm.contains("call fib"));
//! ```

pub mod ast;
pub mod emit;
pub mod ir;
pub mod isel;
pub mod lexer;
pub mod parser;
pub mod peephole;
pub mod regalloc;
pub mod ssa;

pub use regalloc::MInst;
use std::fmt;

/// Compilation switches.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Run the peephole pass (on by default).
    pub peephole: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { peephole: true }
    }
}

/// Everything one compilation stage produced, kept so tests can inspect the
/// intermediate forms instead of only the final text.
#[derive(Clone, Debug)]
pub struct Compilation {
    pub func: ir::Function,
    /// IR text, exactly what `Display` produces for `func`.
    pub ir_text: String,
    pub vcode: Vec<isel::VInst>,
    pub code: Vec<MInst>,
    pub asm: String,
    pub spills: u32,
    pub frame_slots: u32,
}

/// Compilation failure. Distinguishes the front end from the back end so a
/// bad program never looks like a backend bug.
#[derive(Debug)]
pub enum Error {
    Parse(lexer::Error),
    Ssa(String),
    Isel(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Parse(e) => write!(f, "{}", e),
            Error::Ssa(m) => write!(f, "ssa error: {}", m),
            Error::Isel(m) => write!(f, "isel error: {}", m),
        }
    }
}

impl std::error::Error for Error {}

impl From<lexer::Error> for Error {
    fn from(e: lexer::Error) -> Self {
        Error::Parse(e)
    }
}

/// Compile toy-language source text.
pub fn compile_source(src: &str, opts: &Options) -> Result<Vec<Compilation>, Error> {
    let prog = parser::parse_program(src)?;
    prog.functions
        .iter()
        .map(|f| compile_ast_function(f, opts))
        .collect()
}

/// Compile functions written directly in the IR text form.
pub fn compile_ir_text(text: &str, opts: &Options) -> Result<Vec<Compilation>, Error> {
    let funcs = ir::parse_program(text)?;
    funcs.iter().map(|f| finish(f.clone(), opts)).collect()
}

/// Compile an already-parsed AST function.
pub fn compile_ast_function(f: &ast::Function, opts: &Options) -> Result<Compilation, Error> {
    let ssa = ssa::build(f).map_err(|e| Error::Ssa(e.to_string()))?;
    ssa.validate().map_err(Error::Ssa)?;
    finish(ssa, opts)
}

/// Back half of the pipeline, starting from SSA.
pub fn finish(func: ir::Function, opts: &Options) -> Result<Compilation, Error> {
    let vcode = isel::select(&func).map_err(Error::Isel)?;
    let alloc = regalloc::allocate(&vcode);
    let code = if opts.peephole {
        peephole::optimize(&alloc.code)
    } else {
        alloc.code.clone()
    };
    let ir_text = func.to_string();
    Ok(Compilation {
        func,
        ir_text,
        vcode,
        asm: String::new(),
        spills: alloc.spills,
        frame_slots: alloc.n_slots,
        code,
    })
}

/// Convenience: compile source text and return the assembly text.
pub fn compile_to_asm(src: &str, opts: &Options) -> Result<String, Error> {
    let comps = compile_source(src, opts)?;
    Ok(asm_for(&comps))
}

/// Assemble text for a list of compiled functions plus a `_start` for
/// `main` (so the result is directly runnable with `ld`).
pub fn asm_for(comps: &[Compilation]) -> String {
    let refs: Vec<(&ir::Function, &[MInst])> = comps
        .iter()
        .map(|c| (&c.func, c.code.as_slice()))
        .collect();
    let mut s = emit::emit_program(&refs);
    if comps.iter().any(|c| c.func.name == "main") {
        s.push_str(&emit::start_stub("main"));
    }
    s
}
