package scan

import (
	"os"
	"strings"
	"testing"

	"lunalabs.projects/software/oss5/semgrepclean/internal/report"
	"lunalabs.projects/software/oss5/semgrepclean/internal/rule"
)

func TestMatchGlob(t *testing.T) {
	cases := []struct {
		pattern string
		rel     string
		want    bool
	}{
		// A pattern without a slash matches the last element only.
		{"*.py", "x.py", true},
		{"*.py", "src/x.py", true},
		{"*.py", "src/x.txt", false},
		{"*.py", "x.pyc", false},
		{"test_*.py", "a/test_x.py", true},
		{"test_*.py", "a/x.py", false},
		{"?.py", "a.py", true},
		{"?.py", "ab.py", false},
		// A pattern with a slash matches the whole relative path.
		{"src/*.py", "src/a.py", true},
		{"src/*.py", "src/sub/a.py", false},
		{"src/**", "src/a.py", true},
		{"src/**", "src/sub/a.py", true},
		{"src/**/test.py", "src/a/b/test.py", true},
		{"src/**/test.py", "src/test.py", true},
		{"src/**/test.py", "other/a/test.py", false},
		// An anchored pattern starts at the root.
		{"/src/a.py", "src/a.py", true},
		{"/src/a.py", "sub/src/a.py", false},
		// A trailing slash means the directory and everything under it.
		{"src/", "src/a.py", true},
		{"src/", "src/sub/a.py", true},
		{"src/", "other/a.py", false},
		// A character set holds no ranges and no negation.
		{"[abc].py", "a.py", true},
		{"[abc].py", "b.py", true},
		{"[abc].py", "d.py", false},
		{"[a-z].py", "d.py", false},
		{"[!a].py", "b.py", false},
		// The separators of the platform are normalised.
		{`src\*.py`, "src/a.py", true},
		{"*.py", `src\a.py`, true},
		// An empty pattern matches nothing at all.
		{"", "a.py", false},
		{"/", "a.py", false},
	}
	for _, c := range cases {
		if got := MatchGlob(c.pattern, c.rel); got != c.want {
			t.Errorf("MatchGlob(%q, %q) = %v, want %v", c.pattern, c.rel, got, c.want)
		}
	}
}

func TestAccept(t *testing.T) {
	cases := []struct {
		include []string
		exclude []string
		rel     string
		want    bool
	}{
		{nil, nil, "a.py", true},
		{[]string{"src/**"}, nil, "src/a.py", true},
		{[]string{"src/**"}, nil, "other/a.py", false},
		{nil, []string{"**/vendor/**"}, "a/vendor/b.py", false},
		{[]string{"**/*.py"}, []string{"**/vendor/**"}, "a/vendor/b.py", false},
		{[]string{"**/*.py"}, []string{"**/vendor/**"}, "a/b.py", true},
	}
	for _, c := range cases {
		if got := Accept(c.include, c.exclude, c.rel); got != c.want {
			t.Errorf("Accept(%v, %v, %q) = %v, want %v", c.include, c.exclude, c.rel, got, c.want)
		}
	}
}

// TestScanOverTestdata is the smallest end-to-end run: loading, compiling,
// walking, matching and reporting, over the files in testdata.
func TestScanOverTestdata(t *testing.T) {
	// The testdata rule file and source are the smallest thing that exercises
	// the whole pipeline: loading, compiling, walking, matching, reporting.
	src, err := os.ReadFile("../../testdata/rules.yaml")
	if err != nil {
		t.Fatalf("read rules: %s", err)
	}
	compiled, err := rule.LoadAndCompile("rules.yaml", string(src))
	if err != nil {
		t.Fatalf("load rules: %s", err)
	}
	tgts, errs := Expand([]string{"../../testdata"}, Options{Rules: compiled})
	if len(errs) != 0 {
		t.Fatalf("expand: %v", errs)
	}
	if len(tgts) != 2 {
		t.Fatalf("targets = %d, want 2 (app.py and broken.py)", len(tgts))
	}
	res := Scan(Options{Rules: compiled}, tgts)
	// broken.py is reported as a parse error rather than dropped silently.
	foundParseErr := false
	for _, e := range res.Errors {
		if e.Kind == "parse" && strings.Contains(e.Path, "broken.py") {
			foundParseErr = true
		}
	}
	if !foundParseErr {
		t.Errorf("errors = %+v, want a parse error for broken.py", res.Errors)
	}
	// app.py matches three rules; the host rule excludes test files, and
	// broken.py is skipped.
	if res.Count() != 3 {
		t.Errorf("findings = %d, want 3", res.Count())
		for _, f := range res.Findings {
			t.Logf("  %s:%d %s", f.Path, f.StartLine, f.RuleID)
		}
	}
}

func TestScanFindingsAreSorted(t *testing.T) {
	res := &report.Result{Findings: []report.Finding{
		{Path: "b.py", StartLine: 1, RuleID: "r2"},
		{Path: "a.py", StartLine: 9, RuleID: "r1"},
		{Path: "a.py", StartLine: 2, RuleID: "r3"},
	}}
	res.Sort()
	if res.Findings[0].Path != "a.py" || res.Findings[0].StartLine != 2 {
		t.Errorf("first = %+v", res.Findings[0])
	}
	if res.Findings[1].Path != "a.py" || res.Findings[1].StartLine != 9 {
		t.Errorf("second = %+v", res.Findings[1])
	}
	if res.Findings[2].Path != "b.py" {
		t.Errorf("third = %+v", res.Findings[2])
	}
}

func TestSnippetIsTrimmedToOneLine(t *testing.T) {
	tgt := Target{
		Path:  "a.py",
		Src:   "def f():\n    x = eval(y)\n",
		Lines: []string{"def f():", "    x = eval(y)", ""},
	}
	rules, err := rule.LoadAndCompile("r.yaml", "rules:\n  - id: e\n    message: m\n    severity: ERROR\n    languages: [python]\n    pattern: eval(...)\n")
	if err != nil {
		t.Fatalf("load: %s", err)
	}
	res := Scan(Options{Rules: rules}, []Target{tgt})
	if res.Count() != 1 {
		t.Fatalf("findings = %d", res.Count())
	}
	f := res.Findings[0]
	if f.Snippet != "x = eval(y)" {
		t.Errorf("snippet = %q", f.Snippet)
	}
	if f.StartLine != 2 || f.EndLine != 2 {
		t.Errorf("span = %d..%d", f.StartLine, f.EndLine)
	}
}

func TestSnippetOfAMultilineCall(t *testing.T) {
	tgt := Target{
		Path:  "a.py",
		Src:   "f(\n    1\n)\n",
		Lines: []string{"f(", "    1", ")", ""},
	}
	rules, err := rule.LoadAndCompile("r.yaml", "rules:\n  - id: e\n    message: m\n    severity: ERROR\n    languages: [python]\n    pattern: f(...)\n")
	if err != nil {
		t.Fatalf("load: %s", err)
	}
	res := Scan(Options{Rules: rules}, []Target{tgt})
	if res.Count() != 1 {
		t.Fatalf("findings = %d", res.Count())
	}
	if res.Findings[0].StartLine != 1 || res.Findings[0].EndLine != 3 {
		t.Errorf("span = %d..%d", res.Findings[0].StartLine, res.Findings[0].EndLine)
	}
}
