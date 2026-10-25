// Package scan walks a tree of files, reads the ones it owns, runs every rule
// over them and collects the findings.
//
// The design choices that matter:
//
//   - only ".py" files are read, because the only language implemented is the
//     Python-like subset. A rule that asks for another language cannot be
//     loaded in the first place.
//   - a file that does not lex or parse is reported as an error and skipped;
//     a partial read would produce findings at the wrong line.
//   - the exit code is 1 when there are findings, 2 when there are errors
//     that stopped the scan, and 0 otherwise. The caller decides which of 0
//     and 1 is a failure for its own build.
package scan

import (
	"os"
	"path/filepath"
	"strconv"
	"strings"

	"lunalabs.projects/software/oss5/semgrepclean/internal/pattern"
	"lunalabs.projects/software/oss5/semgrepclean/internal/pyparse"
	"lunalabs.projects/software/oss5/semgrepclean/internal/report"
	"lunalabs.projects/software/oss5/semgrepclean/internal/rule"
)

// Target is one file to scan, already read.
type Target struct {
	Path  string
	Src   string
	Lines []string
}

// Options configures a scan.
type Options struct {
	// Rules are the compiled rules to run, in the order they were loaded.
	Rules []*rule.Compiled
	// Include is the global include filter; empty means everything.
	Include []string
	// Exclude is the global exclude filter; it wins over Include.
	Exclude []string
	// MaxFileSize is the largest file read, in bytes. 0 means no limit.
	MaxFileSize int64
}

// Scan runs the rules over the targets and returns the result.
func Scan(opts Options, targets []Target) *report.Result {
	out := &report.Result{Findings: []report.Finding{}, Errors: []report.Error{}}
	for _, tgt := range targets {
		f, errs := scanOne(opts.Rules, tgt)
		out.Findings = append(out.Findings, f...)
		out.Errors = append(out.Errors, errs...)
	}
	out.Sort()
	return out
}

func scanOne(rules []*rule.Compiled, tgt Target) ([]report.Finding, []report.Error) {
	res := pyparse.Parse(tgt.Path, tgt.Src)
	if res.Failed() {
		return nil, []report.Error{{
			Kind: "parse",
			Path: tgt.Path,
			Msg:  "line " + strconv.Itoa(res.Errors[0].Line) + ": " + res.Errors[0].Msg,
		}}
	}
	var out []report.Finding
	for _, r := range rules {
		if !matchPaths(tgt.Path, r.Rule.Paths) {
			continue
		}
		for _, site := range pattern.Find(res.File, r.Pat) {
			out = append(out, build(tgt, r, site))
		}
	}
	return out, nil
}

// build turns one matched site into a reported finding.
func build(tgt Target, r *rule.Compiled, site pattern.Site) report.Finding {
	f := report.Finding{
		RuleID:    r.Rule.ID,
		Severity:  r.Rule.Severity,
		Path:      tgt.Path,
		StartLine: site.StartLine,
		EndLine:   site.EndLine,
		Message:   r.Rule.Message,
		Snippet:   snippet(tgt, site),
		MetaVars:  metavars(site),
	}
	return f
}

// metavars lists the bindings of a site in the order they were bound, which
// is the order the pattern spells them. A site that binds nothing reports an
// empty list rather than null, so that a consumer never has to check.
func metavars(site pattern.Site) []report.MetaVar {
	out := make([]report.MetaVar, 0, len(site.Bindings.Names()))
	for _, n := range site.Bindings.Names() {
		out = append(out, report.MetaVar{
			Name:  n,
			Value: site.Bindings.Text(n),
			Line:  site.Bindings.Line(n),
		})
	}
	return out
}

