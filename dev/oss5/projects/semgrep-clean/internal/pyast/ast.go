// Package pyast defines the abstract syntax tree of the Python-like language
// subset that semgrepclean parses. Every node carries the line range it came
// from, because a finding is reported by line and because the matcher needs
// to answer "does this subtree equal that subtree" without positions.
//
// The tree is deliberately small: identifiers, literals, calls, attribute
// access, operators, containers, and the statements needed to shape a
// function body. Anything the subset cannot express is a parse error, not a
// silently ignored construct.
package pyast

// Span is the 1-based line range of a node. Col is the 1-based byte column of
// the first token; EndLine is the line of the last token, so a node that fits
// on one line has Line == EndLine.
type Span struct {
	Line    int
	EndLine int
	Col     int
}

// SpanOf returns the span. It is promoted into every node that embeds Span,
// which is what lets a caller treat nodes uniformly.
func (s Span) SpanOf() Span { return s }

// SpanNode is anything with a source span.
type SpanNode interface{ SpanOf() Span }

// Expr is an expression node. The unexported marker keeps implementations
// inside this module.
type Expr interface {
	SpanNode
	exprNode()
}

// Stmt is a statement node.
type Stmt interface {
	SpanNode
	stmtNode()
}

// File is one parsed source file.
type File struct {
	Span
	Path string
	Body []Stmt
}

// --- expressions -------------------------------------------------------

// Ident is a name. In a pattern source, a name that starts with '$' is a
// metavariable; the pattern layer interprets it there and only there.
type Ident struct {
	Name string
	Span
}

func (*Ident) exprNode() {}

// Num is a numeric literal. Lit is the literal text, so "1" and "1.0" stay
// different, the way source level matching needs.
type Num struct {
	Lit string
	Span
}

func (*Num) exprNode() {}

// Str is a string literal. Parts holds the pieces of an implicitly
// concatenated literal ("a" "b" -> ["a","b"]).
type Str struct {
	Parts []string
	Span
}

func (*Str) exprNode() {}

// Value is the concatenation of all parts.
func (s *Str) Value() string {
	out := ""
	for _, p := range s.Parts {
		out += p
	}
	return out
}

// BinOp is a binary operation, including string concatenation with '+',
// comparisons written as "and"/"or", arithmetic and boolean operators.
type BinOp struct {
	Op          string
	Left, Right Expr
	Span
}

func (*BinOp) exprNode() {}

// Compare is a single comparison. Chained comparisons are parsed as nested
// Compares, so "a < b < c" is Compare{Compare{a,<,b},<,c}.
type Compare struct {
	Op    string
	Left  Expr
	Right Expr
	Span
}

func (*Compare) exprNode() {}

// Unary is a prefix operator: "-x", "not x", "+x", "~x".
type Unary struct {
	Op      string
	Operand Expr
	Span
}

func (*Unary) exprNode() {}

// Attr is attribute access: Value.Name.
type Attr struct {
	Value Expr
	Attr  string
	Span
}

func (*Attr) exprNode() {}

// Subscript is Value[Index].
type Subscript struct {
	Value Expr
	Index Expr
	Span
}

func (*Subscript) exprNode() {}

// Star describes the "*" or "**" spelling of a call argument.
type Star int

// Argument star kinds.
const (
	StarNone Star = iota
	StarOne
	StarTwo
)

// Arg is one argument of a call. Name is set for a keyword argument, Value is
// the argument expression, Star records an unpacking prefix.
type Arg struct {
	Name  string
	Value Expr
	Star  Star
}

// Call is Func(Args...). Nil elements are not allowed in Args.
type Call struct {
	Func Expr
	Args []Arg
	Span
}

func (*Call) exprNode() {}

// ListLiteral is [a, b].
type ListLiteral struct {
	Elts []Expr
	Span
}

func (*ListLiteral) exprNode() {}

// TupleLiteral is (a, b) or the bare "a, b" of a return statement.
type TupleLiteral struct {
	Elts []Expr
	Span
}

func (*TupleLiteral) exprNode() {}

// DictLiteral is {k: v, ...}.
type DictLiteral struct {
	Keys   []Expr
	Values []Expr
	Span
}

func (*DictLiteral) exprNode() {}

// SetLiteral is {a, b}.
type SetLiteral struct {
	Elts []Expr
	Span
}

func (*SetLiteral) exprNode() {}

// IfExp is "body if test else orelse".
type IfExp struct {
	Body, Test, Else Expr
	Span
}

func (*IfExp) exprNode() {}

// Ellipsis is the "..." literal. It is how the pattern language spells its
// wildcard; in scanned code it carries no meaning.
type Ellipsis struct {
	Span
}

func (*Ellipsis) exprNode() {}
