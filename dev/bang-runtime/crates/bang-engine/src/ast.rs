//! Bang内部AST。oxc等の外部ASTから変換してVMが扱いやすい形に正規化する。

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expression(Expr),
    VarDecl {
        kind: VarKind,
        name: String,
        init: Option<Expr>,
    },
    /// 代入 (`x = v` / `o.p = v` / `a[0] = v`)。
    /// `op` が Some の場合は複合代入 (`x += v` 等)。
    Assign {
        target: AssignTarget,
        op: Option<BinOp>,
        value: Expr,
    },
    Block(Vec<Stmt>),
    If {
        test: Expr,
        cons: Vec<Stmt>,
        alt: Vec<Stmt>,
    },
    While {
        test: Expr,
        body: Vec<Stmt>,
    },
    /// `for (init; test; update) body` (各要素は省略可)。
    For {
        init: Option<Box<Stmt>>,
        test: Option<Expr>,
        update: Option<Expr>,
        body: Vec<Stmt>,
    },
    /// `for (k in obj) body`
    ForIn {
        decl: VarKind,
        name: String,
        object: Expr,
        body: Vec<Stmt>,
    },
    /// `for (v of iterable) body` (配列・文字列・オブジェクトの値)
    ForOf {
        decl: VarKind,
        name: String,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    /// `switch (x) { case 1: ... default: ... }`
    Switch {
        discriminant: Expr,
        cases: Vec<SwitchCase>,
    },
    /// `enum` 展開 (TS): 実行時はオブジェクトリテラルへ落ちる。
    /// 数値enumはJS側の逆引き (0 → "Red") も含めて生成する。
    Enum {
        name: String,
        props: Vec<ObjectProp>,
    },
    Function {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    Return(Option<Expr>),
    Break,
    Continue,
    /// `throw expr;`
    Throw(Expr),
    /// `try { ... } catch (e) { ... }` (finally は未実装)。
    Try {
        body: Vec<Stmt>,
        param: Option<String>,
        handler: Vec<Stmt>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignTarget {
    Var(String),
    /// `o.p`
    Member {
        object: Box<Expr>,
        property: String,
    },
    /// `a[expr]`
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Var,
    Let,
    Const,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    String(String),
    Bool(bool),
    Null,
    Identifier(String),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Logical {
        op: LogicOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Member {
        object: Box<Expr>,
        property: String,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// 配列リテラル `[a, b]`
    Array(Vec<Expr>),
    /// オブジェクトリテラル `{ a: 1 }`
    Object(Vec<ObjectProp>),
    /// テンプレートリテラル `` `a${x}b` ``
    Template(Vec<TemplatePart>),
    /// 代入式 (`x = v` / `x += v`)。式位置 (for の更新部など) でも現れる。
    Assign {
        target: AssignTarget,
        op: Option<BinOp>,
        value: Box<Expr>,
    },
    /// 関数式 (`function f(a) { ... }` / 無名関数)。
    Function {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    /// アロー関数 (`(a, b) => { ... }` / `x => x * 2`)。
    Arrow {
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    /// 三項演算子 `test ? cons : alt`
    Conditional {
        test: Box<Expr>,
        cons: Box<Expr>,
        alt: Box<Expr>,
    },
    /// 任意チェーン `obj?.prop`
    OptionalMember {
        object: Box<Expr>,
        property: String,
    },
    /// 任意チェーン呼出 `fn?.()`
    OptionalCall {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    /// `===` (型も比較)
    StrictEq,
    StrictNe,
    /// `%`
    Remainder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicOp {
    And,
    Or,
    /// `??` (null/undefined のときだけ右辺へ)
    Nullish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    /// `!`
    Not,
    /// `-`
    Neg,
    /// `typeof`
    Typeof,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SwitchCase {
    /// `case <式>:`
    Case(Expr, Vec<Stmt>),
    /// `default:`
    Default(Vec<Stmt>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ObjectProp {
    /// `name: value`
    KeyValue(String, Expr),
    /// `[expr]: value`
    Computed(Expr, Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum TemplatePart {
    Str(String),
    /// `${expr}`
    Expr(Expr),
}
