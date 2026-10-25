package pyast_test

import (
	"strings"
	"testing"

	"lunalabs.projects/software/oss5/semgrepclean/internal/pyast"
	"lunalabs.projects/software/oss5/semgrepclean/internal/pyparse"
)

// mustFile parses src or fails.
func mustFile(t *testing.T, src string) *pyast.File {
	t.Helper()
	res := pyparse.Parse("t.py", src)
	if res.Failed() {
		t.Fatalf("parse(%q): %s", src, res.Errors[0])
	}
	return res.File
}

func mustExpr(t *testing.T, src string) pyast.Expr {
	t.Helper()
	f := mustFile(t, src+"\n")
	if len(f.Body) != 1 {
		t.Fatalf("parse(%q): %d statements", src, len(f.Body))
	}
	st, ok := f.Body[0].(*pyast.ExprStmt)
	if !ok {
		t.Fatalf("parse(%q): body[0] is %T, not an expression statement", src, f.Body[0])
	}
	return st.Value
}

func mustStmt(t *testing.T, src string) pyast.Stmt {
	t.Helper()
	f := mustFile(t, src+"\n")
	return f.Body[0]
}

// --- printing -----------------------------------------------------------

func TestPrintEveryExpressionKind(t *testing.T) {
	cases := []struct{ src, want string }{
		{"x", "x"},
		{"True", "True"},
		{"1", "1"},
		{"1.5e-3", "1.5e-3"},
		{`'a'`, `"a"`},
		{`'a' 'b'`, `"ab"`},
		{"a + b", "a + b"},
		{"a and b", "a and b"},
		{"a | b", "a | b"},
		{"a ** b", "a ** b"},
		{"a < b", "a < b"},
		{"a is not b", "a is not b"},
		{"not x", "not x"},
		{"-x", "-x"},
		{"x.y", "x.y"},
		{"x[0]", "x[0]"},
		{"f(a, b=1, *c, **d)", "f(a, b=1, *c, **d)"},
		{"[1, 2]", "[1, 2]"},
		{"{1, 2}", "{1, 2}"},
		{`{'a': 1}`, `{"a": 1}`},
		{"(1, 2)", "(1, 2)"},
		{"(1,)", "(1,)"},
		{"a if b else c", "a if b else c"},
		{"...", "..."},
	}
	for _, c := range cases {
		if s := pyast.Print(mustExpr(t, c.src)); s != c.want {
			t.Errorf("Print(parse(%q)) = %s, want %s", c.src, s, c.want)
		}
	}
}

func TestPrintParenthesisesByPrecedence(t *testing.T) {
	cases := []struct{ src, want string }{
		{"(a + b) * c", "(a + b) * c"},
		{"a + b * c", "a + b * c"},
		{"(a + b) + c", "a + b + c"},
		{"a - (b - c)", "a - (b - c)"},
		{"-(a + b)", "-(a + b)"},
		{"(a or b) and c", "(a or b) and c"},
		{"not (a and b)", "not (a and b)"},
		{"(a if b else c) + d", "(a if b else c) + d"},
		{"(a + b).c", "(a + b).c"},
		{"2 ** 3 ** 4", "2 ** 3 ** 4"},
		{"(2 ** 3) ** 4", "(2 ** 3) ** 4"},
		{"~a + b", "~a + b"},
	}
	for _, c := range cases {
		if s := pyast.Print(mustExpr(t, c.src)); s != c.want {
			t.Errorf("Print(parse(%q)) = %s, want %s", c.src, s, c.want)
		}
	}
}

func TestPrintEscapesNonASCII(t *testing.T) {
	// The output of this tool is ASCII only, so a string literal is quoted
	// with every rune outside printable ASCII escaped.
	cases := []struct{ src, want string }{
		{`"a\u00e9b\tc"`, `"a\u00e9b\u0009c"`},
		{`"quote\"back\\slash"`, `"quote\"back\\slash"`},
		{`"bell\a"`, `"bell\u0007"`},
	}
	for _, c := range cases {
		if s := pyast.Print(mustExpr(t, c.src)); s != c.want {
			t.Errorf("Print(parse(%q)) = %s, want %s", c.src, s, c.want)
		}
	}
}

