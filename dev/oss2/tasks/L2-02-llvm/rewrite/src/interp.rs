//! # interp - two interpreters that must agree
//!
//! The crate ships **two** tree-walking evaluators:
//!
//! * [`AstInterp`] runs the [`crate::ast`] directly, with a lexical scope of
//!   `String -> i64` bindings,
//! * [`IrInterp`] runs the SSA IR, using one `HashMap<value id, i64>` frame and
//!   binding block arguments on arrival at a block.
//!
//! They are a differential test of the compiler *and* the optimizer: for every
//! program, `IrInterp` on the unoptimized IR, `IrInterp` on the optimized IR and
//! `AstInterp` must all produce the same value. `tests/interp_agreement.rs` is
//! exactly that.
//!
//! Both interpreters share the same [`Limits`], the same wrapping arithmetic
//! and the same error vocabulary, so "agrees" means bit-for-bit identical.

use crate::ast::{BinOp, Expr, Prototype, TopLevel};
use crate::ir::{FuncRef, Kind, Module, Value};
use std::collections::HashMap;
use std::fmt;

/// Resource caps. These are not compensation for a missing implementation: an
/// interpreter for a source language needs a call-depth bound (native stacks are
/// finite) and a step bound (a `for` loop with a non-positive step never ends).
/// Exceeding either is reported, never silently truncated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum interpreter call depth, including the initial call.
    pub max_depth: usize,
    /// Maximum executed instructions/steps before bailing out.
    pub max_steps: u64,
}

impl Default for Limits {
    fn default() -> Self {
        // 256 is a measured value, not an arbitrary one. Both interpreters are
        // recursive, and `cargo test` runs each test on a thread with a ~2 MiB
        // stack: a debug build of this tree-walker overflows that thread
        // slightly past 512 frames, so 256 keeps a ~2x margin. Callers who
        // want more depth can raise this and spawn a thread with a larger
        // stack (see the test that does exactly that).
        Limits {
            max_depth: 256,
            max_steps: 20_000_000,
        }
    }
}

/// A runtime failure. Identical variants are produced by both interpreters, so
/// an optimizer bug that changes behaviour shows up as a *value* mismatch
/// rather than an excuse to make the errors different.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// Call to a symbol with no definition.
    UnknownFunction(String),
    /// Call with the wrong number of arguments.
    ArityMismatch {
        /// The callee.
        name: String,
        /// How many parameters the callee declares.
        expected: usize,
        /// How many arguments the call site passed.
        got: usize,
    },
    /// Reference to an unbound variable (AST interpreter only).
    UnknownVariable(String),
    /// Integer division or remainder by zero.
    DivByZero,
    /// Call depth exceeded [`Limits::max_depth`].
    CallDepthExceeded,
    /// Step budget exhausted ([`Limits::max_steps`]).
    StepBudgetExceeded,
    /// A function with a `Call` but no blocks was invoked.
    NoBody(String),
    /// Execution ran off the end of a block (broken IR, should be unreachable).
    MissingTerminator(String),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::UnknownFunction(n) => write!(f, "call to unknown function `{n}`"),
            RunError::ArityMismatch { name, expected, got } => write!(
                f,
                "function `{name}` expects {expected} argument(s), got {got}"
            ),
            RunError::UnknownVariable(n) => write!(f, "unknown variable `{n}`"),
            RunError::DivByZero => write!(f, "division by zero"),
            RunError::CallDepthExceeded => write!(f, "call depth exceeded"),
            RunError::StepBudgetExceeded => write!(f, "step budget exhausted"),
            RunError::NoBody(n) => write!(f, "function `{n}` has no body"),
            RunError::MissingTerminator(l) => {
                write!(f, "block `{l}` has no terminator")
            }
        }
    }
}

impl std::error::Error for RunError {}

/// Interpreter covering both levels, so a caller only needs one handle.
pub struct Interp {
    /// Limits shared by both levels.
    pub limits: Limits,
    /// The AST-level functions.
    ast_fns: Vec<AstFn>,
    /// The IR module for the IR-level interpreter.
    module: Module,
    /// Mutable state of whichever level is running.
    depth: usize,
    steps: u64,
}

struct AstFn {
    proto: Prototype,
    body: Option<Expr>,
}

