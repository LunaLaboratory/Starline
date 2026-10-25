// Package rule loads a rule file into the model the scanner runs.
//
// The accepted fields are the ones the subset defines: id, pattern, message,
// severity, languages and paths. A rule file is a mapping with a "rules"
// sequence, every entry of which is a mapping. Anything else is an error with
// the line it was found on, because a rule that is silently half read is worse
// than no rule at all.
package rule

import (
	"fmt"

	"lunalabs.projects/software/oss5/semgrepclean/internal/pattern"
	"lunalabs.projects/software/oss5/semgrepclean/internal/ruleyaml"
)

// Severities the scanner reports. They are the levels the tool itself emits;
// a rule that names another one is rejected.
const (
	SevInfo    = "INFO"
	SevWarning = "WARNING"
	SevError   = "ERROR"
)

// Language is the only language the subset parses.
const Language = "python"

// Rule is one loaded rule, before its pattern has been compiled.
type Rule struct {
	ID        string
	Pattern   string
	Message   string
	Severity  string
	Languages []string
	Paths     Paths
	Line      int
}

// Paths is the include/exclude filter of a rule. An empty Include matches
// everything; an entry of Exclude wins over Include.
type Paths struct {
	Include []string
	Exclude []string
}

// Empty reports whether a rule constrains paths at all.
func (p Paths) Empty() bool { return len(p.Include) == 0 && len(p.Exclude) == 0 }

// Compiled is a rule whose pattern has been compiled and is ready to run.
type Compiled struct {
	Rule *Rule
	Pat  *pattern.Pattern
}

// Compile compiles the pattern of r.
func Compile(r *Rule) (*Compiled, error) {
	p, err := pattern.Compile(r.Pattern)
	if err != nil {
		return nil, fmt.Errorf("rule %q: %s", r.ID, err)
	}
	return &Compiled{Rule: r, Pat: p}, nil
}

// Load reads the YAML subset of src and returns the rules it holds. path is
// only used for messages.
func Load(path, src string) ([]*Rule, error) {
	root, err := ruleyaml.Parse(src)
	if err != nil {
		return nil, fmt.Errorf("%s: %s", path, err)
	}
	rulesNode, ok := root.Get("rules")
	if !ok {
		return nil, fmt.Errorf("%s: line %d: a rule file needs a 'rules' entry", path, root.Line)
	}
	if rulesNode.Kind != ruleyaml.KindSequence {
		return nil, fmt.Errorf("%s: line %d: 'rules' must be a sequence", path, rulesNode.Line)
	}
	if len(rulesNode.Items) == 0 {
		return nil, fmt.Errorf("%s: line %d: 'rules' holds no rule", path, rulesNode.Line)
	}
	out := make([]*Rule, 0, len(rulesNode.Items))
	seen := map[string]bool{}
	for i, item := range rulesNode.Items {
		r, err := loadOne(path, item, i)
		if err != nil {
			return nil, err
		}
		if seen[r.ID] {
			return nil, fmt.Errorf("%s: line %d: duplicate rule id %q", path, r.Line, r.ID)
		}
		seen[r.ID] = true
		out = append(out, r)
	}
	return out, nil
}

// LoadAndCompile reads a rule file and compiles the pattern of every rule in
// it, so that a broken pattern is reported with the file and the line it came
// from instead of at scan time.
func LoadAndCompile(path, src string) ([]*Compiled, error) {
	rules, err := Load(path, src)
	if err != nil {
		return nil, err
	}
	out := make([]*Compiled, 0, len(rules))
	for _, r := range rules {
		c, err := Compile(r)
		if err != nil {
			return nil, fmt.Errorf("%s: line %d: %s", path, r.Line, err)
		}
		out = append(out, c)
	}
	return out, nil
}

func loadOne(path string, item *ruleyaml.Node, idx int) (*Rule, error) {
	if item.Kind != ruleyaml.KindMapping {
		return nil, fmt.Errorf("%s: line %d: rule %d must be a mapping", path, item.Line, idx+1)
	}
	r := &Rule{Line: item.Line, Severity: SevError}
	for _, key := range item.Keys {
		v := item.Fields[key]
		switch key {
		case "id":
			r.ID = v.Scalar
		case "pattern":
			r.Pattern = v.Scalar
		case "message":
			r.Message = v.Scalar
		case "severity":
			r.Severity = v.Scalar
		case "languages":
			r.Languages = v.Strings()
		case "paths":
			if err := loadPaths(path, v, r); err != nil {
				return nil, err
			}
		default:
			return nil, fmt.Errorf("%s: line %d: unknown field %q in a rule; the supported subset takes id, pattern, message, severity, languages and paths", path, v.Line, key)
		}
	}
	if err := validate(path, r); err != nil {
		return nil, err
	}
	return r, nil
}

func loadPaths(path string, v *ruleyaml.Node, r *Rule) error {
	if v.Kind != ruleyaml.KindMapping {
		return fmt.Errorf("%s: line %d: 'paths' must be a mapping", path, v.Line)
	}
	for _, key := range v.Keys {
		child := v.Fields[key]
		switch key {
		case "include", "exclude":
			if child.Kind != ruleyaml.KindSequence {
				return fmt.Errorf("%s: line %d: 'paths.%s' must be a sequence", path, child.Line, key)
			}
			if key == "include" {
				r.Paths.Include = child.Strings()
			} else {
				r.Paths.Exclude = child.Strings()
			}
		default:
			return fmt.Errorf("%s: line %d: unknown field %q under 'paths'; only 'include' and 'exclude' are defined", path, child.Line, key)
		}
	}
	return nil
}

func validate(path string, r *Rule) error {
	switch {
	case r.ID == "":
		return fmt.Errorf("%s: line %d: a rule needs an 'id'", path, r.Line)
	case r.Pattern == "":
		return fmt.Errorf("%s: line %d: rule %q needs a 'pattern'", path, r.Line, r.ID)
	case r.Message == "":
		return fmt.Errorf("%s: line %d: rule %q needs a 'message'", path, r.Line, r.ID)
	}
	switch r.Severity {
	case SevInfo, SevWarning, SevError:
	default:
		return fmt.Errorf("%s: line %d: rule %q has severity %q; the supported values are INFO, WARNING and ERROR", path, r.Line, r.ID, r.Severity)
	}
	if len(r.Languages) == 0 {
		return fmt.Errorf("%s: line %d: rule %q needs at least one 'languages' entry", path, r.Line, r.ID)
	}
	for _, lang := range r.Languages {
		if lang != Language {
			return fmt.Errorf("%s: line %d: rule %q asks for language %q; only %q is implemented", path, r.Line, r.ID, lang, Language)
		}
	}
	return nil
}
