//! # codegen — AST to in-memory SSA IR
//!
//! Two properties define this builder:
//!
//! 1. **Direct SSA construction.** There is no alloca/mem2reg stage. Every
//!    expression evaluates to a [`Value`] handle and variable bindings are
//!    tracked in a scope stack that maps names to `Value`s. That is sound
//!    because the language is single assignment.
//! 2. **Block arguments instead of PHI.** When control flow merges (an `if`, or
//!    the exit of a `for`) the value is *passed along the branch* to a block
//!    that declares it as an argument. Because the branch site always has the
//!    value in scope, no phi placement/rename pass is needed at all.
//!
//! The cost of those choices is that merges require the builder to create fresh
//! blocks eagerly; the benefit is that the IR is SSA the moment it is built.

use crate::ast::{BinOp, Expr, TopLevel};
use crate::ir::{Block, Function, Kind, Module, Pred, Value};
use std::collections::HashMap;
use std::fmt;

/// Lowering failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodegenError {
    /// Two top-level items declare the same symbol.
    DuplicateFunction(String),
    /// Reference to a name that is neither bound nor a function.
    UnknownVariable(String),
    /// Call to an undeclared function.
    UnknownFunction(String),
    /// Call with the wrong number of arguments.
    ArityMismatch {
        name: String,
        expected: usize,
        got: usize,
    },
    /// `var x` without an initializer.
    VarWithoutInitializer(String),
}

impl fmt::Display for CodegenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodegenError::DuplicateFunction(n) => write!(f, "duplicate definition of `{n}`"),
            CodegenError::UnknownVariable(n) => write!(f, "unknown variable `{n}`"),
            CodegenError::UnknownFunction(n) => write!(f, "unknown function `{n}`"),
            CodegenError::ArityMismatch { name, expected, got } => write!(
                f,
                "function `{name}` expects {expected} argument(s), got {got}"
            ),
            CodegenError::VarWithoutInitializer(n) => {
                write!(f, "`var {n}` requires an initializer")
            }
        }
    }
}

impl std::error::Error for CodegenError {}

/// Lowers a parsed program into a [`Module`].
pub struct Codegen {
    module: Module,
    /// Name -> lexical value bindings; the innermost scope is at the back.
    scopes: Vec<HashMap<String, Value>>,
    cur_func: usize,
    cur_block: usize,
    /// Counter for synthesised block labels.
    tmp: usize,
}

impl Codegen {
    /// Starts a fresh, empty module.
    pub fn new(source: &str) -> Self {
        Codegen {
            module: Module {
                source: source.to_string(),
                functions: Vec::new(),
            },
            scopes: vec![HashMap::new()],
            cur_func: 0,
            cur_block: 0,
            tmp: 0,
        }
    }

    fn func(&self) -> &Function {
        &self.module.functions[self.cur_func]
    }

    fn func_mut(&mut self) -> &mut Function {
        &mut self.module.functions[self.cur_func]
    }

    /// Appends `kind` to the current block and returns the value it defines.
    fn emit(&mut self, kind: Kind) -> Option<Value> {
        self.func_mut().push_inst(self.cur_block, kind)
    }

    /// Appends an opcode that always defines a value, and returns that value.
    fn emit_valued(&mut self, kind: Kind) -> Value {
        self.emit(kind).expect("opcode defines a value")
    }

    fn new_block(&mut self, label: &str) -> usize {
        let name = if self.tmp == 0 {
            label.to_string()
        } else {
            format!("{label}{}", self.tmp)
        };
        self.tmp += 1;
        let idx = self.func_mut().blocks.len();
        self.func_mut().blocks.push(Block::new(&name));
        idx
    }

    fn use_block(&mut self, b: usize) {
        self.cur_block = b;
    }

    fn declare_block_arg(&mut self, block: usize) -> Value {
        let id = self.func_mut().alloc_value();
        self.func_mut().blocks[block].args.push(id);
        Value::BlockArg(id)
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop().expect("scope stack underflow");
    }

