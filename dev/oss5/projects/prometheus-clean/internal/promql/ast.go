package promql

import (
	"fmt"
	"strings"
	"time"

	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
)

// Expr is a parsed PromQL expression.
type Expr interface {
	// String renders the expression again.
	String() string
}

// VectorSelector picks series by matchers. With a Window it is a range
// selector, i.e. the input of rate().
type VectorSelector struct {
	Name     string
	Matchers []*labels.Matcher
	Window   time.Duration // 0 for an instant selector
}

func (vs *VectorSelector) String() string {
	var b strings.Builder
	b.WriteString(vs.Name)
	var shown []*labels.Matcher
	for _, m := range vs.Matchers {
		// The implicit __name__ matcher that the parser adds for
		// `metric{...}` is not shown again.
		if m.Name == "__name__" && m.Type == labels.MatchEqual && m.Value == vs.Name {
			continue
		}
		shown = append(shown, m)
	}
	if len(shown) > 0 {
		b.WriteString("{")
		for i, m := range shown {
			if i > 0 {
				b.WriteString(",")
			}
			b.WriteString(m.String())
		}
		b.WriteString("}")
	}
	if vs.Window > 0 {
		fmt.Fprintf(&b, "[%s]", durationString(vs.Window))
	}
	return b.String()
}

// NumberLiteral is a scalar literal.
type NumberLiteral struct {
	Value float64
}

func (nl *NumberLiteral) String() string { return strings.TrimRight(fmt.Sprintf("%g", nl.Value), "0") }

// Call is a function call, e.g. rate(x[5m]).
type Call struct {
	Func string
	Args []Expr
}

func (c *Call) String() string {
	parts := make([]string, len(c.Args))
	for i, a := range c.Args {
		parts[i] = a.String()
	}
	return fmt.Sprintf("%s(%s)", c.Func, strings.Join(parts, ","))
}

// Binary is an arithmetic expression. Op is one of + - * /.
type Binary struct {
	Op       string
	LHS, RHS Expr
}

func (b *Binary) String() string { return fmt.Sprintf("%s %s %s", b.LHS, b.Op, b.RHS) }

// Aggregation is sum/avg/min/max/count, optionally grouped by or without a
// label set.
type Aggregation struct {
	Func     string
	By       bool // true: group by Grouping, false: group by everything else
	Grouping []string
	Expr     Expr
}

func (a *Aggregation) String() string {
	var b strings.Builder
	b.WriteString(a.Func)
	b.WriteString("(")
	if len(a.Grouping) > 0 {
		if a.By {
			b.WriteString("by (")
		} else {
			b.WriteString("without (")
		}
		b.WriteString(strings.Join(a.Grouping, ", "))
		b.WriteString(") ")
	}
	b.WriteString(a.Expr.String())
	b.WriteString(")")
	return b.String()
}

// durationString renders a duration the way PromQL does: no leading zeros,
// and the largest whole unit first.
func durationString(d time.Duration) string {
	var b strings.Builder
	rest := d
	for _, unit := range []struct {
		name string
		d    time.Duration
	}{
		{"w", 7 * 24 * time.Hour},
		{"d", 24 * time.Hour},
		{"h", time.Hour},
		{"m", time.Minute},
		{"s", time.Second},
		{"ms", time.Millisecond},
	} {
		if rest >= unit.d {
			n := rest / unit.d
			rest -= n * unit.d
			fmt.Fprintf(&b, "%d%s", n, unit.name)
		}
	}
	if b.Len() == 0 {
		return "0s"
	}
	return b.String()
}