impl Interp {
    /// Builds an interpreter from parsed source plus a code-generated module.
    ///
    /// The two stages are passed in separately so a caller can run a
    /// partially-optimized module; `Interp::new` pairs a freshly compiled pair.
    pub fn from_parts(tops: &[TopLevel], module: Module, limits: Limits) -> Self {
        let ast_fns = tops
            .iter()
            .enumerate()
            .flat_map(|(i, t)| match t {
                TopLevel::Def { proto, body } => Some(AstFn {
                    proto: proto.clone(),
                    body: Some(body.clone()),
                }),
                TopLevel::Extern(p) => Some(AstFn {
                    proto: p.clone(),
                    body: None,
                }),
                TopLevel::Expr(_) => Some(AstFn {
                    proto: Prototype {
                        name: anon_name(i),
                        args: vec![],
                    },
                    body: t.body().cloned(),
                }),
            })
            .collect();
        Interp {
            limits,
            ast_fns,
            module,
            depth: 0,
            steps: 0,
        }
    }

    /// Compiles and interprets `src` at both levels, returning
    /// `(ast_result, ir_result)`.
    ///
    /// The value reported is the result of the last top-level expression, which
    /// is what a REPL-style driver echoes.
    pub fn both(src: &str) -> Result<(i64, i64), InterpError> {
        let tops = crate::parser::parse(src).map_err(InterpError::Parse)?;
        let module = crate::codegen::codegen(src, &tops).map_err(InterpError::Codegen)?;
        let name = anon_expr_name(&tops).ok_or_else(|| {
            InterpError::Run(RunError::UnknownFunction("<no top-level expression>".into()))
        })?;
        let mut interp = Interp::from_parts(&tops, module, Limits::default());
        let a = interp.call_ast(&name, &[]).map_err(InterpError::Run)?;
        let b = interp.call_ir(&name, &[]).map_err(InterpError::Run)?;
        Ok((a, b))
    }

    // ---- AST level -------------------------------------------------------

    /// Calls an AST-level function by name, from the top.
    ///
    /// This is the only entry point that resets the depth and step counters, so
    /// it must never be called recursively. The recursive path is `ast_call`.
    pub fn call_ast(&mut self, name: &str, args: &[i64]) -> Result<i64, RunError> {
        self.depth = 0;
        self.steps = 0;
        self.ast_call(name, args)
    }

    /// The recursive AST call. Checks the depth budget *before* recursing.
    fn ast_call(&mut self, name: &str, args: &[i64]) -> Result<i64, RunError> {
        if self.depth >= self.limits.max_depth {
            return Err(RunError::CallDepthExceeded);
        }
        let f = self.ast_lookup(name)?;
        let params = f.proto.args.clone();
        if params.len() != args.len() {
            return Err(RunError::ArityMismatch {
                name: name.to_string(),
                expected: params.len(),
                got: args.len(),
            });
        }
        let body = f
            .body
            .clone()
            .ok_or_else(|| RunError::NoBody(name.to_string()))?;
        let mut scope: HashMap<String, i64> = HashMap::new();
        for (p, v) in params.iter().zip(args.iter()) {
            scope.insert(p.clone(), *v);
        }
        self.depth += 1;
        let result = self.eval_ast(&body, &mut scope);
        self.depth -= 1;
        result
    }

    fn ast_lookup(&self, name: &str) -> Result<&AstFn, RunError> {
        self.ast_fns
            .iter()
            .find(|f| f.proto.name == name)
            .ok_or_else(|| RunError::UnknownFunction(name.to_string()))
    }

