package pattern

import (
	"strings"
	"testing"

	"lunalabs.projects/software/oss5/semgrepclean/internal/pyast"
	"lunalabs.projects/software/oss5/semgrepclean/internal/pyparse"
)

// These tests cover the rules the matcher documents but the table above does
// not reach: the wildcard choice, the attribute metavariable, the binding
// bookkeeping and the outermost match filter.

func TestWildcardTakesTheShortestRun(t *testing.T) {
	// "f(..., x)" binds the wildcard to the shortest run that lets the rest
	// of the pattern match. In f(x, x) that run is empty.
	cases := []struct {
		pat, src, want string
	}{
		{"f(..., x)", "f(x, x, x)", "1"},
		{"f(x, ...)", "f(x, x, x)", "1"},
		{"f(..., x, ...)", "f(a, x, b)", "1"},
		{"f(..., $X, ...)", "f(a, 1, b)", "1[$X=a]"},
	}
	for _, c := range cases {
		if got := render(t, c.pat, c.src); got != c.want {
			t.Errorf("find(%q, %q) = %q, want %q", c.pat, c.src, got, c.want)
		}
	}
}

func TestWildcardConsumesKeywordArguments(t *testing.T) {
	// A wildcard stands for whole arguments, so it takes a keyword argument
	// too rather than splitting the list in two.
	cases := []struct {
		pat, src, want string
	}{
		{"f(..., a=1)", "f(x, a=1)", "1"},
		{"f(a=1, ...)", "f(a=1, x)", "1"},
		{"f(..., a=1, ...)", "f(x, a=1, y)", "1"},
	}
	for _, c := range cases {
		if got := render(t, c.pat, c.src); got != c.want {
			t.Errorf("find(%q, %q) = %q, want %q", c.pat, c.src, got, c.want)
		}
	}
}

func TestWildcardIsNotAnExpressionPattern(t *testing.T) {
	// Outside an argument list a wildcard matches nothing: "..." means "some
	// arguments", not "anything".
	if _, ok := Match(&Wildcard{}, exprOf(t, "x"), nil); ok {
		t.Error("a wildcard matched a whole expression")
	}
	if _, ok := Match(&Wildcard{}, exprOf(t, "f(1)"), nil); ok {
		t.Error("a wildcard matched a whole call")
	}
}

func TestAttributeMetavariableBindsTheName(t *testing.T) {
	// "$X.$Y" binds the receiver and the name that follows the dot.
	cases := []struct{ pat, src, want string }{
		{"$X.$Y", "a.b", "1[$X=a,$Y=b]"},
		{"$X.$Y", "f(1).foo", "1[$X=f(1),$Y=foo]"},
		{"os.$Y", "os.path.join", "1[$Y=path]"},
		// The outer match covers the inner one, so only it is reported.
		{"$X.$Y", "a.b.c", "1[$X=a.b,$Y=c]"},
		{"$X.$Y", "a[0].b", "1[$X=a[0],$Y=b]"},
	}
	for _, c := range cases {
		if got := render(t, c.pat, c.src); got != c.want {
			t.Errorf("find(%q, %q) = %q, want %q", c.pat, c.src, got, c.want)
		}
	}
}

func TestAttributeMetavariableIsConsistent(t *testing.T) {
	// The same name twice in one pattern must describe the same thing, and
	// the attribute name is no exception.
	cases := []struct{ pat, src, want string }{
		{"$X.$X", "a.a", "1[$X=a]"},
		{"$X.$X", "a.b", ""},
		{"$Y.$Y", "a.a", "1[$Y=a]"},
	}
	for _, c := range cases {
		if got := render(t, c.pat, c.src); got != c.want {
			t.Errorf("find(%q, %q) = %q, want %q", c.pat, c.src, got, c.want)
		}
	}
}

func TestAttributeNameMustBeAMetavariableOrIdent(t *testing.T) {
	// "..." is not an identifier, so "$X..." is a lexical error, not a
	// pattern that means "any attribute".
	if _, err := Compile("$X..."); err == nil {
		t.Error("expected an error")
	}
	if _, err := Compile("$X.$"); err == nil {
		t.Error("expected an error for a bare '$'")
	}
}

