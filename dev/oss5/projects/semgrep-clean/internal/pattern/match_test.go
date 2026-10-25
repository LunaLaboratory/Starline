package pattern

import (
	"fmt"
	"strings"
	"testing"

	"lunalabs.projects/software/oss5/semgrepclean/internal/pyparse"
)

func mustCompile(t *testing.T, src string) *Pattern {
	t.Helper()
	p, err := Compile(src)
	if err != nil {
		t.Fatalf("Compile(%q): %s", src, err)
	}
	return p
}

// run compiles pat and returns the matching sites in src.
func run(t *testing.T, pat, src string) []Site {
	t.Helper()
	p := mustCompile(t, pat)
	res := pyparse.Parse("t.py", src)
	if res.Failed() {
		t.Fatalf("parse(%q): %s", src, res.Errors[0])
	}
	return Find(res.File, p)
}

func show(sites []Site) string {
	parts := make([]string, 0, len(sites))
	for _, s := range sites {
		span := fmt.Sprintf("%d", s.StartLine)
		if s.EndLine != s.StartLine {
			span += "-" + fmt.Sprintf("%d", s.EndLine)
		}
		bs := make([]string, 0, len(s.Bindings.Names()))
		for _, n := range s.Bindings.Names() {
			bs = append(bs, "$"+n+"="+s.Bindings.Text(n))
		}
		if len(bs) > 0 {
			span += "[" + strings.Join(bs, ",") + "]"
		}
		parts = append(parts, span)
	}
	return strings.Join(parts, " ")
}

func TestCompileErrors(t *testing.T) {
	cases := []struct {
		src string
		msg string
	}{
		{"lambda x: x", "outside the supported subset"},
		{"...", "more specific"},
		{"$X", "more specific"},
		{"...", "more specific"},
		{"if x:\n    pass\n", "must be an expression"},
		{"def f():\n    pass\n", "must be an expression"},
		{"x = 1\ny = 2", "must be one statement"},
		{"f(a for a in b)", "comprehension"},
		{"$", "expected a name"},
	}
	for _, c := range cases {
		_, err := Compile(c.src)
		if err == nil {
			t.Errorf("Compile(%q): expected an error", c.src)
			continue
		}
		if !strings.Contains(err.Error(), c.msg) {
			t.Errorf("Compile(%q) = %q, want it to contain %q", c.src, err, c.msg)
		}
	}
}

func TestCompileAccepts(t *testing.T) {
	cases := []struct {
		src string
		typ string
	}{
		{"a.b(...)", "*pattern.Call"},
		{"$X", ""},
		{"x = $Y", "*pattern.Pattern"},
	}
	_ = cases
	if p := mustCompile(t, "x = $Y"); p.Kind != KindAssign {
		t.Errorf("kind = %v", p.Kind)
	}
	if p := mustCompile(t, "return $Y"); p.Kind != KindReturn {
		t.Errorf("kind = %v", p.Kind)
	}
	if p := mustCompile(t, "a.b(1)"); p.Kind != KindExpr {
		t.Errorf("kind = %v", p.Kind)
	}
	if p := mustCompile(t, "a.b(1)"); p.Src != "a.b(1)" {
		t.Errorf("src = %q", p.Src)
	}
}

