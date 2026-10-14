//! Bang内部AST。oxc等の外部ASTから変換してVMが扱いやすい形に正規化する。

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expression(Expr),
    VarDecl {
        kind: VarKind,
        /// 単一名 (`let x`) または分割代入 (`let [a,b]` / `let {x}`)。
        target: BindPattern,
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
    /// `LABEL: stmt` (ラベル付き文。ループ以外は無視して中身をそのまま扱う)
    Labeled {
        label: String,
        body: Box<Stmt>,
    },
    /// `do body while (test)`
    DoWhile {
        body: Vec<Stmt>,
        test: Box<Expr>,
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
        target: BindPattern,
        object: Expr,
        body: Vec<Stmt>,
    },
    /// `for (v of iterable) body` (配列・文字列・オブジェクトの値)
    ForOf {
        decl: VarKind,
        target: BindPattern,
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
        /// `function*` か (generator の場合は呼出で generator オブジェクトを返す)。
        is_generator: bool,
    },
    Return(Option<Expr>),
    /// `break` / `break LABEL` (ラベル付きはループ脱出先の指定)
    Break(Option<String>),
    /// `continue` / `continue LABEL`
    Continue(Option<String>),
    /// `throw expr;`
    Throw(Expr),
    /// `try { ... } catch (e) { ... } [finally { ... }]`
    /// finally 本文は正常・例外どちらの経路でも実行される。
    Try {
        body: Vec<Stmt>,
        param: Option<String>,
        handler: Vec<Stmt>,
        finally: Vec<Stmt>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignTarget {
    Var(String),
    /// 分割代入 (`[a, b] = arr` / `{x} = obj`)
    Destructure(BindPattern),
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

/// 分割代入の束縛パターン。
/// `[a, b]` / `{x, y: z}` / `[a, ...rest]` / `{x: {y}}` 等を表現する。
#[derive(Debug, Clone, PartialEq)]
pub enum BindPattern {
    /// 単一の識別子 (`a`)
    Ident(String),
    /// 配列パターン (`[a, b]`)。要素はパターン、または穴 (None)。
    Array(Vec<Option<BindPattern>>),
    /// 配列パターンの rest 要素 (`...rest`)
    ArrayRest(String),
    /// 配列パターンの rest にパターンが来る場合 (`...[a, b]`)。
    /// SliceFrom で配列にした値に対してこのパターンを分配する。
    ArrayRestPat(Box<BindPattern>),
    /// オブジェクトパターン (`{a, b: c}`)
    Object(Vec<ObjectBindMember>),
    /// 既定値付き (`a = 1`)
    Default(Box<BindPattern>, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectBindMember {
    /// 読み出すプロパティ名。None の場合は計算キー。
    pub property: Option<String>,
    /// 計算プロパティ (`[expr]: p`)。
    pub computed: Option<Box<Expr>>,
    /// 束縛先のパターン。
    pub target: BindPattern,
    /// rest 要素 (`...rest`: 残り全部を集める) か。
    pub rest: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Var,
    Let,
    Const,
    /// `for ([a] of x)` のように宣言を使わない代入形。
    /// (コンパイラは for-of/for-in の target を StoreVar するので等価)
    Assign,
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
    /// インクリメント/デクリメント。prefix なら加算後の値、postfix なら加算前の値を返す。
    Update {
        target: AssignTarget,
        inc: bool,
        prefix: bool,
    },
    /// `new F(args)`。F はユーザ関数にのみ対応 (組込み/class は未対応)。
    New {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// `this` (現状はグローバルオブジェクト相当)。
    This,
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
        /// `function*` か。
        is_generator: bool,
    },
    /// アロー関数 (`(a, b) => { ... }` / `x => x * 2`)。
    Arrow {
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    /// `yield expr` / `yield` (generator 内でのみ有効)。
    /// `delegate` が真なら `yield*` (別の反復子に委譲する)。
    Yield {
        value: Option<Box<Expr>>,
        delegate: bool,
    },
    /// カンマ演算子 `a, b` (最後の式の値を返す)
    Sequence(Vec<Expr>),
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
