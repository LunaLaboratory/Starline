package promql

import (
	"testing"
	"time"

	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
)

func TestParseSelectors(t *testing.T) {
	cases := []struct {
		in   string
		want string
	}{
		{"up", `up`},
		{"up{job=\"api\"}", `up{job="api"}`},
		{"up{job=\"api\",code=~\"2..\"}", `up{job="api",code=~"2.."}`},
		{"{__name__=\"up\"}", `{__name__="up"}`},
		{"http_requests_total[5m]", `http_requests_total[5m]`},
		{"metric[1h30m]", `metric[1h30m]`},
		{"metric[1500ms]", `metric[1s500ms]`},
		{"metric[2d]", `metric[2d]`},
		{"metric[1w]", `metric[1w]`},
	}
	for _, c := range cases {
		expr, err := Parse(c.in)
		if err != nil {
			t.Fatalf("Parse(%q): %v", c.in, err)
		}
		if expr.String() != c.want {
			t.Errorf("Parse(%q).String() = %q, want %q", c.in, expr.String(), c.want)
		}
	}
}

func TestParseSelectorMatchers(t *testing.T) {
	expr, err := Parse(`http_requests_total{job="api", code=~"2..", code!="200"}`)
	if err != nil {
		t.Fatal(err)
	}
	vs, ok := expr.(*VectorSelector)
	if !ok {
		t.Fatalf("got %T, want *VectorSelector", expr)
	}
	if vs.Name != "http_requests_total" {
		t.Fatalf("name = %q", vs.Name)
	}
	if len(vs.Matchers) != 4 {
		t.Fatalf("got %d matchers, want 4: %v", len(vs.Matchers), vs.Matchers)
	}
	// The metric name is prepended as an __name__ matcher.
	if vs.Matchers[0].Name != "__name__" || vs.Matchers[0].Type != labels.MatchEqual {
		t.Fatalf("first matcher = %v", vs.Matchers[0])
	}
	if vs.Matchers[1].Type != labels.MatchEqual || vs.Matchers[1].Name != "job" {
		t.Fatalf("second matcher = %v", vs.Matchers[1])
	}
	if vs.Matchers[2].Type != labels.MatchRegexp || vs.Matchers[3].Type != labels.MatchNotEqual {
		t.Fatalf("matcher types = %v %v", vs.Matchers[2].Type, vs.Matchers[3].Type)
	}
	// A matcher on __name__ inside the braces together with a metric name is
	// rejected, {__name__="up"} alone is the supported form.
	expr, err = Parse(`metric{__name__="up"}`)
	if err == nil {
		t.Fatal("expected an error when the metric name is set twice")
	}
	expr, err = Parse(`{__name__="up"}`)
	if err != nil {
		t.Fatal(err)
	}
	got, _ := expr.(*VectorSelector)
	if len(got.Matchers) != 1 || got.Matchers[0].Value != "up" {
		t.Fatalf("matchers = %v", got.Matchers)
	}
}

func TestParseArithmeticAndPrecedence(t *testing.T) {
	// * and / bind tighter than + and -, and both are left associative:
	// (1 + (2 * 3)) - (4 / 2). The rendered form drops the redundant parens.
	expr, err := Parse("1 + 2 * 3 - 4 / 2")
	if err != nil {
		t.Fatal(err)
	}
	if expr.String() != "1 + 2 * 3 - 4 / 2" {
		t.Fatalf("String() = %q", expr.String())
	}
	b, ok := expr.(*Binary)
	if !ok || b.Op != "-" {
		t.Fatalf("top level = %+v", expr)
	}
	rhs, ok := b.RHS.(*Binary)
	if !ok || rhs.Op != "/" {
		t.Fatalf("right hand side = %+v", b.RHS)
	}
	if _, err := Parse("up + "); err == nil {
		t.Fatal("expected an error for a dangling operator")
	}
	if _, err := Parse("up 2"); err == nil {
		t.Fatal("expected an error for a trailing number")
	}
	if _, err := Parse("(up + 1"); err == nil {
		t.Fatal("expected an error for a missing right paren")
	}
	// Unary minus.
	expr, err = Parse("-up")
	if err != nil {
		t.Fatal(err)
	}
	if _, ok := expr.(*Binary); !ok {
		t.Fatalf("got %T, want *Binary", expr)
	}
}

func TestParseFunctionsAndAggregations(t *testing.T) {
	expr, err := Parse("rate(http_requests_total[5m])")
	if err != nil {
		t.Fatal(err)
	}
	call, ok := expr.(*Call)
	if !ok || call.Func != "rate" || len(call.Args) != 1 {
		t.Fatalf("got %+v", expr)
	}
	vs, ok := call.Args[0].(*VectorSelector)
	if !ok || vs.Window != 5*time.Minute {
		t.Fatalf("argument = %+v", call.Args[0])
	}
	for _, in := range []string{
		"sum(up)",
		"sum by (job) (up)",
		"sum without (job, code) (up)",
		"avg(job_total)",
		"count(up)",
	} {
		expr, err := Parse(in)
		if err != nil {
			t.Fatalf("Parse(%q): %v", in, err)
		}
		agg, ok := expr.(*Aggregation)
		if !ok {
			t.Fatalf("Parse(%q) = %T, want *Aggregation", in, expr)
		}
		if agg.String() == "" {
			t.Fatal("empty String()")
		}
	}
	agg, err := Parse("sum by (job) (up)")
	if err != nil {
		t.Fatal(err)
	}
	if !agg.(*Aggregation).By || len(agg.(*Aggregation).Grouping) != 1 {
		t.Fatalf("grouping = %+v", agg)
	}
	agg, err = Parse("sum without (job, code) (up)")
	if err != nil {
		t.Fatal(err)
	}
	if agg.(*Aggregation).By || len(agg.(*Aggregation).Grouping) != 2 {
		t.Fatalf("grouping = %+v", agg)
	}
}

func TestParseErrors(t *testing.T) {
	bad := []string{
		"",
		"up{",
		"up{job}",
		"up{job=~}",
		"up{job=\"a\"",
		"up{job=a}",
		"up[5]",
		"up[5x]",
		"rate(up)",
		"rate(up[5m]",
		"rate()",
		"rate(up[5m], 2)",
		"sum(",
		"sum by (job) up",
		"up + ",
		"1 +",
		"up{)",
		"up{}",
		"metric{,\"a\"=\"b\"}",
		"up!=\"1\"",
		"up = \"1\"",
	}
	for _, in := range bad {
		if _, err := Parse(in); err == nil {
			t.Errorf("Parse(%q): expected an error", in)
		}
	}
}

func TestDurationString(t *testing.T) {
	cases := map[time.Duration]string{
		5 * time.Minute:            "5m",
		90 * time.Second:           "1m30s",
		1500 * time.Millisecond:    "1s500ms",
		25 * time.Hour:             "1d1h",
		336 * time.Hour:            "2w",
		time.Hour + 30*time.Minute: "1h30m",
	}
	for d, want := range cases {
		if got := durationString(d); got != want {
			t.Errorf("durationString(%v) = %q, want %q", d, got, want)
		}
	}
}
