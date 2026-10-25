package pyparse

import (
	"strings"
	"testing"

	"lunalabs.projects/software/oss5/semgrepclean/internal/pyast"
)

// --- dumpers (test only) ----------------------------------------------

func mustParse(t *testing.T, src string) *pyast.File {
	t.Helper()
	res := Parse("t.py", src)
	if res.Failed() {
		t.Fatalf("parse(%q) failed: %s", src, res.Errors[0])
	}
	return res.File
}

func mustExpr(t *testing.T, src string) pyast.Expr {
	t.Helper()
	res := Parse("t.py", src)
	if res.Failed() {
		t.Fatalf("parse(%q) failed: %s", src, res.Errors[0])
	}
	if len(res.File.Body) != 1 {
		t.Fatalf("parse(%q) produced %d statements", src, len(res.File.Body))
	}
	st, ok := res.File.Body[0].(*pyast.ExprStmt)
	if !ok {
		t.Fatalf("parse(%q): not an expression statement", src)
	}
	return st.Value
}

func dump(f *pyast.File) string {
	return "file{" + dumpStmts(f.Body) + "}"
}

func dumpStmts(list []pyast.Stmt) string {
	parts := make([]string, 0, len(list))
	for _, s := range list {
		parts = append(parts, dumpStmt(s))
	}
	return strings.Join(parts, " ")
}

func dumpStmt(s pyast.Stmt) string {
	switch t := s.(type) {
	case *pyast.ExprStmt:
		return "expr(" + mayExpr(t.Value) + ")"
	case *pyast.Return:
		return "return(" + mayExpr(t.Value) + ")"
	case *pyast.Assign:
		return "assign(" + dumpExprs(t.Targets) + " = " + mayExpr(t.Value) + ")"
	case *pyast.AugAssign:
		return "aug" + t.Op + "(" + pyast.Print(t.Target) + " " + pyast.Print(t.Value) + ")"
	case *pyast.FuncDef:
		return "def " + t.Name + "(" + dumpParams(t.Params) + "){" + dumpStmts(t.Body) + "}"
	case *pyast.ClassDef:
		return "class " + t.Name + "{" + dumpStmts(t.Body) + "}"
	case *pyast.If:
		out := "if " + pyast.Print(t.Test) + " {" + dumpStmts(t.Body) + "}"
		if t.Else != nil {
			out += " else {" + dumpStmts(t.Else) + "}"
		}
		return out
	case *pyast.For:
		return "for " + pyast.Print(t.Target) + " in " + pyast.Print(t.Iter) + " {" + dumpStmts(t.Body) + "}"
	case *pyast.While:
		out := "while " + pyast.Print(t.Test) + " {" + dumpStmts(t.Body) + "}"
		if t.Else != nil {
			out += " else {" + dumpStmts(t.Else) + "}"
		}
		return out
	case *pyast.Try:
		out := "try {" + dumpStmts(t.Body) + "}"
		for _, h := range t.Handlers {
			out += " except {" + dumpStmts(h.Body) + "}"
		}
		out += " finally {" + dumpStmts(t.Finally) + "}"
		return out
	case *pyast.With:
		return "with " + pyast.Print(t.Items[0].Value) + " {" + dumpStmts(t.Body) + "}"
	case *pyast.Simple:
		return t.Kind
	case *pyast.Import:
		return "import " + strings.Join(t.Names, ",")
	case *pyast.ImportFrom:
		return "from " + t.Module + " import " + strings.Join(t.Names, ",")
	case *pyast.Raise:
		return "raise(" + mayExpr(t.Exc) + ")"
	case *pyast.Del:
		return "del(" + dumpExprs(t.Targets) + ")"
	case *pyast.Global:
		return "global " + strings.Join(t.Names, ",")
	}
	return "<stmt>"
}

func dumpExprs(list []pyast.Expr) string {
	parts := make([]string, 0, len(list))
	for _, e := range list {
		parts = append(parts, pyast.Print(e))
	}
	return strings.Join(parts, ",")
}

