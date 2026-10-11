//! Arena-allocated AST for the `oxcmini` JavaScript subset.
//!
//! Every node carries a [`Span`] (byte range + 1-based line/column) and child
//! pointers are plain arena references (`&'a T`), never `Box`. That keeps the
//! node sizes small and makes "free the arena, free the whole tree" work:
//! the parser never allocates through the global allocator for AST nodes.
//!
//! Line/column convention: `line` and `col` are 1-based and `col` counts
//! Unicode scalar values (chars) from the start of the line, not bytes.

use std::fmt;

/// A source span: byte range plus the human readable position of its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Span {
    /// Byte offset of the first byte of the node (0-based).
    pub start: u32,
    /// Byte offset one past the last byte of the node.
    pub end: u32,
    /// 1-based line of `start`.
    pub line: u32,
    /// 1-based column of `start`, counted in chars.
    pub col: u32,
}

impl Span {
    /// A placeholder span, used where a node has no meaningful location.
    pub const DUMMY: Span = Span { start: 0, end: 0, line: 0, col: 0 };

    /// Builds a span from its parts.
    pub fn new(start: u32, end: u32, line: u32, col: u32) -> Self {
        Span { start, end, line, col }
    }

    /// Smallest span covering both `self` and `other`.
    ///
    /// The line/column of the earlier start offset wins.
    pub fn merge(self, other: Span) -> Span {
        let (lo, hi) = if self.start <= other.start { (self, other) } else { (other, self) };
        Span { start: lo.start, end: hi.end.max(lo.end), line: lo.line, col: lo.col }
    }

    /// Length in bytes.
    pub fn len(&self) -> u32 {
        self.end.saturating_sub(self.start)
    }

    /// Whether the span is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Text of the span inside `source` (panics if the span was built for
    /// another source buffer).
    pub fn text<'s>(&self, source: &'s str) -> &'s str {
        &source[self.start as usize..self.end as usize]
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// A parsed program: the top level statement list.
#[derive(Debug, Clone)]
pub struct Program<'a> {
    /// Top level statements, in source order.
    pub body: &'a [Stmt<'a>],
    /// Span covering the whole program.
    pub span: Span,
}

// ---------------------------------------------------------------------------
// Statements
// ---------------------------------------------------------------------------

/// Variable declaration flavour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclKind {
    /// `var`
    Var,
    /// `let`
    Let,
    /// `const`
    Const,
}

impl DeclKind {
    /// Keyword spelling.
    pub fn as_str(&self) -> &'static str {
        match self {
            DeclKind::Var => "var",
            DeclKind::Let => "let",
            DeclKind::Const => "const",
        }
    }
}

/// Identifier reference in the source (already interned into the arena).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ident<'a> {
    /// Name, copied out of the source into the arena.
    pub name: &'a str,
    /// Span of the identifier.
    pub span: Span,
}

/// One `name = init` pair of a variable declaration.
#[derive(Debug, Clone, Copy)]
pub struct Declarator<'a> {
    /// Declared name.
    pub name: Ident<'a>,
    /// Initializer expression, if any.
    pub init: Option<&'a Expr<'a>>,
    /// Span from the name through the end of the initializer.
    pub span: Span,
}

/// `let x = 1, y = 2;`
#[derive(Debug, Clone, Copy)]
pub struct VarDecl<'a> {
    /// `var` / `let` / `const`.
    pub kind: DeclKind,
    /// Declarators (one per comma).
    pub decls: &'a [Declarator<'a>],
    /// Span from the keyword through the last declarator.
    pub span: Span,
}

/// A block: `{ ... }`.
#[derive(Debug, Clone, Copy)]
pub struct BlockStmt<'a> {
    /// Statements inside the block.
    pub body: &'a [Stmt<'a>],
    /// Span including the braces.
    pub span: Span,
}

/// Function shape shared by declarations, expressions and methods.
#[derive(Debug, Clone, Copy)]
pub struct Function<'a> {
    /// Name, when the function has one.
    pub id: Option<Ident<'a>>,
    /// Parameter list (identifiers only, no defaults / destructuring).
    pub params: &'a [Ident<'a>],
    /// Body statements.
    pub body: BlockStmt<'a>,
    /// `async function`
    pub r#async: bool,
    /// `function*`
    pub generator: bool,
    /// Span from `function` (or the name) to the closing brace.
    pub span: Span,
}

