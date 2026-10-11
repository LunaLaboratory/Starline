// Package report renders the result of a scan as JSON or as text.
//
// The JSON shape is the contract with anything that consumes this tool, so it
// is documented in SPEC.md and is the reason a field is never dropped here:
// a consumer that has to re-read the source to know which rule matched has to
// parse Python again.
package report

import (
	"encoding/json"
	"fmt"
	"io"
	"strings"
)

// MetaVar is one metavariable binding of a finding.
type MetaVar struct {
	Name  string `json:"name"`
	Value string `json:"value"`
	Line  int    `json:"line"`
}

// Finding is one match of one rule in one file.
type Finding struct {
	RuleID    string    `json:"rule_id"`
	Severity  string    `json:"severity"`
	Path      string    `json:"path"`
	StartLine int       `json:"start_line"`
	EndLine   int       `json:"end_line"`
	Message   string    `json:"message"`
	Snippet   string    `json:"snippet"`
	MetaVars  []MetaVar `json:"metavariables"`
}

// Error is one file or rule that could not be read. It is reported instead of
// being raised, so that one bad file does not hide every match after it.
type Error struct {
	Kind string `json:"kind"`
	Path string `json:"path"`
	Msg  string `json:"message"`
}

// Result is the whole scan: the findings, sorted, and the errors.
type Result struct {
	Findings []Finding `json:"results"`
	Errors   []Error   `json:"errors"`
}

// Empty reports whether the scan produced nothing at all.
func (r Result) Empty() bool { return len(r.Findings) == 0 }

// Count returns the number of findings.
func (r Result) Count() int { return len(r.Findings) }

// Sort orders the findings deterministically: by path, then by the first
// line, then by the last line, then by rule id. Two runs over the same tree
// must produce the same bytes, which is what lets a CI job diff them.
func (r *Result) Sort() {
	sortFindings(r.Findings)
}

func sortFindings(f []Finding) {
	for i := 1; i < len(f); i++ {
		for j := i; j > 0 && less(f[j], f[j-1]); j-- {
			f[j], f[j-1] = f[j-1], f[j]
		}
	}
}

func less(a, b Finding) bool {
	if a.Path != b.Path {
		return a.Path < b.Path
	}
	if a.StartLine != b.StartLine {
		return a.StartLine < b.StartLine
	}
	if a.EndLine != b.EndLine {
		return a.EndLine < b.EndLine
	}
	return a.RuleID < b.RuleID
}

// normalize makes sure a result marshals as an empty list rather than null,
// so that a consumer never has to check for the difference.
func (r *Result) normalize() {
	if r.Findings == nil {
		r.Findings = []Finding{}
	}
	if r.Errors == nil {
		r.Errors = []Error{}
	}
}

// WriteJSON writes the result as indented JSON with a trailing newline.
func WriteJSON(w io.Writer, r *Result) error {
	r.normalize()
	enc := json.NewEncoder(w)
	enc.SetIndent("", "  ")
	return enc.Encode(r)
}

// WriteText writes the findings one per line, and the errors after them.
//
// The format is "path:line: message [rule]", the shape an editor opens at a
// line, followed by the matched snippet indented under it. That is the whole
// contract: no colour, no summarising that hides a finding.
func WriteText(w io.Writer, r *Result) error {
	r.normalize()
	var sb strings.Builder
	for _, f := range r.Findings {
		fmt.Fprintf(&sb, "%s:%d: %s [%s]\n", f.Path, f.StartLine, f.Message, f.RuleID)
		if f.Snippet != "" {
			fmt.Fprintf(&sb, "  %s\n", f.Snippet)
		}
		for _, m := range f.MetaVars {
			fmt.Fprintf(&sb, "  $%s = %s\n", m.Name, m.Value)
		}
	}
	for _, e := range r.Errors {
		fmt.Fprintf(&sb, "%s: %s: %s\n", e.Path, e.Kind, e.Msg)
	}
	if len(r.Findings) == 0 && len(r.Errors) == 0 {
		sb.WriteString("no findings\n")
	}
	_, err := io.WriteString(w, sb.String())
	return err
}