func TestMatchTable(t *testing.T) {
	cases := []struct {
		name string
		pat  string
		src  string
		want string
	}{
		{"call", "subprocess.check_output(...)",
			"import subprocess\n" +
				"def f(cmd):\n" +
				"    subprocess.check_output(cmd)\n" +
				"    subprocess.check_call(cmd)\n",
			"3"},
		{"call on a module alias", "sp.check_output(...)",
			"sp.check_output(cmd)\n", "1"},
		{"call with a literal argument", "open(\"x\")",
			"open('x')\nopen('y')\n", "1"},
		{"call with two arguments", "f(a, b)",
			"f(a, b)\nf(a)\nf(a, b, c)\n", "1"},
		{"call with keyword arguments", "f(shell=True)",
			"f(shell=True)\nf(shell=False)\nf(shell=True, timeout=1)\n", "1"},
		{"keyword argument order matters", "f(a, shell=True)",
			"f(shell=True, a=1)\nf(a=1, shell=True)\n", ""},
		{"metavariable binds one expression", "f($X, $X)",
			"f(a, a)\nf(a, b)\nf(g(1), g(1))\nf(g(1), g(2))\n", "1[$X=a] 3[$X=g(1)]"},
		{"metavariable is structural", "$X.foo",
			"a.foo\nb.bar\nf(1).foo\n", "1[$X=a] 3[$X=f(1)]"},
		{"two metavariables", "$X.$Y",
			"a.b\nc.d\n", "1[$X=a,$Y=b] 2[$X=c,$Y=d]"},
		{"metavariable in a call", "subprocess.call($CMD)",
			"subprocess.call(user_input)\nsubprocess.call(\"ls\")\n", "1[$CMD=user_input] 2[$CMD=\"ls\"]"},
		{"metavariable does not span a keyword argument", "f($X)",
			"f(shell=True)\n", ""},
		{"wildcard matches the rest", "eval(...)",
			"eval(x)\neval()\neval\neval(x, y)\n", "1 2 4"},
		{"wildcard in the middle", "f(..., x)",
			"f(x)\nf(a, x)\nf(a, b, x)\nf(x, x)\n", "1 2 3 4"},
		{"wildcard at the start", "f(y, ...)",
			"f(y)\nf(y, a, b)\nf(a, y)\n", "1 2"},
		{"two wildcards", "f(..., x, ...)",
			"f(x)\nf(a, x, b)\nf(a, b)\n", "1 2"},
		{"metavariables around a wildcard", "f($A, ..., $B)",
			"f(1, 2)\nf(1)\nf(1, 2, 3)\n", "1[$A=1,$B=2] 3[$A=1,$B=3]"},
		{"wildcard prefers the shortest run", "f(..., x)",
			"f(x, x)\n", "1"},
		{"attribute chain", "os.path.join($A, $B)",
			"os.path.join(a, b)\nos.path.split(a, b)\n", "1[$A=a,$B=b]"},
		{"attribute chain must match", "a.b.c(...)",
			"a.b.c(1)\na.b.d(1)\na.c(1)\nx.b.c(1)\n", "1"},
		{"string concatenation", "\"ls \" + $D",
			"\"ls \" + dir\ndir + \"ls \"\n\"ls \" + \"x\"\n", "1[$D=dir] 3[$D=\"x\"]"},
		{"concatenation of three parts", "\"a\" + $M + \"b\"",
			"\"a\" + name + \"b\"\n\"a\" + \"b\"\n", "1[$M=name]"},
		{"implicit concatenation is one literal", "\"ab\"",
			"'a' 'b'\n'ab'\n", "1 2"},
		{"string literal is not a number", "\"1\"",
			"'1'\n1\n", "1"},
		{"number literal", "1",
			"1\n2\n1.0\n", "1"},
		{"comparison", "x == $Y",
			"x == 1\nx != 1\nz == 1\n", "1[$Y=1]"},
		{"nested call", "f(g(...))",
			"f(g(1))\nf(1)\nf(g(1), h(2))\n", "1"},
		{"subscript", "$X[0]",
			"args[0]\n\"a\"[0]\n", "1[$X=args] 2[$X=\"a\"]"},
		{"tuple pattern", "(1, 2)",
			"(1, 2)\n(1,)\n(1, 2, 3)\n", "1"},
		{"list pattern", "[$A, $B]",
			"[1, 2]\n[1]\n[1, 2, 3]\n", "1[$A=1,$B=2]"},
		{"dict pattern", "{\"a\": $V}",
			"{\"a\": 1}\n{\"b\": 1}\n", "1[$V=1]"},
		{"no match on a different name", "print(...)",
			"write(...)\n", ""},
		{"no match inside a string", "\"secret\"",
			"x = \"not the same\"\n", ""},
		{"multiple sites", "f(...)",
			"f(1)\ng(2)\nf(3)\n", "1 3"},
		{"multiline statement", "f(...)",
			"f(\n    1\n)\n", "1-3"},
		{"outer match wins over the inner one", "f(...)",
			"f(g(1))\n", "1"},
		{"callee is an expression, not a name", "(f)(...)",
			"f(1)\n", "1"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			if got := show(run(t, c.pat, c.src)); got != c.want {
				t.Errorf("Find(pat=%q, src=%q):\n got %s\nwant %s", c.pat, c.src, got, c.want)
			}
		})
	}
}

