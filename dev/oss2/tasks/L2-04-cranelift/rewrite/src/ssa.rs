//! AST → SSA construction.
//!
//! The whole lowering is a structured walk of the AST that keeps a *scope
//! stack* mapping source names to SSA values. Wherever two control-flow paths
//! meet (`if` / `while`) the meeting point is a block with **parameters**; the
//! values that must survive the join are turned into block arguments by the
//! predecessor edges. That is the "no PHI nodes" style of SSA that CLIF uses,
//! and it is why this crate never has to place a PHI.
//!
//! Two deliberate simplifications, both recorded in `SPEC.md`:
//!
//! * `&&` / `||` do **not** short-circuit; both sides are evaluated (this also
//!   keeps expression evaluation free of jumps);
//! * a `let` inside a branch is a fresh binding that dies at the end of the
//!   branch, so only names bound *before* the join and re-assigned inside it
//!   participate in the join.

use super::ast::{self, BinOp, Expr, Function as AstFn, Stmt, UnOp};
use super::ir::{self, Cond, Function, Inst, Opcode};
use super::lexer::Error;

/// Build the SSA form of one parsed `ast::Function`.
pub fn build(f: &AstFn) -> Result<Function, Error> {
    let entry_params: Vec<u32> = f.params.iter().map(|_| 0).collect();
    let mut func = Function::new(&f.name, entry_params);
    // Real entry parameter ids are allocated now (they must come first so the
    // printed text is stable).
    let mut params = Vec::with_capacity(f.params.len());
    for _ in &f.params {
        params.push(func.new_value());
    }
    func.blocks[0] = ir::Block::entry(params);

    let mut b = Builder {
        f: func,
        scopes: vec![Vec::new()],
        cur: 0,
    };
    for (i, name) in f.params.iter().enumerate() {
        b.bind(name.clone(), b.f.blocks[0].params[i]);
    }
    b.cur = 0;
    b.stmts(&f.body)?;
    b.finish()
}

struct Builder {
    f: Function,
    /// Stack of lexical scopes; each maps a source name to an SSA value.
    scopes: Vec<Vec<(String, u32)>>,
    /// Index of the block currently being filled.
    cur: usize,
}

impl Builder {
    fn bind(&mut self, name: String, v: u32) {
        self.scopes.last_mut().unwrap().push((name, v));
    }

    fn lookup(&self, name: &str) -> Result<u32, Error> {
        self.lookup_opt(name).ok_or_else(|| Error {
            msg: format!("undefined variable `{}`", name),
            pos: 0,
        })
    }