func dumpParams(list []pyast.Param) string {
	parts := make([]string, 0, len(list))
	for _, p := range list {
		parts = append(parts, p.Name)
	}
	return strings.Join(parts, ",")
}

func mayExpr(e pyast.Expr) string {
	if e == nil {
		return ""
	}
	return pyast.Print(e)
}

// --- expressions -------------------------------------------------------

func TestParseExprTable(t *testing.T) {
	cases := []struct{ src, want string }{
		{"1", "1"},
		{"'abc'", `"abc"`},
		{"x", "x"},
		{"x.y", "x.y"},
		{"a.b.c", "a.b.c"},
		{"f()", "f()"},
		{"f(1)", "f(1)"},
		{"f(a, b)", "f(a, b)"},
		{"f(a=1, b=2)", "f(a=1, b=2)"},
		{"f(*a, **b)", "f(*a, **b)"},
		{"f(g(1), x.y)", "f(g(1), x.y)"},
		{"a + b", "a + b"},
		{`"a" + "b"`, `"a" + "b"`},
		{`"a" + user + "b"`, `"a" + user + "b"`},
		{"a * b + c", "a * b + c"},
		{"-x", "-x"},
		{"not x", "not x"},
		{"a and b", "a and b"},
		{"a == b", "a == b"},
		{"a != b", "a != b"},
		{"a < b <= c", "a < b <= c"},
		{"a in b", "a in b"},
		{"a is b", "a is b"},
		{"a not in b", "a not in b"},
		{"x[0]", "x[0]"},
		{"x[a][b]", "x[a][b]"},
		{"f(x)[0].y", "f(x)[0].y"},
		{"[1, 2]", "[1, 2]"},
		{"{1, 2}", "{1, 2}"},
		{"{'a': 1}", `{"a": 1}`},
		{"(1, 2)", "(1, 2)"},
		{"(1,)", "(1,)"},
		{"(1)", "1"},
		{"a if b else c", "a if b else c"},
		{"1 + 2 * 3 - 4 / 5", "1 + 2 * 3 - 4 / 5"},
		{"a % b", "a % b"},
		{"'a' 'b'", `"ab"`},
		{"f(a,) + g(1)", "f(a) + g(1)"},
		{"obj.method(a, b=2)", "obj.method(a, b=2)"},
		{"x.y.z(a).b", "x.y.z(a).b"},
	}
	for _, c := range cases {
		if got := pyast.Print(mustExpr(t, c.src)); got != c.want {
			t.Errorf("print(parse(%q)) = %s, want %s", c.src, got, c.want)
		}
	}
}

func TestParseExprPrecedenceAndParens(t *testing.T) {
	// Nested binary operations are parenthesised on print, so the canonical
	// text shows the grouping the parser chose.
	if got := pyast.Print(mustExpr(t, "(a + b) * c")); got != "(a + b) * c" {
		t.Errorf("got %s", got)
	}
	if got := pyast.Print(mustExpr(t, "a + b * c")); got != "a + b * c" {
		t.Errorf("got %s", got)
	}
	if got := pyast.Print(mustExpr(t, "-(a + b)")); got != "-(a + b)" {
		t.Errorf("got %s", got)
	}
}

func TestParseExprNodes(t *testing.T) {
	e := mustExpr(t, "os.path.join(a, 'x')")
	call, ok := e.(*pyast.Call)
	if !ok {
		t.Fatalf("got %T", e)
	}
	attr, ok := call.Func.(*pyast.Attr)
	if !ok {
		t.Fatalf("func is %T", call.Func)
	}
	if attr.Attr != "join" {
		t.Errorf("attr = %q", attr.Attr)
	}
	if pyast.Print(attr.Value) != "os.path" {
		t.Errorf("value = %s", pyast.Print(attr.Value))
	}
	if len(call.Args) != 2 || call.Args[1].Name != "" {
		t.Fatalf("args = %v", call.Args)
	}
}

// --- statements --------------------------------------------------------