func TestPrintStmt(t *testing.T) {
	cases := []struct{ src, want string }{
		{"x = 1", "x = 1"},
		{"a, b = 1, 2", "(a, b) = (1, 2)"},
		{"x += 1", "x += 1"},
		{"return", "return"},
		{"return x", "return x"},
		{"pass", "pass"},
		{"break", "break"},
		{"continue", "continue"},
		{"import a, b", "import a, b"},
		{"from a import b", "from a import b"},
		{"def f(a):\n    pass", "def f(a):"},
		{"def f(a, b):\n    pass", "def f(a, b):"},
		{"if x:\n    pass", "if x:"},
		{"for i in x:\n    pass", "for i in x:"},
		{"while x:\n    pass", "while x:"},
		{"class C:\n    pass", "class C:"},
	}
	for _, c := range cases {
		if s := pyast.PrintStmt(mustStmt(t, c.src)); s != c.want {
			t.Errorf("PrintStmt(parse(%q)) = %q, want %q", c.src, s, c.want)
		}
	}
}

func TestPrintStmtOfAnUnsupportedFormIsTagged(t *testing.T) {
	// A form PrintStmt does not render is tagged with its type rather than
	// silently printed as nothing.
	f := mustFile(t, "assert x\n")
	got := pyast.PrintStmt(f.Body[0])
	if !strings.HasPrefix(got, "<stmt ") {
		t.Errorf("PrintStmt = %q", got)
	}
}

func TestStrValueJoinsParts(t *testing.T) {
	s, ok := mustExpr(t, `'a' 'b' 'c'`).(*pyast.Str)
	if !ok {
		t.Fatalf("body is %T", s)
	}
	if len(s.Parts) != 3 || s.Value() != "abc" {
		t.Errorf("parts = %v, value = %q", s.Parts, s.Value())
	}
}

// --- equality -----------------------------------------------------------

func TestEqualIgnoresSpansButNotLiterals(t *testing.T) {
	a, b := mustExpr(t, "1 + 2"), mustExpr(t, "1 + 2")
	if !pyast.Equal(a, b) {
		t.Error("Equal(1 + 2, 1 + 2) = false")
	}
	if pyast.Equal(mustExpr(t, "a + b"), mustExpr(t, "a + c")) {
		t.Error("Equal(a + b, a + c) = true")
	}
	if pyast.Equal(mustExpr(t, `"1"`), mustExpr(t, "1")) {
		t.Error(`Equal("1", 1) = true`)
	}
	if pyast.Equal(mustExpr(t, "1"), mustExpr(t, "1.0")) {
		t.Error("Equal(1, 1.0) = true")
	}
	if pyast.Equal(mustExpr(t, "a + b"), mustExpr(t, "b + a")) {
		t.Error("Equal(a + b, b + a) = true")
	}
	if !pyast.Equal(mustExpr(t, "'x'"), mustExpr(t, `"x"`)) {
		t.Error(`Equal('x', "x") = false`)
	}
	if pyast.Equal(nil, mustExpr(t, "1")) || pyast.Equal(mustExpr(t, "1"), nil) {
		t.Error("Equal(nil, x) = true")
	}
	if !pyast.Equal(nil, nil) {
		t.Error("Equal(nil, nil) = false")
	}
	if pyast.Equal(mustExpr(t, "f(a, b=1)"), mustExpr(t, "f(a, b=2)")) {
		t.Error("a keyword argument value changed the match")
	}
	if pyast.Equal(mustExpr(t, "f(a)"), mustExpr(t, "f(a, b)")) {
		t.Error("an argument count changed the match")
	}
	if pyast.Equal(mustExpr(t, "a.b"), mustExpr(t, "a.c")) {
		t.Error("an attribute name changed the match")
	}
	if !pyast.Equal(mustExpr(t, "x[0]"), mustExpr(t, "x[0]")) {
		t.Error("Equal(x[0], x[0]) = false")
	}
	if pyast.Equal(mustExpr(t, "a == b"), mustExpr(t, "a != b")) {
		t.Error("a comparison operator changed the match")
	}
}

func TestEqualStmtCoversAssignmentOnly(t *testing.T) {
	if !pyast.EqualStmt(mustStmt(t, "x = 1"), mustStmt(t, "x = 1")) {
		t.Error("EqualStmt(x = 1, x = 1) = false")
	}
	if pyast.EqualStmt(mustStmt(t, "x = 1"), mustStmt(t, "x = 2")) {
		t.Error("EqualStmt(x = 1, x = 2) = true")
	}
	if !pyast.EqualStmt(mustStmt(t, "x, y = 1, 2"), mustStmt(t, "x, y = 1, 2")) {
		t.Error("a tuple assignment of the same shape must be equal")
	}
	if pyast.EqualStmt(mustStmt(t, "return 1"), mustStmt(t, "return 1")) {
		t.Error("EqualStmt must not claim a return equals an assignment")
	}
	if pyast.EqualStmt(mustStmt(t, "x = 1"), mustStmt(t, "x += 1")) {
		t.Error("an augmented assignment is not an assignment")
	}
}

