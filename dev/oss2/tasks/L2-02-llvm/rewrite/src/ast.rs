//! # ast - concrete syntax tree for the `kal` toy language
//!
//! The tree is deliberately close to the Kaleidoscope tutorial AST, with one
//! addition: [`Expr::Var`] for lexical, single-assignment bindings. Those
//! compile to plain SSA values, never to memory, which is what lets the code
//! generator build SSA directly.

/// A binary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `<`
    Lt,
}

impl BinOp {
    /// Source spelling.
    pub fn symbol(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Lt => "<",
        }
    }

    /// Binding power. Higher binds tighter. `<` is the loosest, then `+`/`-`,
    /// then `*`/`/`. The parser uses this for precedence climbing.
    pub fn precedence(self) -> u8 {
        match self {
            BinOp::Lt => 10,
            BinOp::Add | BinOp::Sub => 20,
            BinOp::Mul | BinOp::Div => 40,
        }
    }
}

/// An expression.
#[derive(Clone, Debug)]
pub enum Expr {
    /// Integer literal.
    Number(i64),
    /// Variable reference.
    Variable(String),
    /// `l op r`.
    Binary(BinOp, Box<Expr>, Box<Expr>),
    /// `name(args...)`.
    Call(String, Vec<Expr>),
    /// `if cond then then_expr else else_expr`.
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    /// `for var = start, end [, step] in body`.
    For {
        /// The induction variable, visible only in `body`.
        var: String,
        /// Initial value of the induction variable.
        start: Box<Expr>,
        /// Loop while the induction variable is `< end`.
        end: Box<Expr>,
        /// Increment, defaulting to `1`.
        step: Option<Box<Expr>>,
        /// The loop body.
        body: Box<Expr>,
    },
    /// `var a = e1, b = e2, ... in body`.
    Var {
        /// Bindings in order; each initializer sees the earlier ones.
        vars: Vec<(String, Expr)>,
        /// The body the bindings are in scope for.
        body: Box<Expr>,
    },
}

/// `name(args...)`.
#[derive(Clone, Debug)]
pub struct Prototype {
    /// Function symbol name.
    pub name: String,
    /// Parameter names, in order.
    pub args: Vec<String>,
}

/// A top-level item.
#[derive(Clone, Debug)]
pub enum TopLevel {
    /// `def prototype body` - a function definition.
    Def {
        /// The signature.
        proto: Prototype,
        /// The function body expression.
        body: Expr,
    },
    /// `extern prototype` - a forward declaration.
    Extern(Prototype),
    /// A bare expression; sugar for an anonymous zero-argument function.
    Expr(Expr),
}