    fn bind(&mut self, name: &str, v: Value) {
        self.scopes
            .last_mut()
            .expect("no current scope")
            .insert(name.to_string(), v);
    }

    fn lookup(&self, name: &str) -> Option<Value> {
        self.scopes.iter().rev().find_map(|s| s.get(name).copied())
    }

    // ---- entry points ----------------------------------------------------

    /// Lowers a whole program.
    pub fn run(&mut self, tops: &[TopLevel]) -> Result<Module, CodegenError> {
        // Pass 1: every prototype becomes a symbol, including externs, so the
        // body pass can resolve calls in any order (LLVM would emit
        // `declare`s here instead of reserving slots).
        let mut bodies: Vec<(usize, &Expr)> = Vec::new();
        for (i, t) in tops.iter().enumerate() {
            match t {
                TopLevel::Def { proto, body } => {
                    if self.module.find(&proto.name).is_some() {
                        return Err(CodegenError::DuplicateFunction(proto.name.clone()));
                    }
                    let idx = self.module.functions.len();
                    self.module
                        .functions
                        .push(Function::new(&proto.name, proto.args.clone()));
                    bodies.push((idx, body));
                }
                TopLevel::Extern(proto) => {
                    if self.module.find(&proto.name).is_some() {
                        return Err(CodegenError::DuplicateFunction(proto.name.clone()));
                    }
                    self.module
                        .functions
                        .push(Function::new_extern(&proto.name, proto.args.clone()));
                }
                TopLevel::Expr(e) => {
                    let name = format!("__anon_expr_{i}");
                    let idx = self.module.functions.len();
                    self.module.functions.push(Function::new(&name, vec![]));
                    bodies.push((idx, e));
                }
            }
        }

        // Pass 2: lower each body.
        for (idx, expr) in bodies {
            self.cur_func = idx;
            self.scopes = vec![HashMap::new()];
            self.tmp = 0;
            let entry = self.func_mut().blocks.len();
            self.func_mut().blocks.push(Block::new("entry"));
            self.cur_block = entry;
            let v = self.expr(expr)?;
            let v = match v {
                Value::Constant(c) => {
                    // Materialise the constant so the body is never empty.
                    self.func_mut().alloc_value();
                    self.emit_valued(Kind::Add(Value::Constant(c), Value::Constant(0)))
                }
                other => other,
            };
            self.emit(Kind::Ret(v));
        }

        Ok(std::mem::take(&mut self.module))
    }

    // ---- expressions -----------------------------------------------------

    /// Lowers `e` in the current block, returning its value.
    pub fn expr(&mut self, e: &Expr) -> Result<Value, CodegenError> {
        match e {
            Expr::Number(n) => Ok(Value::Constant(*n)),
            Expr::Variable(name) => self
                .lookup(name)
                .ok_or_else(|| CodegenError::UnknownVariable(name.clone())),
            Expr::Binary(op, l, r) => self.binary(*op, l, r),
            Expr::Call(name, args) => self.call(name, args),
            Expr::If(c, t, f) => self.if_expr(c, t, f),
            Expr::For {
                var,
                start,
                end,
                step,
                body,
            } => self.for_expr(var, start, end, step.as_deref(), body),
            Expr::Var { vars, body } => self.var_expr(vars, body),
        }
    }

    fn binary(&mut self, op: BinOp, l: &Expr, r: &Expr) -> Result<Value, CodegenError> {
        // `l` must be evaluated before `r`.
        let lv = self.expr(l)?;
        let rv = self.expr(r)?;
        let kind = match op {
            BinOp::Add => Kind::Add(lv, rv),
            BinOp::Sub => Kind::Sub(lv, rv),
            BinOp::Mul => Kind::Mul(lv, rv),
            BinOp::Div => Kind::SDiv(lv, rv),
            BinOp::Lt => return Ok(self.emit_valued(Kind::ICmp(Pred::Slt, lv, rv))),
        };
        Ok(self.emit_valued(kind))
    }