func TestBindingsBookkeeping(t *testing.T) {
	var b *Bindings
	if _, ok := b.Get("X"); ok {
		t.Error("a nil binding set reported a binding")
	}
	if b.Names() != nil {
		t.Error("a nil binding set listed names")
	}
	if b.Text("X") != "" || b.Line("X") != 0 {
		t.Error("a nil binding set reported text or a line")
	}
	sites := sitesOf(t, "f($A, $B, $A)", "f(1, 2, 1)\n")
	if len(sites) != 1 {
		t.Fatalf("sites = %d", len(sites))
	}
	got := sites[0].Bindings
	if names := strings.Join(got.Names(), ","); names != "A,B" {
		t.Errorf("names = %q, want A,B", names)
	}
	if got.Text("A") != "1" || got.Text("B") != "2" {
		t.Errorf("text: A=%q B=%q", got.Text("A"), got.Text("B"))
	}
	if got.Line("A") != 1 {
		t.Errorf("line(A) = %d", got.Line("A"))
	}
	if _, ok := got.Get("C"); ok {
		t.Error("an unbound name reported a value")
	}
}

func TestBindingsAreNotSharedAcrossSites(t *testing.T) {
	// A failed branch of the search must not leave a half-built binding
	// behind, so two sites never share one map.
	sites := sitesOf(t, "f($X, $X)", "f(1, 1)\nf(2, 2)\n")
	if len(sites) != 2 {
		t.Fatalf("sites = %d", len(sites))
	}
	for i, s := range sites {
		want := string(rune('1' + i))
		if s.Bindings.Text("X") != want {
			t.Errorf("site %d bound $X to %q, want %q", i, s.Bindings.Text("X"), want)
		}
	}
}

func TestOutermostDropsContainedSites(t *testing.T) {
	// The outer match already reports the finding, so reporting the inner one
	// too would count one piece of code twice.
	sites := sitesOf(t, "f(...)", "f(g(1))\n")
	if len(sites) != 1 || sites[0].StartLine != 1 {
		t.Fatalf("sites = %v", showSites(sites))
	}
	sites = sitesOf(t, "f(...)", "f(f(f(1)))\n")
	if len(sites) != 1 {
		t.Fatalf("sites = %v", showSites(sites))
	}
}

func TestOutermostKeepsBothWhenNeitherContainsTheOther(t *testing.T) {
	// Two calls on the same line are two findings, not one.
	sites := sitesOf(t, "f(...)", "f(1) + f(2)\n")
	if len(sites) != 2 {
		t.Fatalf("sites = %v", showSites(sites))
	}
}

func TestNilInputsAreNotAMatch(t *testing.T) {
	if _, ok := Match(nil, exprOf(t, "x"), nil); ok {
		t.Error("a nil pattern matched")
	}
	if _, ok := Match(&Ident{Name: "x"}, nil, nil); ok {
		t.Error("a pattern matched a nil node")
	}
}

// --- helpers ------------------------------------------------------------

// exprOf parses one expression for a test.
func exprOf(t *testing.T, src string) pyast.Expr {
	t.Helper()
	res := pyparse.Parse("t.py", src+"\n")
	if res.Failed() {
		t.Fatalf("parse(%q): %s", src, res.Errors[0])
	}
	st, ok := res.File.Body[0].(*pyast.ExprStmt)
	if !ok {
		t.Fatalf("parse(%q): body[0] is %T", src, res.File.Body[0])
	}
	return st.Value
}

func sitesOf(t *testing.T, pat, src string) []Site {
	t.Helper()
	p := mustCompile(t, pat)
	res := pyparse.Parse("t.py", src)
	if res.Failed() {
		t.Fatalf("parse(%q): %s", src, res.Errors[0])
	}
	return Find(res.File, p)
}

func render(t *testing.T, pat, src string) string {
	t.Helper()
	return showSites(sitesOf(t, pat, src))
}

func showSites(sites []Site) string {
	parts := make([]string, 0, len(sites))
	for _, s := range sites {
		span := itoa(s.StartLine)
		if s.EndLine != s.StartLine {
			span += "-" + itoa(s.EndLine)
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

func itoa(n int) string {
	if n == 0 {
		return "0"
	}
	var b []byte
	for n > 0 {
		b = append([]byte{byte('0' + n%10)}, b...)
		n /= 10
	}
	return string(b)
}