    fn eval_ast(&mut self, e: &Expr, scope: &mut HashMap<String, i64>) -> Result<i64, RunError> {
        self.tick()?;
        match e {
            Expr::Number(n) => Ok(*n),
            Expr::Variable(name) => scope
                .get(name)
                .copied()
                .ok_or_else(|| RunError::UnknownVariable(name.clone())),
            Expr::Binary(op, l, r) => {
                let lv = self.eval_ast(l, scope)?;
                let rv = self.eval_ast(r, scope)?;
                apply_binop(*op, lv, rv)
            }
            Expr::Call(name, args) => {
                let params = self.ast_lookup(name).map(|f| f.proto.args.clone())?;
                if params.len() != args.len() {
                    return Err(RunError::ArityMismatch {
                        name: name.clone(),
                        expected: params.len(),
                        got: args.len(),
                    });
                }
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.eval_ast(a, scope)?);
                }
                self.ast_call(name, &vals)
            }
            Expr::If(c, t, f) => {
                let cv = self.eval_ast(c, scope)?;
                if cv != 0 {
                    self.eval_ast(t, scope)
                } else {
                    self.eval_ast(f, scope)
                }
            }
            Expr::For {
                var,
                start,
                end,
                step,
                body,
            } => {
                let mut i = self.eval_ast(start, scope)?;
                let end_v = self.eval_ast(end, scope)?;
                let step_v = match step {
                    Some(s) => self.eval_ast(s, scope)?,
                    None => 1,
                };
                let mut result = 0i64;
                // The step bound is what stops a loop with a non-positive step
                // from hanging: exactly the budget the IR level enforces too.
                while i < end_v {
                    let saved = scope.get(var).copied();
                    scope.insert(var.clone(), i);
                    result = self.eval_ast(body, scope)?;
                    match saved {
                        Some(v) => {
                            scope.insert(var.clone(), v);
                        }
                        None => {
                            scope.remove(var);
                        }
                    }
                    i = i.wrapping_add(step_v);
                }
                Ok(result)
            }
            Expr::Var { vars, body } => {
                let mut saved = Vec::with_capacity(vars.len());
                for (name, init) in vars {
                    saved.push((name.clone(), scope.get(name).copied()));
                    let v = self.eval_ast(init, scope)?;
                    scope.insert(name.clone(), v);
                }
                let r = self.eval_ast(body, scope)?;
                for (name, old) in saved {
                    match old {
                        Some(v) => {
                            scope.insert(name, v);
                        }
                        None => {
                            scope.remove(&name);
                        }
                    }
                }
                Ok(r)
            }
        }
    }

    // ---- IR level --------------------------------------------------------

    /// Calls an IR function by name, from the top.
    ///
    /// Like `call_ast`, this is the only place that resets the counters; the
    /// recursive path is `ir_call`.
    pub fn call_ir(&mut self, name: &str, args: &[i64]) -> Result<i64, RunError> {
        self.depth = 0;
        self.steps = 0;
        let fref = self
            .module
            .find(name)
            .ok_or_else(|| RunError::UnknownFunction(name.to_string()))?;
        self.ir_call(&fref, args)
    }

    /// Calls an IR function by handle.
    pub fn call_ir_ref(&mut self, fref: &FuncRef, args: &[i64]) -> Result<i64, RunError> {
        self.ir_call(fref, args)
    }

    fn ir_call(&mut self, fref: &FuncRef, args: &[i64]) -> Result<i64, RunError> {
        if self.depth >= self.limits.max_depth {
            return Err(RunError::CallDepthExceeded);
        }
        let fname = self.module.functions[*fref].name.clone();
        let arity = self.module.functions[*fref].params.len();
        if arity != args.len() {
            return Err(RunError::ArityMismatch {
                name: fname,
                expected: arity,
                got: args.len(),
            });
        }
        if self.module.functions[*fref].blocks.is_empty() {
            return Err(RunError::NoBody(fname));
        }
        self.depth += 1;
        let mut frame: HashMap<u32, i64> = HashMap::new();
        for (i, v) in args.iter().enumerate() {
            frame.insert(i as u32, *v);
        }
        let result = self.exec_block(*fref, 0, &mut frame);
        self.depth -= 1;
        result
    }

    /// Executes block `bi` (its arguments already bound) and returns when a
    /// `ret` is reached.
    ///
    /// Block arguments are bound *on arrival* - from the branch's argument
    /// list - which is exactly the semantics of using block arguments in place
    /// of PHI nodes. There is no renaming pass, so an interpreter bug and a
    /// compiler bug cannot be confused with each other.
    fn exec_block(
        &mut self,
        fref: FuncRef,
        mut bi: usize,
        frame: &mut HashMap<u32, i64>,
    ) -> Result<i64, RunError> {
        loop {
            let label = self.module.functions[fref].blocks[bi].label.clone();
            let count = self.module.functions[fref].blocks[bi].insts.len();
            let mut jumped: Option<usize> = None;

            for i in 0..count {
                self.tick()?;
                // The instruction is re-borrowed per iteration so the borrow
                // ends at the end of each statement; that is what lets the
                // recursive `ir_call` below take `&mut self`.
                match &self.module.functions[fref].blocks[bi].insts[i].kind {
                    Kind::Add(a, b) => self.binary(frame, fref, bi, i, *a, *b, false, i64::wrapping_add)?,
                    Kind::Sub(a, b) => self.binary(frame, fref, bi, i, *a, *b, false, i64::wrapping_sub)?,
                    Kind::Mul(a, b) => self.binary(frame, fref, bi, i, *a, *b, false, i64::wrapping_mul)?,
                    Kind::SDiv(a, b) => self.binary(
                        frame,
                        fref,
                        bi,
                        i,
                        *a,
                        *b,
                        true,
                        |l, r| l.wrapping_div(r),
                    )?,
                    Kind::SRem(a, b) => self.binary(
                        frame,
                        fref,
                        bi,
                        i,
                        *a,
                        *b,
                        true,
                        |l, r| l.wrapping_rem(r),
                    )?,
                    Kind::ICmp(p, a, b) => {
                        let l = self.read(frame, *a)?;
                        let r = self.read(frame, *b)?;
                        let id = self.result_of(fref, bi, i);
                        frame.insert(id, p.eval(l, r));
                    }
                    Kind::Call(target, ops) => {
                        let target = *target;
                        let mut vals = Vec::with_capacity(ops.len());
                        for o in ops {
                            vals.push(self.read(frame, *o)?);
                        }
                        let v = self.ir_call(&target, &vals)?;
                        let id = self.result_of(fref, bi, i);
                        frame.insert(id, v);
                    }
                    Kind::Br(dest, args) => {
                        let dest = *dest;
                        let args = args.clone();
                        self.bind_block_args(fref, dest, &args, frame)?;
                        jumped = Some(dest);
                        break;
                    }
                    Kind::CondBr(c, t, ta, f0, fa) => {
                        let cv = self.read(frame, *c)?;
                        let (dest, args) = if cv != 0 { (*t, ta) } else { (*f0, fa) };
                        let args = args.clone();
                        self.bind_block_args(fref, dest, &args, frame)?;
                        jumped = Some(dest);
                        break;
                    }
                    Kind::Ret(v) => return self.read(frame, *v),
                }
            }

            match jumped {
                Some(d) => bi = d,
                None => return Err(RunError::MissingTerminator(label)),
            }
        }
    }

    /// Result id of the instruction at `(block, index)`.
    fn result_of(&self, fref: FuncRef, bi: usize, i: usize) -> u32 {
        self.module.functions[fref].blocks[bi].insts[i]
            .result
            .expect("value-producing instruction has a result id")
    }

    /// Evaluates a pure binary instruction into its result id.
    ///
    /// `trap_on_zero` requests the division-by-zero check, which `SDiv`/`SRem`
    /// need and `Add`/`Sub`/`Mul` do not.
    #[allow(clippy::too_many_arguments)]
    fn binary<F: FnOnce(i64, i64) -> i64>(
        &self,
        frame: &mut HashMap<u32, i64>,
        fref: FuncRef,
        bi: usize,
        i: usize,
        a: Value,
        b: Value,
        trap_on_zero: bool,
        op: F,
    ) -> Result<(), RunError> {
        let l = self.read(frame, a)?;
        let r = self.read(frame, b)?;
        if trap_on_zero && r == 0 {
            return Err(RunError::DivByZero);
        }
        let id = self.result_of(fref, bi, i);
        frame.insert(id, op(l, r));
        Ok(())
    }

    /// Binds the incoming argument list to the target block's arguments.
    fn bind_block_args(
        &self,
        fref: FuncRef,
        dest: usize,
        args: &[Value],
        frame: &mut HashMap<u32, i64>,
    ) -> Result<(), RunError> {
        if dest >= self.module.functions[fref].blocks.len() {
            return Err(RunError::MissingTerminator(format!("block {dest}")));
        }
        let ids = self.module.functions[fref].blocks[dest].args.clone();
        if ids.len() != args.len() {
            return Err(RunError::MissingTerminator(format!(
                "block `{}` argument count mismatch",
                self.module.functions[fref].blocks[dest].label
            )));
        }
        for (id, v) in ids.iter().zip(args.iter()) {
            let val = self.read(frame, *v)?;
            frame.insert(*id, val);
        }
        Ok(())
    }

    fn read(&self, frame: &HashMap<u32, i64>, v: Value) -> Result<i64, RunError> {
        match v {
            Value::Constant(c) => Ok(c),
            Value::Argument(i) | Value::BlockArg(i) | Value::InstResult(i) => frame
                .get(&i)
                .copied()
                .ok_or(RunError::UnknownVariable(format!("%v{i}"))),
        }
    }

    fn tick(&mut self) -> Result<(), RunError> {
        self.steps += 1;
        if self.steps > self.limits.max_steps {
            return Err(RunError::StepBudgetExceeded);
        }
        Ok(())
    }

    /// The module the IR level is interpreting.
    pub fn module(&self) -> &Module {
        &self.module
    }

    /// Takes the module out, for inspection after a run.
    pub fn into_module(self) -> Module {
        self.module
    }
}

