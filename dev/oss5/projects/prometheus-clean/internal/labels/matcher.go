package labels

import (
	"fmt"
	"regexp"
)

// MatchType is one of the four Prometheus matcher kinds.
type MatchType int

// The supported matcher types.
const (
	// MatchEqual matches series whose label value is exactly Value.
	MatchEqual MatchType = iota
	// MatchNotEqual matches series whose label value differs from Value.
	MatchNotEqual
	// MatchRegexp matches series whose label value matches the anchored
	// regular expression Value.
	MatchRegexp
	// MatchNotRegexp is the negation of MatchRegexp.
	MatchNotRegexp
)

// String renders the matcher type as the PromQL operator.
func (t MatchType) String() string {
	switch t {
	case MatchEqual:
		return "="
	case MatchNotEqual:
		return "!="
	case MatchRegexp:
		return "=~"
	case MatchNotRegexp:
		return "!~"
	default:
		return fmt.Sprintf("MatchType(%d)", int(t))
	}
}

// Matcher matches the value of a single label.
type Matcher struct {
	Type  MatchType
	Name  string
	Value string
	re    *regexp.Regexp
}

// NewMatcher builds a matcher. For the regexp types Value is a Go regular
// expression that is anchored, i.e. it must match the whole value. Prometheus
// semantics: a regexp that fails to compile is an error.
func NewMatcher(t MatchType, name, value string) (*Matcher, error) {
	m := &Matcher{Type: t, Name: name, Value: value}
	switch t {
	case MatchEqual, MatchNotEqual:
		if name == "" {
			return nil, &EmptyNameError{}
		}
	case MatchRegexp, MatchNotRegexp:
		if name == "" {
			return nil, &EmptyNameError{}
		}
		anchored := "^(?:" + value + ")$"
		re, err := regexp.Compile(anchored)
		if err != nil {
			return nil, fmt.Errorf("labels: bad regexp %q: %w", value, err)
		}
		m.re = re
	default:
		return nil, fmt.Errorf("labels: unknown match type %d", int(t))
	}
	return m, nil
}

// Matches reports whether the given label value satisfies the matcher.
func (m *Matcher) Matches(s string) bool {
	switch m.Type {
	case MatchEqual:
		return s == m.Value
	case MatchNotEqual:
		return s != m.Value
	case MatchRegexp:
		return m.re.MatchString(s)
	case MatchNotRegexp:
		return !m.re.MatchString(s)
	default:
		return false
	}
}

// String renders the matcher in the PromQL form name="value", name!="value",
// name=~"value" or name!~"value".
func (m *Matcher) String() string {
	return fmt.Sprintf("%s%s%q", m.Name, m.Type, m.Value)
}