/// `class A extends B { ... }` declaration.
#[derive(Debug, Clone, Copy)]
pub struct ClassDecl<'a> {
    /// Class name.
    pub id: Ident<'a>,
    /// `extends` clause, if any.
    pub super_class: Option<&'a Expr<'a>>,
    /// Class body members.
    pub body: &'a [ClassMember<'a>],
    /// Span from `class` to the closing brace.
    pub span: Span,
}

/// Kind of class member.
#[derive(Debug, Clone, Copy)]
pub enum ClassMemberKind<'a> {
    /// `name(params) { ... }`, `constructor(params) { ... }`, `async`/`*` variants.
    Method {
        /// Member key.
        key: PropertyKey<'a>,
        /// Parameter list.
        params: &'a [Ident<'a>],
        /// Body statements.
        body: BlockStmt<'a>,
        /// `async` method.
        r#async: bool,
        /// `*` generator method.
        generator: bool,
        /// Which syntactic flavour of method this is.
        kind: MethodKind,
    },
    /// `name = value;` / `name;`
    Property {
        /// Member key.
        key: PropertyKey<'a>,
        /// Initializer, if any.
        value: Option<&'a Expr<'a>>,
    },
}

/// Flavour of a class method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodKind {
    /// `constructor`
    Constructor,
    /// Ordinary method.
    Method,
}

/// One class member plus its modifiers.
#[derive(Debug, Clone, Copy)]
pub struct ClassMember<'a> {
    /// Method or property.
    pub kind: ClassMemberKind<'a>,
    /// Span of the member.
    pub span: Span,
    /// `static` member.
    pub is_static: bool,
}

impl<'a> ClassMember<'a> {
    /// Member key, whichever kind.
    pub fn key(&self) -> &PropertyKey<'a> {
        match &self.kind {
            ClassMemberKind::Method { key, .. } => key,
            ClassMemberKind::Property { key, .. } => key,
        }
    }
}

/// Property / member key.
#[derive(Debug, Clone, Copy)]
pub enum PropertyKey<'a> {
    /// `foo`
    Ident(Ident<'a>),
    /// `'foo'`
    Str(&'a str, Span),
    /// `42`
    Number(f64, Span),
}

impl<'a> PropertyKey<'a> {
    /// Static name of the key when it is an identifier-like key.
    pub fn name(&self) -> Option<&'a str> {
        match self {
            PropertyKey::Ident(i) => Some(i.name),
            PropertyKey::Str(s, _) => Some(s),
            PropertyKey::Number(_, _) => None,
        }
    }
}

/// `if (test) consequent else alternate`
#[derive(Debug, Clone, Copy)]
pub struct IfStmt<'a> {
    /// Condition.
    pub test: &'a Expr<'a>,
    /// `then` branch.
    pub consequent: &'a Stmt<'a>,
    /// `else` branch.
    pub alternate: Option<&'a Stmt<'a>>,
    /// Span from `if` to the end of the alternate (or consequent).
    pub span: Span,
}

/// Initializer of a `for` statement.
#[derive(Debug, Clone, Copy)]
pub enum ForInit<'a> {
    /// `let i = 0` / `var i = 0`
    Var(VarDecl<'a>),
    /// `i = 0`
    Expr(&'a Expr<'a>),
}

/// `for (init; test; update) body`
#[derive(Debug, Clone, Copy)]
pub struct ForStmt<'a> {
    /// Loop initializer.
    pub init: Option<ForInit<'a>>,
    /// Loop condition.
    pub test: Option<&'a Expr<'a>>,
    /// Update expression.
    pub update: Option<&'a Expr<'a>>,
    /// Loop body.
    pub body: &'a Stmt<'a>,
    /// Span from `for` to the end of the body.
    pub span: Span,
}

/// Left hand side of a `for ... in` statement.
#[derive(Debug, Clone, Copy)]
pub enum ForInTarget<'a> {
    /// `let key` / `var key`
    Var(VarDecl<'a>),
    /// `obj[key]`
    Expr(&'a Expr<'a>),
}

