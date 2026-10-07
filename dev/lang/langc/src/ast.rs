//! Lang AST (v0.1コア)。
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

/// enum variant の payload 形状 (v0.2: 型パラメータなし。Phase B で追加)。
#[derive(Debug, Clone, PartialEq)]
pub enum VariantPayload {
    Unit,
    Tuple(Vec<Sp<Ty>>),
    Struct(Vec<(String, Sp<Ty>)>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub name: String,
    pub payload: VariantPayload,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumDef {
    pub name: String,
    /// 型パラメータ (Phase B。`enum Option[T]` の `T`)。
    pub type_params: Vec<String>,
    pub variants: Vec<EnumVariant>,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Fn(FnDef),
    Struct(StructDef),
    Enum(EnumDef),
}

/// `match` の pattern (v0.2: enum variant / bool / 整数リテラル / `_`)。
#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Wild,
    Bool(bool),
    Int(i64),
    /// 未解決の素名。checker が unit variant か束縛かを解決する。
    /// (`Circle` 単体は variant 参照、`Circle(r)` の `r` は束縛、等)
    Name(String),
    /// `Circle(r)` / `Point` (sub が空なら unit variant 参照)。
    Variant {
        name: String,
        sub: Vec<Sp<Pattern>>,
    },
    /// `Rect { w, h }` / `Rect { w: pat }`。
    StructVariant {
        name: String,
        fields: Vec<(String, Sp<Pattern>)>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pat: Sp<Pattern>,
    pub body: Block,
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
    /// `Shape.Rect { w: 1.0, h: 2.0 }`。tuple/unit の構築は
    /// `Call(Field)` / `Field` で表現する (parser がそう作る)。
    EnumStruct {
        enum_name: String,
        variant: String,
        fields: Vec<(String, Sp<Expr>)>,
    },
    /// `match` 式。文位置にも置ける (値は破棄)。
    Match {
        scrutinee: Box<Sp<Expr>>,
        arms: Vec<MatchArm>,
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
