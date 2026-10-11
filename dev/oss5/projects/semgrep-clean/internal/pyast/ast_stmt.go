package pyast

// --- statements --------------------------------------------------------

// FuncDef is "def name(params) -> ret: body". Decorators holds the decorator
// expressions that preceded it, if any.
type FuncDef struct {
	Name       string
	Params     []Param
	Body       []Stmt
	Decorators []Expr
	Span
}

func (*FuncDef) stmtNode() {}

// Param is one formal parameter. Star records the "*" or "**" spelling.
type Param struct {
	Name    string
	Default Expr
	Star    Star
}

// Return is "return value"; Value is nil for a bare return.
type Return struct {
	Value Expr
	Span
}

func (*Return) stmtNode() {}

// Assign is "targets = value", including annotated forms, where the annotation
// is dropped: "x: int = 1" is kept as an assignment of 1 to x.
type Assign struct {
	Targets []Expr
	Value   Expr
	Span
}

func (*Assign) stmtNode() {}

// AugAssign is "target op= value".
type AugAssign struct {
	Op            string
	Target, Value Expr
	Span
}

func (*AugAssign) stmtNode() {}

// ExprStmt is a lone expression.
type ExprStmt struct {
	Value Expr
	Span
}

func (*ExprStmt) stmtNode() {}

// If is "if test: body [elif ...] [else: orelse]"; elif is nested in Else.
type If struct {
	Test Expr
	Body []Stmt
	Else []Stmt
	Span
}

func (*If) stmtNode() {}

// For is "for target in iter: body [else: orelse]".
type For struct {
	Target Expr
	Iter   Expr
	Body   []Stmt
	Else   []Stmt
	Span
}

func (*For) stmtNode() {}

// While is "while test: body [else: orelse]".
type While struct {
	Test Expr
	Body []Stmt
	Else []Stmt
	Span
}

func (*While) stmtNode() {}

// WithItem is one "value as target" clause of a with statement; Target is nil
// when there is no "as" part.
type WithItem struct {
	Value  Expr
	Target Expr
}

// With is "with a as b, c as d: body".
type With struct {
	Items []WithItem
	Body  []Stmt
	Span
}

func (*With) stmtNode() {}

// Except is one "except Type as name:" handler.
type Except struct {
	Type Expr
	Name string
	Body []Stmt
}

// Try is "try: body except ...: ... else: ... finally: ...".
type Try struct {
	Body     []Stmt
	Handlers []Except
	Else     []Stmt
	Finally  []Stmt
	Span
}

func (*Try) stmtNode() {}

// Raise is "raise exc from cause"; nil parts are allowed.
type Raise struct {
	Exc  Expr
	From Expr
	Span
}

func (*Raise) stmtNode() {}

// Assert is "assert test, msg".
type Assert struct {
	Test Expr
	Msg  Expr
	Span
}

func (*Assert) stmtNode() {}

// Del is "del targets".
type Del struct {
	Targets []Expr
	Span
}

func (*Del) stmtNode() {}

// Import is "import a, b.c as d"; Names holds dotted names as written.
type Import struct {
	Names []string
	Span
}

func (*Import) stmtNode() {}

// ImportFrom is "from module import a, b".
type ImportFrom struct {
	Module string
	Names  []string
	Span
}

func (*ImportFrom) stmtNode() {}

// ClassDef is "class Name: body" (bases are kept as expressions).
type ClassDef struct {
	Name  string
	Bases []Expr
	Body  []Stmt
	Span
}

func (*ClassDef) stmtNode() {}

// Global is "global names" / nonlocal.
type Global struct {
	Names []string
	Span
}

func (*Global) stmtNode() {}

// Simple is a keyword-only statement: "pass", "break", "continue".
type Simple struct {
	Kind string
	Span
}

func (*Simple) stmtNode() {}
