//! Citrus AST (v0.1コア)。
//!
//! SYNTAX.md草案v0.2に対応。位置情報はエラー表示用に保持する。

/// 位置付きノード。行・列は1始まり。
#[derive(Debug, Clone, PartialEq)]
pub struct Sp<T> {
    pub node: T,
    pub line: usize,
    pub col: usize,
}

impl<T> Sp<T> {
    pub fn new(node: T, line: usize, col: usize) -> Self {
        Self { node, line, col }
    }
}

/// 型。
#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    Unit,
    Named(String),
    /// `&T` / `&mut T`
    Ref {
        exclusive: bool,
        inner: Box<Sp<Ty>>,
    },
    /// `ptr T`
    Ptr(Box<Sp<Ty>>),
    /// `Result[T, E]`、`Array[T]` 等。括弧は `[]` に統一。
    Generic(String, Vec<Sp<Ty>>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Sp<Ty>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnDef {
    pub name: String,
    pub params: Vec<Param>,
    pub ret: Option<Sp<Ty>>,
    pub body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<(String, Sp<Ty>)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Fn(FnDef),
    Struct(StructDef),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub stmts: Vec<Sp<Stmt>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        mutable: bool,
        name: String,
        ty: Option<Sp<Ty>>,
        init: Sp<Expr>,
    },
    Assign {
        target: Sp<Expr>,
        value: Sp<Expr>,
    },
    Law(Sp<Expr>),
    Unsafe(Block),
    ParBlock(Block),
    ParFor {
        var: String,
        range: Sp<Expr>,
        body: Block,
    },
    If {
        cond: Sp<Expr>,
        then: Block,
        els: Option<Block>,
    },
    While {
        cond: Sp<Expr>,
        body: Block,
    },
    For {
        var: String,
        range: Sp<Expr>,
        body: Block,
    },
    Return(Option<Sp<Expr>>),
    Block(Block),
    Expr(Sp<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Str(String),
    Char(char),
    Bool(bool),
    Ident(String),
    Call {
        func: Box<Sp<Expr>>,
        args: Vec<Sp<Expr>>,
    },
    Field {
        base: Box<Sp<Expr>>,
        field: String,
    },
    /// 後置 `^`: 生ポインタの参照外し。
    Deref(Box<Sp<Expr>>),
    /// 後置 `?`: `Ok` なら中身、`Err` なら伝播。
    Propagate(Box<Sp<Expr>>),
    Unary {
        op: UnOp,
        expr: Box<Sp<Expr>>,
    },
    Binary {
        op: BinOp,
        lhs: Box<Sp<Expr>>,
        rhs: Box<Sp<Expr>>,
    },
    /// `Point { x: 1, y: 2 }`。フィールド区切りはカンマ必須。
    StructLit {
        name: String,
        fields: Vec<(String, Sp<Expr>)>,
    },
    /// `0..n` (終端を含まない)。
    Range {
        lo: Box<Sp<Expr>>,
        hi: Box<Sp<Expr>>,
    },
    /// `&e` / `&mut e`。
    Borrow {
        exclusive: bool,
        expr: Box<Sp<Expr>>,
    },
}