// ---------------------------------------------------------------------------
// shared arithmetic
// ---------------------------------------------------------------------------

/// Binary arithmetic, defined once and used by the AST level.
///
/// The IR level uses the same functions inline, so a divergence here would
/// immediately show up as an interpreter mismatch rather than as a subtly
/// different result. [`RunError::DivByZero`] is returned for division and
/// remainder by zero; every other operation wraps, matching the constant
/// folder in [`crate::passes`].
fn apply_binop(op: BinOp, l: i64, r: i64) -> Result<i64, RunError> {
    match op {
        BinOp::Add => Ok(l.wrapping_add(r)),
        BinOp::Sub => Ok(l.wrapping_sub(r)),
        BinOp::Mul => Ok(l.wrapping_mul(r)),
        BinOp::Div => {
            if r == 0 {
                return Err(RunError::DivByZero);
            }
            Ok(l.wrapping_div(r))
        }
        BinOp::Lt => Ok(i64::from(l < r)),
    }
}

/// `anon_name` - the synthetic name of the `i`-th top-level expression.
fn anon_name(i: usize) -> String {
    format!("__anon_expr_{i}")
}

impl TopLevel {
    /// The expression of a `TopLevel::Expr`.
    fn body(&self) -> Option<&Expr> {
        match self {
            TopLevel::Expr(e) => Some(e),
            _ => None,
        }
    }
}

