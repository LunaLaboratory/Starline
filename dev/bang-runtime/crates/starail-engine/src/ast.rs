//! Bang内部AST。oxc等の外部ASTから変換してVMが扱いやすい形に正規化する。

use crate::jsstring::JsString;

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Expression(Expr),
    VarDecl {
        kind: VarKind,
        /// 単一名 (`let x`) または分割代入 (`let [a,b]` / `let {x}`)。
        target: BindPattern,
        init: Option<Expr>,
    },
    /// `class C ... {}` 宣言。`let C = class C ... {}` と同じく
    /// 宣言位置で評価して現在のスコープに束縛する (lexical declaration)。
    ClassDecl {
        name: String,
        class: Box<Expr>,
    },
    /// 代入 (`x = v` / `o.p = v` / `a[0] = v`)。
    /// `op` が Some の場合は複合代入 (`x += v` 等)。
    Assign {
        target: AssignTarget,
        op: Option<BinOp>,
        value: Expr,
    },
    /// rest 仮引数 (`...rest`) の初期化。現在フレームの `arguments` から
    /// `start` 番目以降を新しい配列へ集め、パターンへ分配する。
    CollectRest {
        pattern: BindPattern,
        start: usize,
    },
    /// 仮引数の分割代入 / 既定値を prologue でバインドする。
    /// 通常の代入と違い、束縛が無ければ作成する (strict な class メソッドでも動く)。
    BindParam {
        pattern: BindPattern,
        source: Expr,
    },
    Block { body: Vec<Stmt>, scoped: bool },
    /// `with (obj) body` (sloppy のみ。strict では early error)。
    /// 本体はオブジェクト環境レコードをともなう環境で評価する。
    With { object: Expr, body: Vec<Stmt> },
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
        /// `for await (...)` か (async function 内で各要素を await する)。
        is_async: bool,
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
        /// `async function` か (呼出で Promise を返す)。
        is_async: bool,
        /// arrow function か (lexical this/super/arguments を持つ)。
        is_arrow: bool,
        is_strict: bool,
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
    /// `import ... from "source"` / `import "source"`。
    /// `bindings` が空なら副作用のための読み込みのみ。
    Import {
        source: String,
        bindings: Vec<ImportBinding>,
    },
    /// `export { local as exported }` およびその再エクスポート版。
    /// `source` が Some なら `export { ... } from "source"`。
    ExportNamed {
        /// (ローカル名 / 読み込み名, 公開名)
        names: Vec<(String, String)>,
        source: Option<String>,
    },
    /// `export default expr;` (値をスタックから pop して "default" として公開)。
    ExportDefault { value: Expr },
    /// `export * from "source"` / `export * as ns from "source"`。
    ExportAll {
        source: String,
        namespace: Option<String>,
    },
}