    fn call(&mut self, name: &str, args: &[Expr]) -> Result<Value, CodegenError> {
        let fref = self
            .module
            .find(name)
            .ok_or_else(|| CodegenError::UnknownFunction(name.to_string()))?;
        let expected = self.module.functions[fref].params.len();
        if expected != args.len() {
            return Err(CodegenError::ArityMismatch {
                name: name.to_string(),
                expected,
                got: args.len(),
            });
        }
        let mut ops = Vec::with_capacity(args.len());
        for a in args {
            ops.push(self.expr(a)?);
        }
        Ok(self.emit_valued(Kind::Call(fref, ops)))
    }

    fn if_expr(&mut self, c: &Expr, t: &Expr, f: &Expr) -> Result<Value, CodegenError> {
        let cond = self.expr(c)?;
        // A non-zero condition means true, exactly like the AST evaluator and
        // exactly like Kaleidoscope's `!= 0.0` test.
        let nz = self.emit_valued(Kind::ICmp(Pred::Ne, cond, Value::Constant(0)));

        let then_b = self.new_block("then");
        let else_b = self.new_block("else");
        let merge_b = self.new_block("ifcont");
        let merge_val = self.declare_block_arg(merge_b);

        self.emit(Kind::CondBr(nz, then_b, vec![], else_b, vec![]));

        self.use_block(then_b);
        let tv = self.expr(t)?;
        self.emit(Kind::Br(merge_b, vec![tv]));

        self.use_block(else_b);
        let ev = self.expr(f)?;
        self.emit(Kind::Br(merge_b, vec![ev]));

        self.use_block(merge_b);
        Ok(merge_val)
    }

    #[allow(clippy::too_many_arguments)]
    fn for_expr(
        &mut self,
        var: &str,
        start: &Expr,
        end: &Expr,
        step: Option<&Expr>,
        body: &Expr,
    ) -> Result<Value, CodegenError> {
        // Bounds must be evaluated once, before the loop.
        let start_v = self.expr(start)?;
        let end_v = self.expr(end)?;
        let step_v = match step {
            Some(s) => self.expr(s)?,
            None => Value::Constant(1),
        };

        let loop_b = self.new_block("loop");
        let after_b = self.new_block("after");
        let iv = self.declare_block_arg(loop_b);
        let result = self.declare_block_arg(after_b);

        let enters = self.emit_valued(Kind::ICmp(Pred::Slt, start_v, end_v));
        // Zero iterations when start >= end: jump straight to the exit with 0.
        self.emit(Kind::CondBr(
            enters,
            loop_b,
            vec![start_v],
            after_b,
            vec![Value::Constant(0)],
        ));

        self.use_block(loop_b);
        self.push_scope();
        self.bind(var, iv);
        let body_v = self.expr(body)?;
        self.pop_scope();

        let next = self.emit_valued(Kind::Add(iv, step_v));
        let again = self.emit_valued(Kind::ICmp(Pred::Slt, next, end_v));
        self.emit(Kind::CondBr(
            again,
            loop_b,
            vec![next],
            after_b,
            vec![body_v],
        ));

        self.use_block(after_b);
        Ok(result)
    }

    fn var_expr(
        &mut self,
        vars: &[(String, Expr)],
        body: &Expr,
    ) -> Result<Value, CodegenError> {
        self.push_scope();
        for (name, init) in vars {
            // Each initializer sees the bindings introduced before it.
            let v = self.expr(init)?;
            self.bind(name, v);
        }
        let r = self.expr(body)?;
        self.pop_scope();
        Ok(r)
    }

    /// Consumes the codegen and returns the finished module.
    pub fn finish(self) -> Module {
        self.module
    }
}

/// Convenience: `kal` source string to IR module.
pub fn codegen(source: &str, tops: &[TopLevel]) -> Result<Module, CodegenError> {
    let mut cg = Codegen::new(source);
    cg.run(tops)?;
    Ok(cg.finish())
}