/// `for (left in right) body`
#[derive(Debug, Clone, Copy)]
pub struct ForInStmt<'a> {
    /// Binding target.
    pub left: ForInTarget<'a>,
    /// Object being iterated.
    pub right: &'a Expr<'a>,
    /// Loop body.
    pub body: &'a Stmt<'a>,
    /// Span from `for` to the end of the body.
    pub span: Span,
}

/// `while (test) body`
#[derive(Debug, Clone, Copy)]
pub struct WhileStmt<'a> {
    /// Condition.
    pub test: &'a Expr<'a>,
    /// Loop body.
    pub body: &'a Stmt<'a>,
    /// Span from `while` to the end of the body.
    pub span: Span,
}

/// A statement of the supported subset.
#[derive(Debug, Clone, Copy)]
pub enum Stmt<'a> {
    /// `expr;`
    Expr {
        /// Expression.
        expr: &'a Expr<'a>,
        /// Span of the statement.
        span: Span,
    },
    /// `let x = 1;`
    Var(VarDecl<'a>),
    /// `function f() {}`
    Function(Function<'a>),
    /// `class A {}`
    Class(ClassDecl<'a>),
    /// `if (...) ... else ...`
    If(IfStmt<'a>),
    /// `for (...) ...`
    For(ForStmt<'a>),
    /// `for (...) ...`
    ForIn(ForInStmt<'a>),
    /// `while (...) ...`
    While(WhileStmt<'a>),
    /// `return expr;`
    Return {
        /// Returned expression, if any.
        value: Option<&'a Expr<'a>>,
        /// Span of the statement.
        span: Span,
    },
    /// `{ ... }`
    Block(BlockStmt<'a>),
    /// `debugger;`
    Debugger(Span),
    /// `break;`
    Break(Span),
    /// `continue;`
    Continue(Span),
    /// `;`
    Empty(Span),
}

impl<'a> Stmt<'a> {
    /// Span of the statement.
    pub fn span(&self) -> Span {
        match self {
            Stmt::Expr { span, .. } => *span,
            Stmt::Var(v) => v.span,
            Stmt::Function(f) => f.span,
            Stmt::Class(c) => c.span,
            Stmt::If(i) => i.span,
            Stmt::For(f) => f.span,
            Stmt::ForIn(f) => f.span,
            Stmt::While(w) => w.span,
            Stmt::Return { span, .. } => *span,
            Stmt::Block(b) => b.span,
            Stmt::Debugger(s) => *s,
            Stmt::Break(s) => *s,
            Stmt::Continue(s) => *s,
            Stmt::Empty(s) => *s,
        }
    }
}

// ---------------------------------------------------------------------------
// Expressions
// ---------------------------------------------------------------------------

/// Binary operators (arithmetic / comparison / bitwise).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Mod,
    /// `**`
    Pow,
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `===`
    StrictEq,
    /// `!==`
    StrictNe,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `>>>`
    UShr,
    /// `|`
    BitOr,
    /// `^`
    BitXor,
    /// `&`
    BitAnd,
    /// `in`
    In,
    /// `instanceof`
    Instanceof,
}

impl BinaryOp {
    /// Operator spelling.
    pub fn as_str(&self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Mod => "%",
            BinaryOp::Pow => "**",
            BinaryOp::Eq => "==",
            BinaryOp::Ne => "!=",
            BinaryOp::StrictEq => "===",
            BinaryOp::StrictNe => "!==",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::Shl => "<<",
            BinaryOp::Shr => ">>",
            BinaryOp::UShr => ">>>",
            BinaryOp::BitOr => "|",
            BinaryOp::BitXor => "^",
            BinaryOp::BitAnd => "&",
            BinaryOp::In => "in",
            BinaryOp::Instanceof => "instanceof",
        }
    }

    /// Whether the operator is one of the loose/strict equality family.
    pub fn is_equality(&self) -> bool {
        matches!(self, BinaryOp::Eq | BinaryOp::Ne | BinaryOp::StrictEq | BinaryOp::StrictNe)
    }
}

/// Short-circuiting binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicalOp {
    /// `&&`
    And,
    /// `||`
    Or,
    /// `??`
    Nullish,
}

impl LogicalOp {
    /// Operator spelling.
    pub fn as_str(&self) -> &'static str {
        match self {
            LogicalOp::And => "&&",
            LogicalOp::Or => "||",
            LogicalOp::Nullish => "??",
        }
    }
}

/// Unary prefix operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    /// `!`
    Not,
    /// unary `-`
    Neg,
    /// unary `+`
    Plus,
    /// `~`
    BitNot,
    /// `typeof`
    Typeof,
    /// `void`
    Void,
    /// `delete`
    Delete,
}

impl UnaryOp {
    /// Operator spelling.
    pub fn as_str(&self) -> &'static str {
        match self {
            UnaryOp::Not => "!",
            UnaryOp::Neg => "-",
            UnaryOp::Plus => "+",
            UnaryOp::BitNot => "~",
            UnaryOp::Typeof => "typeof",
            UnaryOp::Void => "void",
            UnaryOp::Delete => "delete",
        }
    }
}

/// Assignment operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    /// `=`
    Assign,
    /// `+=`
    Add,
    /// `-=`
    Sub,
    /// `*=`
    Mul,
    /// `/=`
    Div,
    /// `%=`
    Mod,
    /// `**=`
    Pow,
    /// `<<=`
    Shl,
    /// `>>=`
    Shr,
    /// `>>>=`
    UShr,
    /// `|=`
    BitOr,
    /// `^=`
    BitXor,
    /// `&=`
    BitAnd,
    /// `&&=`
    And,
    /// `||=`
    Or,
    /// `??=`
    Nullish,
}