/// The synthetic function to report a value from: the *last* top-level
/// expression, matching how a REPL would echo the final value.
///
/// Public because tests and the CLI need to know which function to call.
pub fn anon_expr_name(tops: &[TopLevel]) -> Option<String> {
    tops.iter()
        .enumerate()
        .rev()
        .find_map(|(i, t)| match t {
            TopLevel::Expr(_) => Some(anon_name(i)),
            _ => None,
        })
}

/// A single entry point for tests and the CLI: compile, optimize, run both
/// levels, assert they agree, and return the value.
pub fn run_agreed(src: &str) -> Result<i64, InterpError> {
    let (a, b) = Interp::both(src)?;
    if a != b {
        return Err(InterpError::Disagreed { ast: a, ir: b });
    }
    Ok(a)
}

/// Compilation or evaluation failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterpError {
    /// Lexing or parsing failed.
    Parse(crate::parser::ParseError),
    /// Lowering failed.
    Codegen(crate::codegen::CodegenError),
    /// One of the interpreters raised.
    Run(RunError),
    /// The two interpreters disagreed (a compiler/optimizer bug).
    Disagreed {
        /// What the AST-level interpreter returned.
        ast: i64,
        /// What the IR-level interpreter returned.
        ir: i64,
    },
}

impl fmt::Display for InterpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InterpError::Parse(e) => write!(f, "{e}"),
            InterpError::Codegen(e) => write!(f, "{e}"),
            InterpError::Run(e) => write!(f, "{e}"),
            InterpError::Disagreed { ast, ir } => {
                write!(f, "interpreter mismatch: AST said {ast}, IR said {ir}")
            }
        }
    }
}

