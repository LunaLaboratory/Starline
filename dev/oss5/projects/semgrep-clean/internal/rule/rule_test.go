package rule

import (
	"strings"
	"testing"
)

const valid = `
rules:
  - id: avoid-eval
    message: avoid eval
    severity: ERROR
    languages: [python]
    pattern: |
      eval($X)
  - id: shell-true
    message: shell=True is a command injection risk
    severity: WARNING
    languages:
      - python
    pattern: |
      subprocess.call($CMD, shell=True)
`

func TestLoadValid(t *testing.T) {
	rules, err := Load("r.yaml", valid)
	if err != nil {
		t.Fatalf("Load: %s", err)
	}
	if len(rules) != 2 {
		t.Fatalf("rules = %d", len(rules))
	}
	if rules[0].ID != "avoid-eval" || rules[0].Severity != SevError {
		t.Errorf("rule 0 = %+v", rules[0])
	}
	if rules[0].Pattern != "eval($X)\n" {
		t.Errorf("pattern = %q", rules[0].Pattern)
	}
	if len(rules[0].Languages) != 1 || rules[0].Languages[0] != Language {
		t.Errorf("languages = %v", rules[0].Languages)
	}
	if !rules[1].Paths.Empty() {
		t.Errorf("paths = %+v", rules[1].Paths)
	}
}

func TestLoadCompilesPatterns(t *testing.T) {
	rules, err := Load("r.yaml", valid)
	if err != nil {
		t.Fatalf("Load: %s", err)
	}
	for _, r := range rules {
		c, err := Compile(r)
		if err != nil {
			t.Errorf("Compile(%q): %s", r.ID, err)
			continue
		}
		if c.Pat == nil || c.Rule.ID != r.ID {
			t.Errorf("compiled %q is not usable", r.ID)
		}
	}
}

func TestLoadPaths(t *testing.T) {
	src := `
rules:
  - id: p
    message: m
    severity: INFO
    languages: [python]
    paths:
      include:
        - "src/**"
        - "**/*.py"
      exclude:
        - "**/vendor/**"
    pattern: f(...)
`
	rules, err := Load("r.yaml", src)
	if err != nil {
		t.Fatalf("Load: %s", err)
	}
	p := rules[0].Paths
	if len(p.Include) != 2 || len(p.Exclude) != 1 {
		t.Fatalf("paths = %+v", p)
	}
	if p.Include[0] != "src/**" || p.Exclude[0] != "**/vendor/**" {
		t.Errorf("paths = %+v", p)
	}
}

func TestLoadErrors(t *testing.T) {
	cases := []struct {
		name string
		src  string
		msg  string
	}{
		{"no rules key", "id: x\n", "needs a 'rules' entry"},
		{"rules not a sequence", "rules: 1\n", "must be a sequence"},
		{"empty rules", "rules: []\n", "holds no rule"},
		{"rule not a mapping", "rules:\n  - 1\n", "must be a mapping"},
		{"missing id", "rules:\n  - message: m\n    severity: INFO\n    languages: [python]\n    pattern: f(...)\n", "needs an 'id'"},
		{"missing pattern", "rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n", "needs a 'pattern'"},
		{"missing message", "rules:\n  - id: a\n    pattern: f(...)\n    severity: INFO\n    languages: [python]\n", "needs a 'message'"},
		{"missing languages", "rules:\n  - id: a\n    message: m\n    pattern: f(...)\n", "needs at least one 'languages'"},
		{"bad severity", "rules:\n  - id: a\n    message: m\n    severity: LOW\n    languages: [python]\n    pattern: f(...)\n", "severity"},
		{"unsupported language", "rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [go]\n    pattern: f(...)\n", "language"},
		{"duplicate id", "rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: f(...)\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: f(...)\n", "duplicate rule id"},
		{"unknown field", "rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: f(...)\n    fix: x\n", "unknown field"},
		{"unknown paths field", "rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: f(...)\n    paths:\n      only: x\n", "unknown field"},
		{"paths not a mapping", "rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: f(...)\n    paths: 1\n", "'paths' must be a mapping"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			_, err := Load("r.yaml", c.src)
			if err == nil {
				t.Fatalf("Load: expected an error")
			}
			if !strings.Contains(err.Error(), c.msg) {
				t.Errorf("Load = %q, want it to contain %q", err, c.msg)
			}
			if !strings.Contains(err.Error(), "r.yaml") {
				t.Errorf("Load = %q, want it to name the file", err)
			}
		})
	}
}

func TestLoadAndCompileReportsBadPatterns(t *testing.T) {
	// LoadAndCompile is what the CLI calls: a pattern that does not compile is
	// reported with the file, the rule line and the pattern text.
	cases := []struct {
		src string
		msg string
	}{
		{"rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: \"lambda x: x\"\n", "outside the supported subset"},
		{"rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: \"assert $X\"\n", "must be an expression, an assignment or a return"},
		{"rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: \"...\"\n", "more specific"},
		{"rules:\n  - id: a\n    message: m\n    severity: INFO\n    languages: [python]\n    pattern: \"x = 1\\ny = 2\"\n", "must be one statement"},
	}
	for _, c := range cases {
		_, err := LoadAndCompile("r.yaml", c.src)
		if err == nil {
			t.Fatalf("LoadAndCompile: expected an error")
		}
		if !strings.Contains(err.Error(), c.msg) {
			t.Errorf("LoadAndCompile = %q, want it to contain %q", err, c.msg)
		}
	}
}

func TestLoadReportsBadPatternLineNumber(t *testing.T) {
	src := "rules:\n" +
		"  - id: a\n" +
		"    message: m\n" +
		"    severity: INFO\n" +
		"    languages: [python]\n" +
		"    pattern: \"...\"\n"
	_, err := LoadAndCompile("r.yaml", src)
	if err == nil || !strings.Contains(err.Error(), "line 2") {
		t.Fatalf("err = %v", err)
	}
}