impl AssignOp {
    /// Operator spelling.
    pub fn as_str(&self) -> &'static str {
        match self {
            AssignOp::Assign => "=",
            AssignOp::Add => "+=",
            AssignOp::Sub => "-=",
            AssignOp::Mul => "*=",
            AssignOp::Div => "/=",
            AssignOp::Mod => "%=",
            AssignOp::Pow => "**=",
            AssignOp::Shl => "<<=",
            AssignOp::Shr => ">>=",
            AssignOp::UShr => ">>>=",
            AssignOp::BitOr => "|=",
            AssignOp::BitXor => "^=",
            AssignOp::BitAnd => "&=",
            AssignOp::And => "&&=",
            AssignOp::Or => "||=",
            AssignOp::Nullish => "??=",
        }
    }

    /// Whether the operator reads the target before writing it.
    pub fn is_compound(&self) -> bool {
        !matches!(self, AssignOp::Assign)
    }
}

/// Numeric literal.
#[derive(Debug, Clone, Copy)]
pub struct NumberLit {
    /// Decoded value.
    pub value: f64,
    /// Span of the literal.
    pub span: Span,
}

/// String literal.
#[derive(Debug, Clone, Copy)]
pub struct StrLit<'a> {
    /// Decoded value, interned in the arena.
    pub value: &'a str,
    /// Span including the quotes.
    pub span: Span,
}

/// Boolean literal.
#[derive(Debug, Clone, Copy)]
pub struct BoolLit {
    /// Value.
    pub value: bool,
    /// Span.
    pub span: Span,
}

/// Array literal.
#[derive(Debug, Clone, Copy)]
pub struct ArrayExpr<'a> {
    /// Elements; `None` marks a hole (`[1, , 2]`).
    pub elements: &'a [Option<&'a Expr<'a>>],
    /// Span including the brackets.
    pub span: Span,
}

/// One entry of an object literal.
#[derive(Debug, Clone, Copy)]
pub struct Property<'a> {
    /// Key (`DUMMY` for spreads).
    pub key: PropertyKey<'a>,
    /// Value expression.
    pub value: Option<&'a Expr<'a>>,
    /// Span of the whole entry.
    pub span: Span,
    /// `{ x }` shorthand.
    pub shorthand: bool,
    /// `{ x() {} }` method shorthand.
    pub method: bool,
    /// `{ ...x }` spread entry.
    pub spread: bool,
}

/// Object literal.
#[derive(Debug, Clone, Copy)]
pub struct ObjectExpr<'a> {
    /// Entries in source order.
    pub properties: &'a [Property<'a>],
    /// Span including the braces.
    pub span: Span,
}