// --- walking ------------------------------------------------------------

func TestWalkVisitsEveryNodeOnce(t *testing.T) {
	f := mustFile(t, "def f(a):\n    if a:\n        return g(a.b, 'x' + a)\n    return h(a)\n")
	var exprs, stmts int
	pyast.Walk(f, func(n pyast.SpanNode) {
		if _, ok := n.(pyast.Expr); ok {
			exprs++
		}
		if _, ok := n.(pyast.Stmt); ok {
			stmts++
		}
	})
	if exprs != 11 {
		t.Errorf("visited %d expressions, want 11", exprs)
	}
	if stmts != 4 {
		t.Errorf("visited %d statements, want 4", stmts)
	}
}

func TestVisitIsPreOrder(t *testing.T) {
	f := mustFile(t, "a + b\n")
	var order []string
	pyast.Visit(f, func(n pyast.SpanNode) {
		if e, ok := n.(pyast.Expr); ok {
			order = append(order, pyast.Print(e))
		}
	}, nil)
	if len(order) != 3 || order[0] != "a + b" {
		t.Fatalf("order = %v", order)
	}
}

func TestVisitLeaveRunsAfterTheSubtree(t *testing.T) {
	f := mustFile(t, "a + b\n")
	var enter, leave []string
	push := func(list *[]string) func(pyast.SpanNode) {
		return func(n pyast.SpanNode) {
			if e, ok := n.(pyast.Expr); ok {
				*list = append(*list, pyast.Print(e))
			}
		}
	}
	pyast.Visit(f, push(&enter), push(&leave))
	if len(enter) != 3 || len(leave) != 3 {
		t.Fatalf("enter = %v, leave = %v", enter, leave)
	}
	if enter[0] != "a + b" || leave[len(leave)-1] != "a + b" {
		t.Errorf("enter = %v, leave = %v", enter, leave)
	}
}

func TestWalkSkipsNilNodes(t *testing.T) {
	// A statement with no value must not stop a walk.
	f := mustFile(t, "return\n")
	n := 0
	pyast.Walk(f, func(_ pyast.SpanNode) { n++ })
	if n == 0 {
		t.Error("a bare return walked to nothing")
	}
}

func TestSubExprsAndStmts(t *testing.T) {
	f := mustFile(t, "def f():\n    return g(1)\n")
	// The call, its callee and its argument: three expressions.
	if got := len(pyast.SubExprs(f)); got != 3 {
		t.Errorf("SubExprs = %d, want 3", got)
	}
	stmts := pyast.Stmts(f)
	if len(stmts) != 2 {
		t.Fatalf("Stmts = %d, want 2 (the function and its return)", len(stmts))
	}
	if _, ok := stmts[0].(*pyast.FuncDef); !ok {
		t.Errorf("first statement is %T", stmts[0])
	}
}

func TestFileSpan(t *testing.T) {
	f := mustFile(t, "a\nb\nc\n")
	if f.SpanOf().Line != 1 || f.SpanOf().EndLine != 3 {
		t.Errorf("span = %+v", f.SpanOf())
	}
	if f.Path != "t.py" {
		t.Errorf("path = %q", f.Path)
	}
}

func TestSpanNodeInterfaceIsSatisfied(t *testing.T) {
	// Every node carries the promoted SpanOf, so a caller can treat them
	// uniformly. The interface assertion is compile time as well.
	var nodes []pyast.SpanNode = []pyast.SpanNode{
		&pyast.Ident{}, &pyast.Num{}, &pyast.Str{}, &pyast.BinOp{}, &pyast.Compare{},
		&pyast.Unary{}, &pyast.Attr{}, &pyast.Subscript{}, &pyast.Call{},
		&pyast.ListLiteral{}, &pyast.TupleLiteral{}, &pyast.DictLiteral{},
		&pyast.SetLiteral{}, &pyast.IfExp{}, &pyast.Ellipsis{},
		&pyast.FuncDef{}, &pyast.Return{}, &pyast.Assign{}, &pyast.AugAssign{},
		&pyast.ExprStmt{}, &pyast.If{}, &pyast.For{}, &pyast.While{}, &pyast.With{},
		&pyast.Try{}, &pyast.Raise{}, &pyast.Assert{}, &pyast.Del{}, &pyast.Import{},
		&pyast.ImportFrom{}, &pyast.ClassDef{}, &pyast.Global{}, &pyast.Simple{},
	}
	for _, n := range nodes {
		if n.SpanOf().Line != 0 {
			t.Errorf("%T has a non-zero span", n)
		}
	}
	if len(nodes) != 33 {
		t.Errorf("counted %d node kinds, want 33", len(nodes))
	}
}