    fn lookup_opt(&self, name: &str) -> Option<u32> {
        // The innermost scope first, and inside a scope the most recent
        // binding wins (a later `let` / assignment shadows an earlier one).
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.iter().rev().find(|(n, _)| n == name).map(|(_, v)| *v))
    }

    fn emit(&mut self, inst: Inst) -> u32 {
        let r = inst.def().expect("emit() called with a void instruction");
        self.f.blocks[self.cur].insts.push(inst);
        r
    }

    fn emit_void(&mut self, inst: Inst) {
        self.f.blocks[self.cur].insts.push(inst);
    }

    /// Does the block currently being filled already end in a terminator?
    fn is_terminated(&self) -> bool {
        self.f.blocks[self.cur]
            .insts
            .last()
            .map(|i| i.is_terminator())
            .unwrap_or(false)
    }

    /// Append `inst` unless the current block is already terminated (a `return`
    /// in the middle of a branch makes any following control flow dead).
    fn emit_flow(&mut self, inst: Inst) {
        if !self.is_terminated() {
            self.f.blocks[self.cur].insts.push(inst);
        }
    }

    fn new_value(&mut self) -> u32 {
        self.f.new_value()
    }

    fn iconst(&mut self, imm: i64) -> u32 {
        let v = self.new_value();
        self.emit(Inst::iconst(v, imm));
        v
    }

    /// Re-append `return 0` to any block that still has no terminator. This
    /// only ever fires for unreachable merge blocks, since every structured
    /// statement path ends in a real terminator.
    fn finish(mut self) -> Result<Function, Error> {
        // Only allocate the implicit `return 0` value if some block needs it.
        let mut extra: Option<u32> = None;
        let f = &mut self.f;
        for i in 0..f.blocks.len() {
            let terminated = f.blocks[i]
                .insts
                .last()
                .map(|x| x.is_terminator())
                .unwrap_or(false);
            if !terminated {
                let v = match extra {
                    Some(v) => v,
                    None => {
                        let v = f.new_value();
                        extra = Some(v);
                        v
                    }
                };
                f.blocks[i].insts.push(Inst::iconst(v, 0));
                f.blocks[i].insts.push(Inst::ret(Some(v)));
            }
        }
        Ok(self.f)
    }

    fn stmts(&mut self, stmts: &[Stmt]) -> Result<(), Error> {
        for s in stmts {
            self.stmt(s)?;
        }
        Ok(())
    }

    fn stmt(&mut self, s: &Stmt) -> Result<(), Error> {
        match s {
            Stmt::Let { name, init, .. } => {
                let v = self.expr(init)?;
                self.bind(name.clone(), v);
            }
            Stmt::Assign { name, val, .. } => {
                let v = self.expr(val)?;
                let _ = self.lookup(name)?;
                self.bind(name.clone(), v);
            }
            Stmt::Expr(e) => {
                self.expr(e)?;
            }
            Stmt::Store { addr, val, .. } => {
                let a = self.expr(addr)?;
                let v = self.expr(val)?;
                self.emit_void(Inst::store(a, v));
            }
            Stmt::Return(val, _) => match val {
                Some(e) => {
                    let v = self.expr(e)?;
                    self.emit_void(Inst::ret(Some(v)));
                }
                None => {
                    let z = self.iconst(0);
                    self.emit_void(Inst::ret(Some(z)));
                }
            },
            Stmt::Block(inner) => {
                self.scopes.push(Vec::new());
                self.stmts(inner)?;
                self.scopes.pop();
            }
            Stmt::If {
                cond,
                then_blk,
                else_blk,
                ..
            } => self.if_stmt(cond, then_blk, else_blk.as_deref())?,
            Stmt::While { cond, body, .. } => self.while_stmt(cond, body)?,
        }
        Ok(())
    }

    /// `if` with an optional `else`. Blocks are created in source order
    /// (`then`, `else`, `merge`) so the printed IR reads top to bottom.
    fn if_stmt(
        &mut self,
        cond: &Expr,
        then_blk: &[Stmt],
        else_blk: Option<&[Stmt]>,
    ) -> Result<(), Error> {
        let c = self.expr(cond)?;

        // Names that need a merge point: bound before the `if`, assigned
        // inside it, and not shadowed by a `let` inside it.
        let mut assigned = Vec::new();
        ast::assigned_names(then_blk, &mut assigned);
        if let Some(e) = else_blk {
            ast::assigned_names(e, &mut assigned);
        }
        let mut shadowed = Vec::new();
        ast::let_names(then_blk, &mut shadowed);
        if let Some(e) = else_blk {
            ast::let_names(e, &mut shadowed);
        }
        let join_names: Vec<String> = assigned
            .into_iter()
            .filter(|n| self.lookup_opt(n).is_some() && !shadowed.iter().any(|s| s == n))
            .collect();

        let then_b = self.f.new_block(Vec::new());
        let else_b = self.f.new_block(Vec::new());
        let merge_b = self.f.new_block(Vec::new());
        self.emit_void(Inst::brif(c, then_b, Vec::new(), else_b, Vec::new()));

        // Each branch runs on a *copy* of the scope stack: assignments update
        // the copy, so the value the branch leaves behind can be read off it,
        // and branch-local `let`s disappear when the copy is dropped.
        self.cur = then_b;
        let saved = self.scopes.clone();
        self.stmts(then_blk)?;
        let then_vals: Vec<u32> = join_names.iter().map(|n| self.lookup_opt(n).unwrap()).collect();
        self.scopes = saved;
        self.emit_flow(Inst::jump(merge_b, then_vals));

        self.cur = else_b;
        let saved = self.scopes.clone();
        if let Some(e) = else_blk {
            self.stmts(e)?;
        }
        let else_vals: Vec<u32> = join_names.iter().map(|n| self.lookup_opt(n).unwrap()).collect();
        self.scopes = saved;
        self.emit_flow(Inst::jump(merge_b, else_vals));

        // The merge block's parameters are the joined values, allocated *after*
        // the bodies so that value numbering reads in evaluation order.
        let merged: Vec<u32> = (0..join_names.len()).map(|_| self.new_value()).collect();
        self.f.blocks[merge_b].params = merged.clone();
        self.cur = merge_b;
        for (name, v) in join_names.iter().zip(merged.iter()) {
            self.bind(name.clone(), *v);
        }
        Ok(())
    }

    /// `while`: a header block with parameters for the loop-carried values,
    /// followed by the body, then the exit block.
    fn while_stmt(&mut self, cond: &Expr, body: &[Stmt]) -> Result<(), Error> {
        let mut assigned = Vec::new();
        ast::assigned_names(body, &mut assigned);
        let mut shadowed = Vec::new();
        ast::let_names(body, &mut shadowed);
        let carried: Vec<String> = assigned
            .into_iter()
            .filter(|n| self.lookup_opt(n).is_some() && !shadowed.iter().any(|s| s == n))
            .collect();
        let incoming: Vec<u32> = carried.iter().map(|n| self.lookup_opt(n).unwrap()).collect();
        let header_params: Vec<u32> = (0..carried.len()).map(|_| self.new_value()).collect();
        // The exit block gets *its own* value ids: a block parameter is a
        // definition, so the header and the exit cannot share one value.
        let exit_params: Vec<u32> = (0..carried.len()).map(|_| self.new_value()).collect();

        let header_b = self.f.new_block(header_params.clone());
        let body_b = self.f.new_block(Vec::new());
        let after_b = self.f.new_block(exit_params.clone());
        self.emit_void(Inst::jump(header_b, incoming.clone()));

        // Header: bind the current iteration's values, then test.
        self.cur = header_b;
        for (name, v) in carried.iter().zip(header_params.iter()) {
            self.bind(name.clone(), *v);
        }
        let c = self.expr(cond)?;
        self.emit_void(Inst::brif(
            c,
            body_b,
            Vec::new(),
            after_b,
            header_params.clone(),
        ));

        self.cur = body_b;
        let saved = self.scopes.clone();
        self.stmts(body)?;
        let back: Vec<u32> = carried.iter().map(|n| self.lookup_opt(n).unwrap()).collect();
        self.scopes = saved;
        self.emit_flow(Inst::jump(header_b, back));

        self.cur = after_b;
        for (name, v) in carried.iter().zip(exit_params.iter()) {
            self.bind(name.clone(), *v);
        }
        Ok(())
    }

    // ---- expressions -----------------------------------------------------

    fn expr(&mut self, e: &Expr) -> Result<u32, Error> {
        match e {
            Expr::Int(v, _) => Ok(self.iconst(*v)),
            Expr::Bool(v, _) => Ok(self.iconst(if *v { 1 } else { 0 })),
            Expr::Var(name, _) => self.lookup(name),
            Expr::Load(index, _) => {
                let i = self.expr(index)?;
                let v = self.new_value();
                self.emit(Inst::load(v, i));
                Ok(v)
            }
            Expr::Un(op, a, _) => {
                let x = self.expr(a)?;
                let v = self.new_value();
                match op {
                    UnOp::Neg => {
                        self.emit(Inst::unop(Opcode::Ineg, v, x));
                    }
                    UnOp::Not => {
                        // `!x` is `x == 0`, which keeps everything in 0/1 land.
                        let z = self.iconst(0);
                        self.emit(Inst::icmp(v, Cond::Eq, x, z));
                    }
                }
                Ok(v)
            }
            Expr::Bin(op, a, b, _) => self.binop(*op, a, b),
            Expr::Call(name, args, _) => {
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.expr(a)?);
                }
                let v = self.new_value();
                self.emit(Inst::call(v, name, vals));
                Ok(v)
            }
        }
    }

    fn binop(&mut self, op: BinOp, a: &Expr, b: &Expr) -> Result<u32, Error> {
        let x = self.expr(a)?;
        let y = self.expr(b)?;
        let v = self.new_value();
        let inst = match op {
            BinOp::Add => Inst::binop(Opcode::Iadd, v, x, y),
            BinOp::Sub => Inst::binop(Opcode::Isub, v, x, y),
            BinOp::Mul => Inst::binop(Opcode::Imul, v, x, y),
            BinOp::Div => Inst::binop(Opcode::Idiv, v, x, y),
            BinOp::Rem => Inst::binop(Opcode::Irem, v, x, y),
            BinOp::Eq => Inst::icmp(v, Cond::Eq, x, y),
            BinOp::Ne => Inst::icmp(v, Cond::Ne, x, y),
            BinOp::Lt => Inst::icmp(v, Cond::Lt, x, y),
            BinOp::Le => Inst::icmp(v, Cond::Le, x, y),
            BinOp::Gt => Inst::icmp(v, Cond::Gt, x, y),
            BinOp::Ge => Inst::icmp(v, Cond::Ge, x, y),
            BinOp::And | BinOp::Or => {
                // No short-circuiting: both operands are normalised to 0/1 and
                // combined with a band/bor. Documented in SPEC.md.
                let lx = self.norm_true(x);
                let ly = self.norm_true(y);
                if op == BinOp::And {
                    Inst::binop(Opcode::Band, v, lx, ly)
                } else {
                    Inst::binop(Opcode::Bor, v, lx, ly)
                }
            }
        };
        Ok(self.emit(inst))
    }

    /// `x != 0` as a fresh 0/1 value.
    fn norm_true(&mut self, x: u32) -> u32 {
        let z = self.iconst(0);
        let v = self.new_value();
        self.emit(Inst::icmp(v, Cond::Ne, x, z));
        v
    }
}