/// Prefix unary expression.
#[derive(Debug, Clone, Copy)]
pub struct UnaryExpr<'a> {
    /// Operator.
    pub op: UnaryOp,
    /// Operand.
    pub argument: &'a Expr<'a>,
    /// Span from the operator to the end of the operand.
    pub span: Span,
}

/// `++x` / `x--`
#[derive(Debug, Clone, Copy)]
pub struct UpdateExpr<'a> {
    /// Operator.
    pub op: UpdateOp,
    /// Operand.
    pub argument: &'a Expr<'a>,
    /// Prefix (`++x`) or postfix (`x++`).
    pub prefix: bool,
    /// Span from the operator to the end of the operand.
    pub span: Span,
}

/// `++` / `--`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateOp {
    /// `++`
    Inc,
    /// `--`
    Dec,
}

impl UpdateOp {
    /// Operator spelling.
    pub fn as_str(&self) -> &'static str {
        match self {
            UpdateOp::Inc => "++",
            UpdateOp::Dec => "--",
        }
    }
}

/// `a + b`
#[derive(Debug, Clone, Copy)]
pub struct BinaryExpr<'a> {
    /// Left operand.
    pub left: &'a Expr<'a>,
    /// Operator.
    pub op: BinaryOp,
    /// Right operand.
    pub right: &'a Expr<'a>,
    /// Span of the operator itself (useful for "unexpected operator" style
    /// diagnostics).
    pub op_span: Span,
    /// Span of the whole expression.
    pub span: Span,
}

/// `a && b`
#[derive(Debug, Clone, Copy)]
pub struct LogicalExpr<'a> {
    /// Left operand.
    pub left: &'a Expr<'a>,
    /// Operator.
    pub op: LogicalOp,
    /// Right operand.
    pub right: &'a Expr<'a>,
    /// Span of the whole expression.
    pub span: Span,
}

/// `a = b`, `a += b`, ...
#[derive(Debug, Clone, Copy)]
pub struct AssignExpr<'a> {
    /// Assignment target.
    pub target: &'a Expr<'a>,
    /// Operator.
    pub op: AssignOp,
    /// Value expression.
    pub value: &'a Expr<'a>,
    /// Span of the whole expression.
    pub span: Span,
}

/// `a ? b : c`
#[derive(Debug, Clone, Copy)]
pub struct CondExpr<'a> {
    /// Condition.
    pub test: &'a Expr<'a>,
    /// Consequent.
    pub consequent: &'a Expr<'a>,
    /// Alternate.
    pub alternate: &'a Expr<'a>,
    /// Span of the whole expression.
    pub span: Span,
}

/// `f(a, b)`
#[derive(Debug, Clone, Copy)]
pub struct CallExpr<'a> {
    /// Callee.
    pub callee: &'a Expr<'a>,
    /// Arguments (`...x` is kept as a spread element).
    pub arguments: &'a [Expr<'a>],
    /// Whether this is `a?.(...)`.
    pub optional: bool,
    /// Span from the callee start to the closing paren.
    pub span: Span,
}

/// `new C(a, b)`
#[derive(Debug, Clone, Copy)]
pub struct NewExpr<'a> {
    /// Constructor expression.
    pub callee: &'a Expr<'a>,
    /// Arguments (empty when the call parens are omitted).
    pub arguments: &'a [Expr<'a>],
    /// Span from `new` to the closing paren.
    pub span: Span,
}

/// `a.b` / `a[b]`
#[derive(Debug, Clone, Copy)]
pub struct MemberExpr<'a> {
    /// Object.
    pub object: &'a Expr<'a>,
    /// Property: computed index or a literal key.
    pub property: MemberProp<'a>,
    /// Whether the object is optional (`a?.b`).
    pub optional: bool,
    /// Span of the whole expression.
    pub span: Span,
}

/// Property of a [`MemberExpr`].
#[derive(Debug, Clone, Copy)]
pub enum MemberProp<'a> {
    /// `[expr]`
    Computed(&'a Expr<'a>),
    /// `.name`
    Ident(Ident<'a>),
}