func TestParseStatements(t *testing.T) {
	cases := []struct{ src, want string }{
		{"x = 1\n", "file{assign(x = 1)}"},
		{"x, y = 1, 2\n", "file{assign((x, y) = (1, 2))}"},
		{"a = b = 1\n", "file{assign(a,b = 1)}"},
		{"x += 1\n", "file{aug+=(x 1)}"},
		{"return 1\n", "file{return(1)}"},
		{"return\n", "file{return()}"},
		{"pass\n", "file{pass}"},
		{"import os, sys\n", "file{import os,sys}"},
		{"import os.path as p\n", "file{import p}"},
		{"from os import path\n", "file{from os import path}"},
		{"from os.path import join as j\n", "file{from os.path import j}"},
		{"from . import x\n", "file{from . import x}"},
		{"del x[0]\n", "file{del(x[0])}"},
		{"x: int = 1\n", "file{assign(x = 1)}"},
		{"x: int\n", "file{assign(x = )}"},
		{"@deco\ndef f():\n    pass\n", "file{def f(){pass}}"},
		{"async def f():\n    pass\n", "file{def f(){pass}}"},
		{"async for x in y:\n    pass\n", "file{for x in y {pass}}"},
		{"class C(Base):\n    pass\n", "file{class C{pass}}"},
		{"a = 1; b = 2\n", "file{assign(a = 1) assign(b = 2)}"},
		{"def f(a, b=1, *c, **d):\n    return a\n", "file{def f(a,b,c,d){return(a)}}"},
		{"if x: pass\n", "file{if x {pass}}"},
		{"if x:\n    a\nelif y:\n    b\nelse:\n    c\n",
			"file{if x {expr(a)} else {if y {expr(b)} else {expr(c)}}}"},
		{"try:\n    a\nexcept E:\n    b\nfinally:\n    c\n",
			"file{try {expr(a)} except {expr(b)} finally {expr(c)}}"},
		{"with open(f) as fh:\n    read(fh)\n",
			"file{with open(f) {expr(read(fh))}}"},
		{"while x:\n    pass\nelse:\n    pass\n", "file{while x {pass} else {pass}}"},
		{"raise E from e\n", "file{raise(E)}"},
		{"assert x, 'm'\n", "file{<stmt>}"},
		{"global a, b\n", "file{global a,b}"},
		{"def f(x) -> int:\n    return x\n", "file{def f(x){return(x)}}"},
	}
	for _, c := range cases {
		if got := dump(mustParse(t, c.src)); got != c.want {
			t.Errorf("parse(%q):\n got %s\nwant %s", c.src, got, c.want)
		}
	}
}

func TestParseOneLineBodies(t *testing.T) {
	src := "def f(x):\n    if x: return 1\n    return 2\n"
	want := "file{def f(x){if x {return(1)} return(2)}}"
	if got := dump(mustParse(t, src)); got != want {
		t.Errorf("got %s, want %s", got, want)
	}
}

func TestParseNestedFunctions(t *testing.T) {
	src := "def outer():\n" +
		"    def inner(a):\n" +
		"        return a\n" +
		"    return inner(1)\n"
	want := "file{def outer(){def inner(a){return(a)} return(inner(1))}}"
	if got := dump(mustParse(t, src)); got != want {
		t.Errorf("got %s, want %s", got, want)
	}
}

// --- spans -------------------------------------------------------------

func TestParseSpans(t *testing.T) {
	src := "def f():\n" +
		"    x = (a +\n" +
		"         b)\n" +
		"    return x\n"
	f := mustParse(t, src)
	fd := f.Body[0].(*pyast.FuncDef)
	if fd.SpanOf().Line != 1 || fd.SpanOf().EndLine != 4 {
		t.Errorf("funcdef span = %+v", fd.SpanOf())
	}
	assign := fd.Body[0].(*pyast.Assign)
	if assign.SpanOf().Line != 2 || assign.SpanOf().EndLine != 3 {
		t.Errorf("assign span = %+v, want 2..3", assign.SpanOf())
	}
	bin, ok := assign.Value.(*pyast.BinOp)
	if !ok {
		t.Fatalf("value is %T", assign.Value)
	}
	if bin.SpanOf().Line != 2 || bin.SpanOf().EndLine != 3 {
		t.Errorf("binop span = %+v", bin.SpanOf())
	}
	if got := pyast.Print(bin); got != "a + b" {
		t.Errorf("print = %s", got)
	}
}

