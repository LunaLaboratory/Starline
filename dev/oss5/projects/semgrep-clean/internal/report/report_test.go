package report

import (
	"bytes"
	"encoding/json"
	"strings"
	"testing"
)

func sample() *Result {
	return &Result{Findings: []Finding{
		{
			RuleID: "avoid-eval", Severity: "ERROR", Path: "app.py",
			StartLine: 20, EndLine: 20, Message: "avoid eval on untrusted input",
			Snippet:  "return eval(request)",
			MetaVars: []MetaVar{{Name: "X", Value: "request", Line: 20}},
		},
		{
			RuleID: "hardcoded-host", Severity: "INFO", Path: "app.py",
			StartLine: 11, EndLine: 11, Message: "a host literal in code is a review smell",
			Snippet: `HOST = "127.0.0.1"`,
		},
	}}
}

func TestSortIsDeterministic(t *testing.T) {
	r := &Result{Findings: []Finding{
		{Path: "b.py", StartLine: 3, RuleID: "z"},
		{Path: "b.py", StartLine: 3, RuleID: "a"},
		{Path: "a.py", StartLine: 9, RuleID: "z"},
		{Path: "a.py", StartLine: 2, RuleID: "z"},
	}}
	for i := 0; i < 10; i++ {
		r.Sort()
		want := []string{"a.py:2:z", "a.py:9:z", "b.py:3:a", "b.py:3:z"}
		var got []string
		for _, f := range r.Findings {
			got = append(got, f.Path+":"+itoa(f.StartLine)+":"+f.RuleID)
		}
		for j := range want {
			if got[j] != want[j] {
				t.Fatalf("iteration %d: got %v, want %v", i, got, want)
			}
		}
	}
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

func TestWriteJSONShape(t *testing.T) {
	var buf bytes.Buffer
	if err := WriteJSON(&buf, sample()); err != nil {
		t.Fatalf("WriteJSON: %s", err)
	}
	// The JSON must be valid and must keep every field, because a consumer
	// must not have to re-read the source.
	var back struct {
		Results []struct {
			RuleID    string `json:"rule_id"`
			Severity  string `json:"severity"`
			Path      string `json:"path"`
			StartLine int    `json:"start_line"`
			EndLine   int    `json:"end_line"`
			Message   string `json:"message"`
			Snippet   string `json:"snippet"`
			MetaVars  []struct {
				Name  string `json:"name"`
				Value string `json:"value"`
				Line  int    `json:"line"`
			} `json:"metavariables"`
		} `json:"results"`
		Errors []Error `json:"errors"`
	}
	if err := json.Unmarshal(buf.Bytes(), &back); err != nil {
		t.Fatalf("unmarshal: %s\n%s", err, buf.String())
	}
	if len(back.Results) != 2 {
		t.Fatalf("results = %d", len(back.Results))
	}
	f := back.Results[0]
	if f.RuleID != "avoid-eval" || f.Severity != "ERROR" || f.Path != "app.py" {
		t.Errorf("finding = %+v", f)
	}
	if f.StartLine != 20 || f.EndLine != 20 {
		t.Errorf("span = %d..%d", f.StartLine, f.EndLine)
	}
	if f.Message == "" || f.Snippet == "" {
		t.Errorf("finding = %+v", f)
	}
	if len(f.MetaVars) != 1 || f.MetaVars[0].Name != "X" || f.MetaVars[0].Value != "request" {
		t.Errorf("metavariables = %+v", f.MetaVars)
	}
	if back.Errors == nil {
		t.Error("errors must be present, even when empty")
	}
}

func TestWriteJSONIsASCIIOnly(t *testing.T) {
	r := &Result{Findings: []Finding{{RuleID: "r", Message: "a message", Snippet: "x = 1"}}}
	var buf bytes.Buffer
	if err := WriteJSON(&buf, r); err != nil {
		t.Fatalf("WriteJSON: %s", err)
	}
	for _, b := range buf.Bytes() {
		if b >= 0x80 {
			t.Fatalf("JSON holds a non-ASCII byte %#x", b)
		}
	}
}

func TestWriteTextShape(t *testing.T) {
	var buf bytes.Buffer
	if err := WriteText(&buf, sample()); err != nil {
		t.Fatalf("WriteText: %s", err)
	}
	out := buf.String()
	for _, want := range []string{
		"app.py:20: avoid eval on untrusted input [avoid-eval]",
		"  return eval(request)",
		"  $X = request",
		"app.py:11: a host literal in code is a review smell [hardcoded-host]",
	} {
		if !strings.Contains(out, want) {
			t.Errorf("WriteText output is missing %q:\n%s", want, out)
		}
	}
}

func TestWriteTextEmptyResultSaysSo(t *testing.T) {
	var buf bytes.Buffer
	if err := WriteText(&buf, &Result{}); err != nil {
		t.Fatalf("WriteText: %s", err)
	}
	if !strings.Contains(buf.String(), "no findings") {
		t.Errorf("got %q", buf.String())
	}
}

func TestWriteTextKeepsErrors(t *testing.T) {
	r := &Result{Errors: []Error{{Kind: "parse", Path: "broken.py", Msg: "line 1: bad"}}}
	var buf bytes.Buffer
	if err := WriteText(&buf, r); err != nil {
		t.Fatalf("WriteText: %s", err)
	}
	if !strings.Contains(buf.String(), "broken.py: parse: line 1: bad") {
		t.Errorf("got %q", buf.String())
	}
}

func TestResultCountsAndEmpty(t *testing.T) {
	if !(&Result{}).Empty() {
		t.Error("an empty result must report Empty")
	}
	if (&Result{}).Count() != 0 {
		t.Error("an empty result must count 0")
	}
	r := sample()
	if r.Empty() {
		t.Error("a result with findings must not report Empty")
	}
	if r.Count() != len(r.Findings) {
		t.Errorf("Count = %d, want %d", r.Count(), len(r.Findings))
	}
}
