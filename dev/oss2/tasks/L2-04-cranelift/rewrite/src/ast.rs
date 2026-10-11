//! Abstract syntax tree for the `cranemin` toy language.
//!
//! The language is intentionally minimal: a flat list of functions, `i64` as
//! the only value type, `let` / assignment / `if` / `while` / `return`, calls
//! and two primitives (`load` / `store`) that address a fixed global scratch
//! buffer so that memory instructions exist end to end.

use std::fmt;

/// Byte span `[start, end)` in the source text.
pub type Span = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl BinOp {
    /// Lower precedence binds tighter.  Used by the recursive-descent parser.
    pub fn prec(self) -> u8 {
        match self {
            BinOp::Or => 1,
            BinOp::And => 2,
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => 3,
            BinOp::Add | BinOp::Sub => 4,
            BinOp::Mul | BinOp::Div | BinOp::Rem => 5,
        }
    }
}

impl fmt::Display for BinOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::And => "&&",
            BinOp::Or => "||",
        };
        f.write_str(s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

impl fmt::Display for UnOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            UnOp::Neg => "-",
            UnOp::Not => "!",
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Int(i64, Span),
    Bool(bool, Span),
    Var(String, Span),
    Un(UnOp, Box<Expr>, Span),
    Bin(BinOp, Box<Expr>, Box<Expr>, Span),
    Call(String, Vec<Expr>, Span),
    /// `load(e)` -- the `i64` at index `e` of the static memory object `cmem`.
    Load(Box<Expr>, Span),
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Int(_, s)
            | Expr::Bool(_, s)
            | Expr::Var(_, s)
            | Expr::Un(_, _, s)
            | Expr::Bin(_, _, _, s)
            | Expr::Call(_, _, s)
            | Expr::Load(_, s) => *s,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Let {
        name: String,
        mutable: bool,
        init: Expr,
        span: Span,
    },
    Assign {
        name: String,
        val: Expr,
        span: Span,
    },
    Expr(Expr),
    If {
        cond: Expr,
        then_blk: Vec<Stmt>,
        else_blk: Option<Vec<Stmt>>,
        span: Span,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    Return(Option<Expr>, Span),
    /// `store(addr_expr, val_expr);`
    Store {
        addr: Expr,
        val: Expr,
        span: Span,
    },
    Block(Vec<Stmt>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub functions: Vec<Function>,
}

/// Names of the variables *assigned* (as opposed to freshly `let`-declared)
/// anywhere inside `stmts`.  Only these need SSA merge points, because a
/// `let` inside a branch introduces a new binding whose lifetime ends with the
/// branch.
pub fn assigned_names(stmts: &[Stmt], out: &mut Vec<String>) {
    for s in stmts {
        match s {
            Stmt::Assign { name, .. } => {
                if !out.iter().any(|n| n == name) {
                    out.push(name.clone());
                }
            }
            Stmt::Expr(_)
            | Stmt::Let { .. }
            | Stmt::Return(_, _)
            | Stmt::Store { .. } => {}
            Stmt::Block(inner) => assigned_names(inner, out),
            Stmt::If {
                then_blk,
                else_blk,
                ..
            } => {
                assigned_names(then_blk, out);
                if let Some(e) = else_blk {
                    assigned_names(e, out);
                }
            }
            Stmt::While { body, .. } => assigned_names(body, out),
        }
    }
}

/// Names introduced by a nested `let` inside `stmts`. A `let` inside a branch
/// introduces a *new* binding that dies with the branch, so the SSA builder
/// must not treat an assignment to such a shadowing name as an update of the
/// outer binding.
pub fn let_names(stmts: &[Stmt], out: &mut Vec<String>) {
    for s in stmts {
        match s {
            Stmt::Let { name, .. } => {
                if !out.iter().any(|n| n == name) {
                    out.push(name.clone());
                }
            }
            Stmt::Expr(_) | Stmt::Assign { .. } | Stmt::Return(_, _) | Stmt::Store { .. } => {}
            Stmt::Block(inner) => let_names(inner, out),
            Stmt::If {
                then_blk,
                else_blk,
                ..
            } => {
                let_names(then_blk, out);
                if let Some(e) = else_blk {
                    let_names(e, out);
                }
            }
            Stmt::While { body, .. } => let_names(body, out),
        }
    }
}
