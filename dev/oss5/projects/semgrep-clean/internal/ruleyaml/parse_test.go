package ruleyaml

import (
	"strings"
	"testing"
)

// dump renders a node as text so a test can compare a tree without listing
// every field of it.
func dump(n *Node) string {
	var sb strings.Builder
	writeNode(&sb, n, 0)
	return sb.String()
}

func writeNode(sb *strings.Builder, n *Node, depth int) {
	pad := strings.Repeat("  ", depth)
	switch n.Kind {
	case KindScalar:
		sb.WriteString("(" + n.Scalar + ")")
	case KindSequence:
		sb.WriteString("[\n")
		for _, it := range n.Items {
			sb.WriteString(pad + "  ")
			writeNode(sb, it, depth+1)
			sb.WriteString("\n")
		}
		sb.WriteString(pad + "]")
	case KindMapping:
		sb.WriteString("{\n")
		for _, k := range n.Keys {
			sb.WriteString(pad + "  " + k + ": ")
			writeNode(sb, n.Fields[k], depth+1)
			sb.WriteString("\n")
		}
		sb.WriteString(pad + "}")
	}
}

func TestParseFlatMapping(t *testing.T) {
	root, err := Parse("id: x\npattern: f(...)\n")
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	v, ok := root.Get("id")
	if !ok || v.Scalar != "x" {
		t.Fatalf("id = %+v", v)
	}
	v, ok = root.Get("pattern")
	if !ok || v.Scalar != "f(...)" {
		t.Fatalf("pattern = %+v", v)
	}
	if len(root.Keys) != 2 {
		t.Fatalf("keys = %v", root.Keys)
	}
}

func TestParseNestedMappingAndSequence(t *testing.T) {
	src := "rules:\n" +
		"  - id: x\n" +
		"    message: m\n" +
		"    severity: ERROR\n" +
		"    languages:\n" +
		"      - python\n" +
		"    paths:\n" +
		"      include:\n" +
		"        - \"**/*.py\"\n" +
		"        - test_*.py\n" +
		"      exclude: [\"**/vendor/**\"]\n"
	root, err := Parse(src)
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	rules, ok := root.Get("rules")
	if !ok || rules.Kind != KindSequence || len(rules.Items) != 1 {
		t.Fatalf("rules = %s", dump(rules))
	}
	r := rules.Items[0]
	if v, _ := r.Get("id"); v.Scalar != "x" {
		t.Errorf("id = %q", v.Scalar)
	}
	langs, _ := r.Get("languages")
	if langs.Kind != KindSequence || len(langs.Items) != 1 || langs.Items[0].Scalar != "python" {
		t.Errorf("languages = %s", dump(langs))
	}
	paths, _ := r.Get("paths")
	inc, _ := paths.Get("include")
	if len(inc.Items) != 2 || inc.Items[0].Scalar != "**/*.py" || inc.Items[1].Scalar != "test_*.py" {
		t.Errorf("include = %s", dump(inc))
	}
	exc, _ := paths.Get("exclude")
	if len(exc.Items) != 1 || exc.Items[0].Scalar != "**/vendor/**" {
		t.Errorf("exclude = %s", dump(exc))
	}
}

func TestParseSequenceAtTheSameIndentAsTheKey(t *testing.T) {
	src := "languages:\n- python\n- go\nid: x\n"
	root, err := Parse(src)
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	langs, _ := root.Get("languages")
	if len(langs.Items) != 2 {
		t.Fatalf("languages = %s", dump(langs))
	}
	if v, _ := root.Get("id"); v.Scalar != "x" {
		t.Errorf("id = %q", v.Scalar)
	}
}

func TestParseBlockScalar(t *testing.T) {
	src := "pattern: |\n" +
		"  f(\n" +
		"      $X\n" +
		"  )\n" +
		"  g(1)\n" +
		"other: |\n" +
		"  a\n"
	root, err := Parse(src)
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	p, _ := root.Get("pattern")
	want := "f(\n    $X\n)\ng(1)\n"
	if p.Scalar != want {
		t.Errorf("pattern = %q, want %q", p.Scalar, want)
	}
	o, _ := root.Get("other")
	if o.Scalar != "a\n" {
		t.Errorf("other = %q", o.Scalar)
	}
}

func TestParseBlockScalarStripAndKeep(t *testing.T) {
	src := "a: |-\n  x\n\nid: 1\nb: |+\n  y\n\nid2: 2\nc: x\n"
	root, err := Parse(src)
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	// "|-" drops the trailing blank lines, "|+" keeps them.
	if v, _ := root.Get("a"); v.Scalar != "x" {
		t.Errorf("a = %q, want %q", v.Scalar, "x")
	}
	if v, _ := root.Get("b"); v.Scalar != "y\n\n" {
		t.Errorf("b = %q, want %q", v.Scalar, "y\n\n")
	}
	if v, _ := root.Get("c"); v.Scalar != "x" {
		t.Errorf("c = %q", v.Scalar)
	}
	if v, _ := root.Get("id"); v.Scalar != "1" {
		t.Errorf("id = %q", v.Scalar)
	}
	if v, _ := root.Get("id2"); v.Scalar != "2" {
		t.Errorf("id2 = %q", v.Scalar)
	}
}