func TestParseFileSpanIsTheWholeFile(t *testing.T) {
	f := mustParse(t, "a\nb\nc\n")
	if f.SpanOf().EndLine != 3 {
		t.Errorf("file span = %+v", f.SpanOf())
	}
}

// --- errors ------------------------------------------------------------

func TestParseErrors(t *testing.T) {
	cases := []struct {
		src  string
		line int
		msg  string
	}{
		{"x = (\n", 2, ""},
		{"def f(:\n    pass\n", 3, ""},
		{"x = 1 +\n", 1, ""},
		{"x = $\n", 1, ""},
		{"def f()\n    pass\n", 1, ""},
		{"if x\n    pass\n", 1, "expected"},
		{"x = 'abc\n", 1, "unterminated string"},
		{"a = 1\nb = ?\n", 2, "unexpected character"},
		{"a = 1\nb = )\n", 2, "expected"},
		{"def f():\n    lambda x: x\n", 2, "lambda"},
		{"def f():\n    [x for x in y]\n", 2, "comprehension"},
		{"x = f(a for a in b)\n", 1, "comprehension"},
		{"try:\n    a\n", 3, "except"}, {"def f():\n  a\n b\n", 3, "indentation"},
		{"def f():\na = 1\nb = 2\n", 2, "expected"},
	}
	for _, c := range cases {
		res := Parse("t.py", c.src)
		if !res.Failed() {
			t.Errorf("parse(%q): expected an error", c.src)
			continue
		}
		e := res.Errors[0]
		if e.Line != c.line {
			t.Errorf("parse(%q): error line = %d (%v), want %d", c.src, e.Line, e, c.line)
		}
		if c.msg != "" && !strings.Contains(e.Msg, c.msg) {
			t.Errorf("parse(%q): error %q, want it to contain %q", c.src, e.Msg, c.msg)
		}
		if res.File != nil {
			t.Errorf("parse(%q): File must be nil when there are errors", c.src)
		}
		if strings.ContainsAny(e.Error(), "\n\r") {
			t.Errorf("parse(%q): Error() is not one line: %q", c.src, e.Error())
		}
	}
}

func TestParseStopsAtTheFirstError(t *testing.T) {
	res := Parse("t.py", "a = 1\nb = )\nc = )\n")
	if len(res.Errors) != 1 {
		t.Errorf("errors = %d, want 1", len(res.Errors))
	}
}

func TestParseEmptyFile(t *testing.T) {
	f := mustParse(t, "")
	if len(f.Body) != 0 {
		t.Fatalf("body = %d statements", len(f.Body))
	}
	if f.Path != "t.py" {
		t.Errorf("path = %q", f.Path)
	}
}

// --- pyast helpers -----------------------------------------------------

func TestWalkVisitsEveryNode(t *testing.T) {
	src := "def f(a):\n" +
		"    if a:\n" +
		"        return g(a.b, 'x' + a)\n" +
		"    return h(a)\n"
	f := mustParse(t, src)
	var exprs, stmts int
	pyast.Walk(f, func(n pyast.SpanNode) {
		switch n.(type) {
		case pyast.Expr:
			exprs++
		case pyast.Stmt:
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

func TestSubExprsIsPreOrder(t *testing.T) {
	e := mustExpr(t, "f(g(1), 2)")
	all := pyast.SubExprs(e)
	if len(all) != 6 {
		t.Fatalf("got %d sub expressions", len(all))
	}
	if pyast.Print(all[0]) != "f(g(1), 2)" {
		t.Errorf("first = %s", pyast.Print(all[0]))
	}
	if pyast.Print(all[2]) != "g(1)" {
		t.Errorf("third = %s", pyast.Print(all[2]))
	}
	if pyast.Print(all[3]) != "g" {
		t.Errorf("fourth = %s", pyast.Print(all[3]))
	}
}