/// ES modules の import 指定子。
#[derive(Debug, Clone, PartialEq)]
pub enum ImportBinding {
    /// `import { imported as local } from "m"` (別名なしなら imported == local)。
    Named { imported: String, local: String },
    /// `import local from "m"` (export の "default" を束縛)。
    Default { local: String },
    /// `import * as local from "m"` (名前空間オブジェクトを束縛)。
    Namespace { local: String },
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
    /// `obj.#x`
    PrivateMember {
        object: Box<Expr>,
        name: String,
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
    /// 束縛ではなく代入になる要素 (`[o.p] = v` / `[a[i]] = v` / `{x: o.p} = v`)。
    /// 分割代入の対象は識別子に限らないため、場所 (place) をそのまま持つ。
    /// (`AssignTarget` 側が `BindPattern` を抱えるため Box で循環を切る)
    Assign(Box<AssignTarget>),
}

/// 配列リテラルの要素。穴 (elision) と展開 (spread) を区別する。
#[derive(Debug, Clone, PartialEq)]
pub enum ArrayElem {
    /// 通常の要素
    Elem(Expr),
    /// `...expr` (配列・文字列・generator などを展開する)
    Spread(Expr),
    /// `[,,]` の穴。長さにのみ寄与し値は undefined。
    Hole,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassMethodKind {
    Constructor,
    Method,
    Get,
    Set,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassMethod {
    pub key: String,
    pub computed: bool,
    pub key_expr: Option<Box<Expr>>,
    pub static_: bool,
    pub kind: ClassMethodKind,
    pub function: Box<Expr>,
    /// `#m()` のように private name で宣言されたメソッド/accessor (Phase 6G2)。
    pub private: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InstanceField {
    pub key: String,
    pub computed: bool,
    pub key_expr: Option<Box<Expr>>,
    pub initializer: Option<Box<Expr>>,
    /// `#x` のように private name で宣言されたフィールド (Phase 6G1)。
    pub private: bool,
}

/// クラス static 要素 (Phase 6E2): source order を保持する。
#[derive(Debug, Clone, PartialEq)]
pub enum StaticElement {
    Field(InstanceField),
    Block(Vec<Stmt>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    /// BigInt リテラル (`123n`)。oxc が十進文字列に正規化した値を保持する。
    BigInt(String),
    /// JS 文字列リテラル。UTF-16 コードユニット列として保持し孤立サロゲートを落とさない。
    String(JsString),
    /// RegExp literal `/pattern/flags`
    RegExp { pattern: String, flags: String },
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
    /// `obj.#x` (private field の読み取り)。name は `#` を除いた識別子。
    PrivateMember {
        object: Box<Expr>,
        name: String,
    },
    /// `#x in obj` (private element の存在確認)。
    PrivateIn {
        object: Box<Expr>,
        name: String,
    },
    /// `new.target` (MetaProperty)。
    NewTarget,
    /// `import(specifier)` (動的 import)。指定子を評価し、module namespace で
    /// fulfill される Promise を返す (解決はマイクロタスク)。
    ImportDynamic(Box<Expr>),
    /// `import.meta` (MetaProperty)。現在の module のメタ情報オブジェクト。
    ImportMeta,
    /// `super` (member access の object 位置でのみ使う)。
    Super,
    /// `super(...)` (derived constructor)。
    SuperCall {
        args: Vec<Expr>,
    },
    /// spread 式 `...expr` (呼出引数・配列・オブジェクトで使う)。
    Spread(Box<Expr>),
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// 配列リテラル `[a, b]` / `[...xs]` / `[,,]`
    Array(Vec<ArrayElem>),
    /// オブジェクトリテラル `{ a: 1 }`
    Object(Vec<ObjectProp>),
    /// テンプレートリテラル `` `a${x}b` ``
    Template(Vec<TemplatePart>),
    /// タグ付きテンプレート `` tag`a${x}b` ``。
    /// `cooked` は quasi の cooks 値 (不正エスケープなら None)、
    /// `raw` は生文字列、`substs` は `${...}` の式。
    TaggedTemplate {
        tag: Box<Expr>,
        cooked: Vec<Option<JsString>>,
        raw: Vec<String>,
        substs: Vec<Expr>,
    },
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
        /// `async function` か。
        is_async: bool,
        /// arrow function か (lexical this/super/arguments を持つ)。
        is_arrow: bool,
        is_strict: bool,
    },
    /// アロー関数 (`(a, b) => { ... }` / `x => x * 2`)。
    Arrow {
        params: Vec<String>,
        body: Vec<Stmt>,
        /// `async (...) => ...` か。
        is_async: bool,
    },
    /// クラス弁E(`class {}` / `class Foo { ... }`)、E
    Class {
        name: String,
        heritage: Option<Box<Expr>>,
        constructor_params: Vec<String>,
        constructor_body: Vec<Stmt>,
        /// 明示的な `constructor` が書かれたか (false なら既定 constructor)。
        constructor_explicit: bool,
        methods: Vec<ClassMethod>,
        instance_fields: Vec<InstanceField>,
        static_elements: Vec<StaticElement>,
    },
    /// `yield expr` / `yield` (generator 内でのみ有効)。
    /// `delegate` が真なら `yield*` (別の反復子に委譲する)。
    Yield {
        value: Option<Box<Expr>>,
        delegate: bool,
    },
    /// `await expr` (async function 内で Promise の解決を待つ)。
    Await(Box<Expr>),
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
    /// `**` (べき乗)。BigInt では負の指数が RangeError。
    Pow,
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
    /// `&`
    BitAnd,
    /// `|`
    BitOr,
    /// `^`
    BitXor,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `>>>`
    UShr,
    /// `x instanceof F` (プロトタイプ連鎖の所属判定)
    Instanceof,
    /// `k in obj` (プロパティ存在判定)
    In,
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
    /// `void` (常に undefined を返す。副作用のため式は評価する)
    Void,
    /// `delete o.p` / `delete a[i]` (結果は真偽値)
    Delete,
    /// `+x` (数値への変換)
    Plus,
    /// `~x`
    BitNot,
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
    /// `...expr` (オブジェクトの展開。後のキーが勝つ)
    Spread(Expr),
    /// `get name() { ... }` / `set name(v) { ... }`
    Accessor {
        is_get: bool,
        key: String,
        computed: bool,
        key_expr: Option<Expr>,
        value: Expr,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum TemplatePart {
    Str(JsString),
            /// `${expr}`
    Expr(Expr),
}