func TestParseBlockScalarKeepsInteriorBlankLines(t *testing.T) {
	src := "p: |\n  a\n\n  b\nid: x\n"
	root, err := Parse(src)
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	if v, _ := root.Get("p"); v.Scalar != "a\n\nb\n" {
		t.Errorf("p = %q", v.Scalar)
	}
	if v, _ := root.Get("id"); v.Scalar != "x" {
		t.Errorf("id = %q", v.Scalar)
	}
}

func TestParseComments(t *testing.T) {
	src := "# a leading comment\n" +
		"id: x  # a trailing comment\n" +
		"pattern: 'a # not a comment'\n" +
		"\n" +
		"# a comment only line\n" +
		"message: m\n"
	root, err := Parse(src)
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	if v, _ := root.Get("id"); v.Scalar != "x" {
		t.Errorf("id = %q", v.Scalar)
	}
	if v, _ := root.Get("pattern"); v.Scalar != "a # not a comment" {
		t.Errorf("pattern = %q", v.Scalar)
	}
}

func TestParseQuotedScalars(t *testing.T) {
	cases := map[string]string{
		`'a b'`:       "a b",
		`"a b"`:       "a b",
		`'it''s'`:     "it's",
		`"a\"b"`:      `a"b`,
		`'#x'`:        "#x",
		`"a\nb"`:      "a\nb",
		`plain`:       "plain",
		`"1.2.3"`:     "1.2.3",
		`"a: b"`:      "a: b",
		`"127.0.0.1"`: "127.0.0.1",
	}
	for src, want := range cases {
		root, err := Parse("k: " + src + "\n")
		if err != nil {
			t.Errorf("Parse(%q): %s", src, err)
			continue
		}
		if v, _ := root.Get("k"); v.Scalar != want {
			t.Errorf("Parse(%q) = %q, want %q", src, v.Scalar, want)
		}
	}
}

func TestParseFlowSequences(t *testing.T) {
	cases := []struct {
		src  string
		want []string
	}{
		{"k: [a, b]", []string{"a", "b"}},
		{"k: [a]", []string{"a"}},
		{"k: []", nil},
		{"k: ['a, b', c]", []string{"a, b", "c"}},
		{"k: [\"**/x.py\"]", []string{"**/x.py"}},
	}
	for _, c := range cases {
		root, err := Parse(c.src + "\n")
		if err != nil {
			t.Errorf("Parse(%q): %s", c.src, err)
			continue
		}
		v, _ := root.Get("k")
		if v.Kind != KindSequence {
			t.Errorf("Parse(%q): kind = %v", c.src, v.Kind)
			continue
		}
		got := v.Strings()
		if len(got) != len(c.want) {
			t.Errorf("Parse(%q) = %v, want %v", c.src, got, c.want)
			continue
		}
		for i := range got {
			if got[i] != c.want[i] {
				t.Errorf("Parse(%q) = %v, want %v", c.src, got, c.want)
			}
		}
	}
}

func TestParseEmptyAndKeyOnly(t *testing.T) {
	root, err := Parse("")
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	if len(root.Keys) != 0 {
		t.Errorf("keys = %v", root.Keys)
	}
	root, err = Parse("a:\n")
	if err != nil {
		t.Fatalf("Parse: %s", err)
	}
	v, ok := root.Get("a")
	if !ok || !v.Empty() {
		t.Errorf("a = %+v", v)
	}
}

func TestParseErrors(t *testing.T) {
	cases := []struct {
		src string
		msg string
	}{
		{"a: 1\n\tb: 2\n", "tab"},
		{"a: 1\n  b: 2\n", "unexpected indentation"},
		{"{a: b}\n", "flow mapping"},
		{"a: [b\n", "unterminated flow sequence"},
		{"a: 'x\n", "unterminated single quoted"},
		{"a: \"x\n", "unterminated double quoted"},
		{"a: !!str x\n", "tags"},
		{"a: *ref\n", "anchors"},
		{"a: &x 1\n", "anchors"},
		{"a: 1\na: 2\n", "duplicate key"},
		{"- a\n- b\n", "sequence entry"},
		{"a\n", "expected"},
		{": x\n", "empty"},
		{"a: >\n  x\n", "folded"},
	}
	for _, c := range cases {
		_, err := Parse(c.src)
		if err == nil {
			t.Errorf("Parse(%q): expected an error", c.src)
			continue
		}
		if !strings.Contains(err.Error(), c.msg) {
			t.Errorf("Parse(%q) = %q, want it to contain %q", c.src, err, c.msg)
		}
		if !strings.Contains(err.Error(), "line ") {
			t.Errorf("Parse(%q): error has no line: %q", c.src, err)
		}
	}
}

func TestParseTabInIndentationIsAnError(t *testing.T) {
	// A tab in the indentation is reported rather than measured, because its
	// width depends on the editor.
	_, err := Parse("rules:\n\t- id: x\n")
	if err == nil || !strings.Contains(err.Error(), "tab") {
		t.Fatalf("err = %v", err)
	}
}