/// `...x` inside a call or array literal.
#[derive(Debug, Clone, Copy)]
pub struct SpreadElement<'a> {
    /// Spread expression.
    pub argument: &'a Expr<'a>,
    /// Span including the dots.
    pub span: Span,
}

/// Arrow function.
#[derive(Debug, Clone, Copy)]
pub struct ArrowExpr<'a> {
    /// Parameter list.
    pub params: &'a [Ident<'a>],
    /// Body: either a block or a single expression.
    pub body: ArrowBody<'a>,
    /// `async` arrow.
    pub r#async: bool,
    /// Span from the first parameter to the end of the body.
    pub span: Span,
}

/// Body of an [`ArrowExpr`].
#[derive(Debug, Clone, Copy)]
pub enum ArrowBody<'a> {
    /// `=> { ... }`
    Block(BlockStmt<'a>),
    /// `=> expr`
    Expr(&'a Expr<'a>),
}

/// Class expression.
#[derive(Debug, Clone, Copy)]
pub struct ClassExpr<'a> {
    /// Optional name, usable inside the class body only.
    pub id: Option<Ident<'a>>,
    /// `extends` clause.
    pub super_class: Option<&'a Expr<'a>>,
    /// Class body members.
    pub body: &'a [ClassMember<'a>],
    /// Span from `class` to the closing brace.
    pub span: Span,
}

/// An expression of the supported subset.
#[derive(Debug, Clone, Copy)]
pub enum Expr<'a> {
    /// `foo`
    Ident(Ident<'a>),
    /// `1`, `1.5`, `0x10`
    Number(NumberLit),
    /// `'foo'`
    Str(StrLit<'a>),
    /// `true` / `false`
    Bool(BoolLit),
    /// `null`
    Null(Span),
    /// `this`
    This(Span),
    /// `[1, 2]`
    Array(ArrayExpr<'a>),
    /// `{ a: 1 }`
    Object(ObjectExpr<'a>),
    /// `function () {}`
    Function(Function<'a>),
    /// `(a) => a`
    Arrow(ArrowExpr<'a>),
    /// `class {}`
    Class(ClassExpr<'a>),
    /// `!x`
    Unary(UnaryExpr<'a>),
    /// `x++`
    Update(UpdateExpr<'a>),
    /// `a + b`
    Binary(BinaryExpr<'a>),
    /// `a && b`
    Logical(LogicalExpr<'a>),
    /// `a = b`
    Assign(AssignExpr<'a>),
    /// `a ? b : c`
    Cond(CondExpr<'a>),
    /// `f(x)`
    Call(CallExpr<'a>),
    /// `new F(x)`
    New(NewExpr<'a>),
    /// `a.b`
    Member(MemberExpr<'a>),
    /// `...x`
    Spread(SpreadElement<'a>),
    /// `a, b`
    Sequence {
        /// Elements.
        items: &'a [Expr<'a>],
        /// Span of the whole expression.
        span: Span,
    },
}

impl<'a> Expr<'a> {
    /// Span of the expression.
    pub fn span(&self) -> Span {
        match self {
            Expr::Ident(i) => i.span,
            Expr::Number(n) => n.span,
            Expr::Str(s) => s.span,
            Expr::Bool(b) => b.span,
            Expr::Null(s) => *s,
            Expr::This(s) => *s,
            Expr::Array(a) => a.span,
            Expr::Object(o) => o.span,
            Expr::Function(f) => f.span,
            Expr::Arrow(a) => a.span,
            Expr::Class(c) => c.span,
            Expr::Unary(u) => u.span,
            Expr::Update(u) => u.span,
            Expr::Binary(b) => b.span,
            Expr::Logical(l) => l.span,
            Expr::Assign(a) => a.span,
            Expr::Cond(c) => c.span,
            Expr::Call(c) => c.span,
            Expr::New(n) => n.span,
            Expr::Member(m) => m.span,
            Expr::Spread(s) => s.span,
            Expr::Sequence { span, .. } => *span,
        }
    }

    /// Whether the expression can be used as an assignment target.
    pub fn is_simple_target(&self) -> bool {
        matches!(self, Expr::Ident(_) | Expr::Member(_))
    }
}