// snippet returns the lines a site covers, single spaced and trimmed of the
// indentation of the first line, so that the JSON stays readable.
func snippet(tgt Target, site pattern.Site) string {
	if site.StartLine < 1 || site.StartLine > len(tgt.Lines) {
		return ""
	}
	end := site.EndLine
	if end < site.StartLine || end > len(tgt.Lines) {
		end = site.StartLine
	}
	parts := tgt.Lines[site.StartLine-1 : end]
	trim := leadingSpaces(parts[0])
	for i, p := range parts {
		if len(p) >= trim {
			parts[i] = p[trim:]
		} else {
			parts[i] = strings.TrimLeft(p, " ")
		}
	}
	return strings.Join(parts, " ")
}

func leadingSpaces(s string) int {
	n := 0
	for n < len(s) && s[n] == ' ' {
		n++
	}
	return n
}

// matchPaths reports whether rel is accepted by the filters of one rule. An
// empty Include accepts everything; Exclude wins.
func matchPaths(rel string, p rule.Paths) bool {
	for _, ex := range p.Exclude {
		if MatchGlob(ex, rel) {
			return false
		}
	}
	if len(p.Include) == 0 {
		return true
	}
	for _, in := range p.Include {
		if MatchGlob(in, rel) {
			return true
		}
	}
	return false
}

// Expand turns the command line targets into read targets. A target that is
// a directory is walked, and the paths of the files under it are reported
// relative to it, which is what a path filter and a report both want. Only
// ".py" files are kept. A target that is a file is read whatever its name, so
// that an explicitly named file is never skipped.
func Expand(paths []string, opts Options) ([]Target, []report.Error) {
	var out []Target
	var errs []report.Error
	for _, p := range paths {
		info, err := os.Stat(p)
		if err != nil {
			errs = append(errs, report.Error{Kind: "io", Path: p, Msg: err.Error()})
			continue
		}
		if !info.IsDir() {
			out = append(out, readOne(p, p, opts, &errs))
			continue
		}
		filepath.WalkDir(p, func(path string, d os.DirEntry, err error) error {
			if err != nil {
				errs = append(errs, report.Error{Kind: "io", Path: path, Msg: err.Error()})
				return nil
			}
			if d.IsDir() {
				return nil
			}
			if filepath.Ext(path) != ".py" {
				return nil
			}
			rel := relTo(p, path)
			if !Accept(opts.Include, opts.Exclude, rel) {
				return nil
			}
			out = append(out, readOne(path, rel, opts, &errs))
			return nil
		})
	}
	return out, errs
}

// readOne reads path and reports it as name, or records why it could not be
// read.
func readOne(path, name string, opts Options, errs *[]report.Error) Target {
	t, err := Read(path)
	if err != nil {
		*errs = append(*errs, report.Error{Kind: "io", Path: name, Msg: err.Error()})
		return Target{}
	}
	if opts.MaxFileSize > 0 && int64(len(t.Src)) > opts.MaxFileSize {
		*errs = append(*errs, report.Error{Kind: "size", Path: name, Msg: "file is larger than the configured maximum"})
		return Target{}
	}
	t.Path = name
	return t
}

// relTo is path relative to root, with the separators of the platform turned
// into slashes so that a pattern is written the same way everywhere.
func relTo(root, path string) string {
	rel, err := filepath.Rel(root, path)
	if err != nil {
		rel = path
	}
	return toSlash(rel)
}

// Read reads one file and splits it into lines for the snippet renderer.
func Read(path string) (Target, error) {
	b, err := os.ReadFile(path)
	if err != nil {
		return Target{}, err
	}
	src := strings.ReplaceAll(string(b), "\r\n", "\n")
	return Target{
		Path:  toSlash(path),
		Src:   src,
		Lines: strings.Split(src, "\n"),
	}, nil
}

// Accept reports whether a path passes the global include/exclude filters.
func Accept(include, exclude []string, rel string) bool {
	for _, ex := range exclude {
		if MatchGlob(ex, rel) {
			return false
		}
	}
	if len(include) == 0 {
		return true
	}
	for _, in := range include {
		if MatchGlob(in, rel) {
			return true
		}
	}
	return false
}
