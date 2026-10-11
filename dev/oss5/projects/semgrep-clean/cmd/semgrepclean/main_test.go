package main

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// writeTree lays out a tree on disk and returns its root.
func writeTree(t *testing.T, files map[string]string) string {
	t.Helper()
	root := t.TempDir()
	for name, body := range files {
		p := filepath.Join(root, name)
		if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
			t.Fatalf("mkdir: %s", err)
		}
		if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
			t.Fatalf("write %s: %s", name, err)
		}
	}
	return root
}

const ruleFile = `rules:
  - id: avoid-eval
    message: avoid eval on untrusted input
    severity: ERROR
    languages: [python]
    pattern: |
      eval($X)
  - id: no-in-tests
    message: nothing should match in a test file
    severity: WARNING
    languages: [python]
    paths:
      exclude:
        - "**/test_*.py"
    pattern: |
      print(...)
`

func TestRunJSONFindsMatches(t *testing.T) {
	root := writeTree(t, map[string]string{
		"rules.yaml": ruleFile,
		"app.py":     "def f(request):\n    return eval(request)\n",
		"go.py":      "x = eval(1)\n",
	})
	var out, errBuf bytes.Buffer
	code := run([]string{"--rules", filepath.Join(root, "rules.yaml"), root}, &out, &errBuf)
	if code != exitFindings {
		t.Fatalf("code = %d, want %d (stderr: %s)", code, exitFindings, errBuf.String())
	}
	for _, want := range []string{`"rule_id": "avoid-eval"`, `"name": "X"`, `"value": "request"`, "app.py", "go.py"} {
		if !strings.Contains(out.String(), want) {
			t.Errorf("output is missing %q:\n%s", want, out.String())
		}
	}
	// The second rule must skip the test file.
	if strings.Contains(out.String(), "no-in-tests") {
		t.Errorf("a rule that excludes test files matched one:\n%s", out.String())
	}
}

func TestRunTextOutput(t *testing.T) {
	root := writeTree(t, map[string]string{
		"rules.yaml": ruleFile,
		"app.py":     "def f(request):\n    return eval(request)\n",
	})
	var out, errBuf bytes.Buffer
	code := run([]string{"--text", "--rules", filepath.Join(root, "rules.yaml"), root}, &out, &errBuf)
	if code != exitFindings {
		t.Fatalf("code = %d, want %d (stderr: %s)", code, exitFindings, errBuf.String())
	}
	if !strings.Contains(out.String(), "app.py:2: avoid eval on untrusted input [avoid-eval]") {
		t.Errorf("output = %s", out.String())
	}
	if !strings.Contains(out.String(), "$X = request") {
		t.Errorf("output = %s", out.String())
	}
}

func TestRunNoFindings(t *testing.T) {
	root := writeTree(t, map[string]string{
		"rules.yaml": ruleFile,
		"app.py":     "x = 1\n",
	})
	var out, errBuf bytes.Buffer
	code := run([]string{"--rules", filepath.Join(root, "rules.yaml"), root}, &out, &errBuf)
	if code != exitOK {
		t.Fatalf("code = %d, want %d (stderr: %s)", code, exitOK, errBuf.String())
	}
}

func TestRunExcludesAndIncludes(t *testing.T) {
	root := writeTree(t, map[string]string{
		"rules.yaml": ruleFile,
		"a/app.py":   "eval(1)\n",
		"b/app.py":   "eval(2)\n",
	})
	var out, errBuf bytes.Buffer
	code := run([]string{
		"--rules", filepath.Join(root, "rules.yaml"),
		"--exclude", "b/**",
		root,
	}, &out, &errBuf)
	if code != exitFindings {
		t.Fatalf("code = %d, want %d (stderr: %s)", code, exitFindings, errBuf.String())
	}
	if !strings.Contains(out.String(), "a/app.py") || strings.Contains(out.String(), "b/app.py") {
		t.Errorf("the exclude filter did not hold:\n%s", out.String())
	}
}

func TestRunRequiresRules(t *testing.T) {
	var out, errBuf bytes.Buffer
	if code := run(nil, &out, &errBuf); code != exitError {
		t.Fatalf("code = %d, want %d", code, exitError)
	}
	if !strings.Contains(errBuf.String(), "--rules") {
		t.Errorf("stderr = %q", errBuf.String())
	}
}

func TestRunUnknownRuleFileFails(t *testing.T) {
	var out, errBuf bytes.Buffer
	if code := run([]string{"--rules", "does-not-exist.yaml", "."}, &out, &errBuf); code != exitError {
		t.Fatalf("code = %d, want %d", code, exitError)
	}
}

func TestRunBadRuleFileFails(t *testing.T) {
	root := writeTree(t, map[string]string{
		"rules.yaml": "rules:\n  - id: a\n    severity: INFO\n    languages: [python]\n    pattern: f(...)\n",
		"app.py":     "f(1)\n",
	})
	var out, errBuf bytes.Buffer
	code := run([]string{"--rules", filepath.Join(root, "rules.yaml"), root}, &out, &errBuf)
	if code != exitError {
		t.Fatalf("code = %d, want %d", code, exitError)
	}
	if !strings.Contains(errBuf.String(), "message") {
		t.Errorf("stderr = %q", errBuf.String())
	}
}

func TestRunEmptyDirectoryIsClean(t *testing.T) {
	root := writeTree(t, map[string]string{
		"rules.yaml": ruleFile,
		"notes.txt":  "eval(1)\n",
	})
	var out, errBuf bytes.Buffer
	if code := run([]string{"--rules", filepath.Join(root, "rules.yaml"), root}, &out, &errBuf); code != exitOK {
		t.Fatalf("code = %d, want %d (stderr: %s)", code, exitOK, errBuf.String())
	}
}

func TestRunFindingsWinOverErrors(t *testing.T) {
	// A run that found something and hit one broken file reports the findings
	// and exits 1: the finding is what the caller acts on.
	root := writeTree(t, map[string]string{
		"rules.yaml": ruleFile,
		"good.py":    "eval(1)\n",
		"bad.py":     "def broken(:\n",
	})
	var out, errBuf bytes.Buffer
	code := run([]string{"--rules", filepath.Join(root, "rules.yaml"), root}, &out, &errBuf)
	if code != exitFindings {
		t.Fatalf("code = %d, want %d", code, exitFindings)
	}
	if !strings.Contains(out.String(), "good.py") {
		t.Errorf("output is missing the finding:\n%s", out.String())
	}
	if !strings.Contains(out.String(), "bad.py") {
		t.Errorf("output is missing the error:\n%s", out.String())
	}
}

func TestRunOnlyErrorsIsNotACleanRun(t *testing.T) {
	// Nothing found and something failed cannot be read as clean.
	root := writeTree(t, map[string]string{
		"rules.yaml": ruleFile,
		"bad.py":     "def broken(:\n",
	})
	var out, errBuf bytes.Buffer
	if code := run([]string{"--rules", filepath.Join(root, "rules.yaml"), root}, &out, &errBuf); code != exitError {
		t.Fatalf("code = %d, want %d", code, exitError)
	}
}

func TestRunVersion(t *testing.T) {
	var out, errBuf bytes.Buffer
	if code := run([]string{"--version"}, &out, &errBuf); code != exitOK {
		t.Fatalf("code = %d, want %d", code, exitOK)
	}
	if !strings.HasPrefix(out.String(), "semgrepclean ") {
		t.Errorf("out = %q", out.String())
	}
}