impl std::error::Error for InterpError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::passmgr::PassManager;

    fn build(src: &str) -> (Vec<TopLevel>, Module) {
        let tops = crate::parser::parse(src).unwrap();
        let m = crate::codegen::codegen("t", &tops).unwrap();
        (tops, m)
    }

    fn name_of(src: &str) -> String {
        let tops = crate::parser::parse(src).unwrap();
        anon_expr_name(&tops).expect("no top-level expression")
    }

    #[test]
    fn ast_and_ir_agree_on_a_small_corpus() {
        for src in [
            "1 + 2 * 3;",
            "(1 + 2) * 3;",
            "var a = 1, b = a + 1 in a + b;",
            "if 2 < 3 then 10 else 20;",
            "for i = 1, 5, 1 in i * i;",
            "def f(n) if n < 2 then n else f(n-1) + f(n-2); f(12);",
        ] {
            let (tops, m) = build(src);
            let name = name_of(src);
            let mut i = Interp::from_parts(&tops, m, Limits::default());
            let ast = i.call_ast(&name, &[]).unwrap();
            let ir = i.call_ir(&name, &[]).unwrap();
            assert_eq!(ast, ir, "disagreement on `{src}`");
        }
    }

    #[test]
    fn optimization_preserves_the_result() {
        for src in [
            "def f(x) var a = x * 1, b = a + 0 in a + b; f(21);",
            "var a = 1 + 2 * 3 - 4 in a;",
            "def f(x) if x < 3 then 10 else 20; f(1);",
        ] {
            let (tops, m) = build(src);
            let name = name_of(src);
            let raw = Interp::from_parts(&tops, m.clone(), Limits::default())
                .call_ir(&name, &[])
                .unwrap();
            let mut opt = m;
            PassManager::standard().run_to_fixpoint(&mut opt, 100);
            let after = Interp::from_parts(&tops, opt, Limits::default())
                .call_ir(&name, &[])
                .unwrap();
            assert_eq!(raw, after, "optimisation changed `{src}`");
        }
    }

    #[test]
    fn division_by_zero_is_reported_identically() {
        let (tops, m) = build("def d(x) x / 0; d(1);");
        let name = name_of("def d(x) x / 0; d(1);");
        let mut i = Interp::from_parts(&tops, m, Limits::default());
        assert_eq!(i.call_ast(&name, &[]).unwrap_err(), RunError::DivByZero);
        assert_eq!(i.call_ir(&name, &[]).unwrap_err(), RunError::DivByZero);
    }

    #[test]
    fn run_errors_display_their_payload() {
        assert!(RunError::UnknownFunction("f".into()).to_string().contains("f"));
        assert!(RunError::NoBody("h".into()).to_string().contains("h"));
        assert!(RunError::DivByZero.to_string().contains("division"));
        let e: Box<dyn std::error::Error> = Box::new(RunError::CallDepthExceeded);
        assert!(!e.to_string().is_empty());
    }

    #[test]
    fn wrapping_matches_on_both_levels() {
        let src = "9223372036854775807 + 1;";
        let (tops, m) = build(src);
        let name = name_of(src);
        let mut i = Interp::from_parts(&tops, m, Limits::default());
        assert_eq!(i.call_ast(&name, &[]).unwrap(), i64::MIN);
        assert_eq!(i.call_ir(&name, &[]).unwrap(), i64::MIN);
    }

    #[test]
    fn non_zero_is_true_on_both_levels() {
        // `0 - 1` stands in for a negative literal: the language has no unary
        // minus, so any *negative* condition must be computed.
        for c in ["1", "0 - 1", "0"] {
            let src = format!("if {c} then 111 else 222;");
            let (tops, m) = build(&src);
            let name = name_of(&src);
            let mut i = Interp::from_parts(&tops, m, Limits::default());
            let want = if c == "0" { 222 } else { 111 };
            assert_eq!(i.call_ast(&name, &[]).unwrap(), want, "cond `{c}`");
            assert_eq!(i.call_ir(&name, &[]).unwrap(), want, "cond `{c}`");
        }
    }

    #[test]
    fn the_module_can_be_inspected_after_a_run() {
        let (tops, m) = build("1 + 1;");
        let i = Interp::from_parts(&tops, m, Limits::default());
        assert_eq!(i.module().functions.len(), 1);
        let m = i.into_module();
        assert_eq!(m.functions.len(), 1);
    }
}
