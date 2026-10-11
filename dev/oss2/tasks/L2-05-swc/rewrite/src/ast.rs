//! The AST of the TypeScript/JavaScript subset.
//!
//! Design rules:
//!
//! * Statements and object-literal properties carry [`Span`]s over the source;
//!   sub-expressions generally do not (the pipeline does not need them, and
//!   keeping the nodes small keeps the code honest about it — see SPEC.md).
//! * Type annotations stay on the AST after parsing; the transform
//!   ([`crate::transform`]) is the only thing that removes them, so the
//!   parser output is a faithful record of what the source said.

use crate::span::Span;
use crate::types::{Type, TypeMember, TypeParam};

/// A whole source file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Program {
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StmtKind {
    Expr(Expr),
    Var(VarDecl),
    Func(Function),
    /// `if (test) cons else alt`
    If {
        test: Expr,
        cons: Box<Stmt>,
        alt: Option<Box<Stmt>>,
    },
    For {
        init: Option<ForInit>,
        test: Option<Expr>,
        update: Option<Expr>,
        body: Box<Stmt>,
    },
    ForIn {
        left: ForInit,
        right: Expr,
        body: Box<Stmt>,
    },
    ForOf {
        left: ForInit,
        right: Expr,
        body: Box<Stmt>,
    },
    While {
        test: Expr,
        body: Box<Stmt>,
    },
    DoWhile {
        body: Box<Stmt>,
        test: Expr,
    },
    Block(Vec<Stmt>),
    Return(Option<Expr>),
    Throw(Expr),
    Break(Option<String>),
    Continue(Option<String>),
    Empty,
    Interface {
        name: String,
        type_params: Vec<TypeParam>,
        extends: Vec<Type>,
        members: Vec<TypeMember>,
        declare: bool,
    },
    TypeAlias {
        name: String,
        type_params: Vec<TypeParam>,
        ty: Box<Type>,
        declare: bool,
    },
    Enum(EnumDecl),
    Import(ImportDecl),
    Export(ExportDecl),
}

/// The head of a `for` statement: `let i = 0` or an expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForInit {
    Var(VarDecl),
    Expr(Expr),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarKind {
    Let,
    Const,
    Var,
}

impl VarKind {
    pub fn keyword(&self) -> &'static str {
        match self {
            VarKind::Let => "let",
            VarKind::Const => "const",
            VarKind::Var => "var",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VarDecl {
    pub kind: VarKind,
    pub decls: Vec<VarDeclarator>,
    pub declare: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VarDeclarator {
    pub name: String,
    pub ty: Option<Box<Type>>,
    /// `let x!: T` definite-assignment assertion (erased).
    pub definite: bool,
    pub init: Option<Expr>,
}

/// A function: declaration, expression, method or arrow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: Option<String>,
    pub params: Vec<Param>,
    pub type_params: Vec<TypeParam>,
    pub ret: Option<Box<Type>>,
    pub body: FunctionBody,
    pub is_async: bool,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FunctionBody {
    Expr(Box<Expr>),
    Block(Vec<Stmt>),
    /// No body: a TS overload signature or an abstract/declare-only form.
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    pub ty: Option<Box<Type>>,
    /// `name?`
    pub optional: bool,
    /// `...name`
    pub rest: bool,
    pub default: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumDecl {
    pub name: String,
    pub is_const: bool,
    pub declare: bool,
    pub members: Vec<EnumMember>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumMember {
    pub name: PropName,
    pub init: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportDecl {
    /// `import "m";`
    SideEffect { src: String },
    /// `import d from "m";`
    /// `import d, { a as b } from "m";`
    /// `import d, * as ns from "m";`
    /// `import type d from "m";` (erased by the transform)
    Default {
        local: String,
        named: Vec<ImportSpec>,
        namespace: Option<String>,
        src: String,
        type_only: bool,
    },
    /// `import * as ns from "m";`
    Namespace { local: String, src: String },
    /// `import { a as b } from "m";`
    Named {
        specifiers: Vec<ImportSpec>,
        src: String,
        type_only: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportSpec {
    /// `b` in `import { a as b }`.
    pub imported: String,
    pub local: String,
    pub type_only: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportDecl {
    pub kind: ExportKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportKind {
    /// `export { a, b as c };` / `export { a } from "m";`
    Named {
        specifiers: Vec<ExportSpec>,
        src: Option<String>,
    },
    /// `export * [as ns] from "m";`
    All {
        exported: Option<String>,
        src: String,
    },
    /// `export default <expr>;`
    Default(Expr),
    /// `export function/let/const/...`
    ///
    /// A list because one declaration can lower to several statements
    /// (`export enum` becomes `export var E; export (function (E) {…})(…)`).
    Decl(Vec<Stmt>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportSpec {
    pub local: String,
    pub exported: Option<String>,
    pub type_only: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Ident(String),
    Num(String),
    Str(String),
    Bool(bool),
    Null,
    This,
    Array(Vec<Option<Expr>>),
    Object(Vec<Prop>),
    Fn(Function),
    Arrow(Function),
    Unary {
        op: UnOp,
        expr: Box<Expr>,
    },
    Update {
        op: UpdateOp,
        prefix: bool,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        l: Box<Expr>,
        r: Box<Expr>,
    },
    Logical {
        op: LogOp,
        l: Box<Expr>,
        r: Box<Expr>,
    },
    Assign {
        op: AssignOp,
        l: Box<Expr>,
        r: Box<Expr>,
    },
    Cond {
        test: Box<Expr>,
        cons: Box<Expr>,
        alt: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
        optional: bool,
    },
    Member {
        obj: Box<Expr>,
        prop: PropName,
        computed: bool,
        optional: bool,
    },
    New {
        callee: Box<Expr>,
        args: Option<Vec<Expr>>,
    },
    /// TS postfix `!` (non-null assertion) — erased by the transform.
    NonNull(Box<Expr>),
    /// TS `expr as T` (and `expr as const`) — erased by the transform.
    As(Box<Expr>, Box<Type>),
    /// `...expr` in call arguments and array literals.
    Spread(Box<Expr>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prop {
    KeyValue { key: PropName, value: Expr },
    Shorthand(Expr),
    Method { key: PropName, func: Function },
    Get { key: PropName, func: Function },
    Set { key: PropName, func: Function },
    Spread(Expr),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropName {
    Ident(String),
    Str(String),
    Num(String),
    Computed(Box<Expr>),
}

impl PropName {
    /// The identifier name when it is a plain identifier.
    pub fn ident(&self) -> Option<&str> {
        match self {
            PropName::Ident(s) => Some(s),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Pos,
    Not,
    BitNot,
    Typeof,
    Void,
    Delete,
    Await,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    EqEq,
    NotEq,
    StrictEq,
    StrictNotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Shl,
    Shr,
    UShr,
    BitAnd,
    BitOr,
    BitXor,
    Instanceof,
    In,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogOp {
    And,
    Or,
    Nullish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Shl,
    Shr,
    UShr,
    BitAnd,
    BitOr,
    BitXor,
    LogAnd,
    LogOr,
    Nullish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateOp {
    Inc,
    Dec,
}