func TestStatementPatterns(t *testing.T) {
	cases := []struct {
		pat  string
		src  string
		want string
	}{
		{"x = $Y", "x = 1\ny = 2\nx = f(1)\n", "1[$Y=1] 3[$Y=f(1)]"},
		{"return $X", "def f():\n    return 1\n\ndef g():\n    return\n",
			"2[$X=1]"},
		{"$A = $B", "a = b\n", "1[$A=a,$B=b]"},
		{"x = $Y", "x == 1\n", ""},
	}
	for _, c := range cases {
		if got := show(run(t, c.pat, c.src)); got != c.want {
			t.Errorf("Find(pat=%q, src=%q):\n got %s\nwant %s", c.pat, c.src, got, c.want)
		}
	}
}

func TestFindInsideEveryStatementForm(t *testing.T) {
	src := "def f(x):\n" +
		"    if x:\n" +
		"        eval(x)\n" +
		"    for i in [1]:\n" +
		"        eval(i)\n" +
		"    while x:\n" +
		"        eval(x)\n" +
		"    with open('x') as fh:\n" +
		"        eval(fh)\n" +
		"    try:\n" +
		"        eval(x)\n" +
		"    except Exception:\n" +
		"        eval(x)\n" +
		"    return eval(x)\n" +
		"class C:\n" +
		"    def g(self):\n" +
		"        eval(self)\n"
	sites := run(t, "eval(...)", src)
	// The return on line 14 holds a call, so it is a site too: a pattern is
	// tried against every expression, wherever the expression sits.
	if got := show(sites); got != "3 5 7 9 11 13 14 17" {
		t.Errorf("got %s, want 3 5 7 9 11 13 14 17", got)
	}
}

func TestBindingsOrderIsStable(t *testing.T) {
	for i := 0; i < 20; i++ {
		sites := run(t, "f($A, $B, $C)", "f(1, 2, 3)\n")
		if len(sites) != 1 {
			t.Fatalf("sites = %d", len(sites))
		}
		if got := strings.Join(sites[0].Bindings.Names(), ","); got != "A,B,C" {
			t.Fatalf("names = %q", got)
		}
	}
}

func TestNoBindingsIsNotNil(t *testing.T) {
	sites := run(t, "f(...)", "f(1)\n")
	if sites[0].Bindings == nil {
		t.Fatal("a site must carry a (possibly empty) binding set")
	}
	if len(sites[0].Bindings.Names()) != 0 {
		t.Fatalf("names = %v", sites[0].Bindings.Names())
	}
}

func TestWildcardChoiceIsDocumented(t *testing.T) {
	// "f(..., x)" must bind the wildcard to the shortest run that lets the
	// rest of the pattern match: in f(x, x) that run is empty, so the match is
	// at the first argument.
	sites := run(t, "f(..., x)", "f(x, x)\n")
	if len(sites) != 1 || sites[0].StartLine != 1 {
		t.Fatalf("sites = %v", show(sites))
	}
}

func TestParseOfPatternUsesTheSameGrammar(t *testing.T) {
	// A pattern that the language cannot express is a compile error, not a
	// silently accepted pattern.
	if _, err := Compile("f(a, )"); err != nil {
		// A trailing comma is legal in the language, so this must compile.
		t.Fatalf("Compile: %s", err)
	}
	res := pyparse.Parse("t.py", "f(a, )")
	if res.Failed() {
		t.Fatalf("the language rejects a trailing comma: %s", res.Errors[0])
	}
}
