package labels

import (
	"reflect"
	"testing"
)

func TestNewSortsAndRejects(t *testing.T) {
	ls, err := New(
		Label{Name: "job", Value: "node"},
		Label{Name: "__name__", Value: "http_requests_total"},
	)
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if ls[0].Name != "__name__" || ls[1].Name != "job" {
		t.Fatalf("labels not sorted: %v", ls)
	}
	if _, err := New(Label{Name: "a", Value: "1"}, Label{Name: "a", Value: "2"}); err == nil {
		t.Fatal("expected duplicate error")
	}
	if _, err := New(Label{Name: "", Value: "x"}); err == nil {
		t.Fatal("expected empty-name error")
	}
}

func TestGetHasMap(t *testing.T) {
	ls, err := New(Label{Name: "job", Value: "node"}, Label{Name: "zone", Value: ""})
	if err != nil {
		t.Fatal(err)
	}
	if v, ok := ls.Get("job"); !ok || v != "node" {
		t.Fatalf("Get(job) = %q, %v", v, ok)
	}
	if _, ok := ls.Get("instance"); ok {
		t.Fatal("Get(instance) should not exist")
	}
	if !ls.Has("zone") {
		t.Fatal("Has(zone) should be true even for empty value")
	}
	m := ls.Map()
	if len(m) != 2 || m["job"] != "node" {
		t.Fatalf("Map = %v", m)
	}
	if got := ls.WithoutEmpty().String(); got != `{job="node"}` {
		t.Fatalf("WithoutEmpty = %s", got)
	}
}

func TestHashStableAndDifferent(t *testing.T) {
	a, _ := New(Label{Name: "job", Value: "node"}, Label{Name: "__name__", Value: "up"})
	b, _ := New(Label{Name: "__name__", Value: "up"}, Label{Name: "job", Value: "node"})
	c, _ := New(Label{Name: "job", Value: "nodex"}, Label{Name: "__name__", Value: "up"})
	if a.Hash() != b.Hash() {
		t.Fatal("same set must hash equally regardless of input order")
	}
	if a.Hash() == c.Hash() {
		t.Fatal("different sets should not collide")
	}
}

func TestString(t *testing.T) {
	empty := Labels{}
	if empty.String() != "{}" {
		t.Fatalf("empty String = %s", empty.String())
	}
	ls, _ := New(Label{Name: "__name__", Value: "up"}, Label{Name: "job", Value: "no\"de"})
	want := `{__name__="up", job="no\"de"}`
	if ls.String() != want {
		t.Fatalf("String = %s want %s", ls.String(), want)
	}
}

func TestEqual(t *testing.T) {
	a, _ := New(Label{Name: "a", Value: "1"})
	b, _ := New(Label{Name: "a", Value: "1"})
	c, _ := New(Label{Name: "a", Value: "2"})
	if !a.Equal(b) || a.Equal(c) {
		t.Fatal("Equal mismatch")
	}
	if a.IsEmpty() || !(Labels{}).IsEmpty() {
		t.Fatal("IsEmpty mismatch")
	}
}

func TestMatcherTypes(t *testing.T) {
	cases := []struct {
		typ    MatchType
		value  string
		inputs []string
		want   []bool
	}{
		{MatchEqual, "up", []string{"up", "down"}, []bool{true, false}},
		{MatchNotEqual, "up", []string{"up", "down"}, []bool{false, true}},
		{MatchRegexp, "2..", []string{"200", "2xx", "30", "2000"}, []bool{true, true, false, false}},
		{MatchRegexp, "a|b", []string{"a", "b", "ab", "c"}, []bool{true, true, false, false}},
		{MatchNotRegexp, "2..", []string{"200", "abc"}, []bool{false, true}},
	}
	for _, c := range cases {
		m, err := NewMatcher(c.typ, "code", c.value)
		if err != nil {
			t.Fatalf("NewMatcher(%v, %q): %v", c.typ, c.value, err)
		}
		for i, in := range c.inputs {
			if got := m.Matches(in); got != c.want[i] {
				t.Errorf("%s vs %q = %v, want %v", m, in, got, c.want[i])
			}
		}
	}
}

func TestMatcherAnchoring(t *testing.T) {
	m, err := NewMatcher(MatchRegexp, "job", "no")
	if err != nil {
		t.Fatal(err)
	}
	if m.Matches("node") {
		t.Fatal("regexp must be anchored, no partial match allowed")
	}
	if !m.Matches("no") {
		t.Fatal("exact value should match")
	}
	m2, _ := NewMatcher(MatchRegexp, "job", "no.*")
	if !m2.Matches("node") {
		t.Fatal("prefix pattern should match")
	}
}

func TestMatcherStringAndErrors(t *testing.T) {
	m, _ := NewMatcher(MatchNotRegexp, "code", "5..")
	if m.String() != `code!~"5.."` {
		t.Fatalf("String = %s", m.String())
	}
	if _, err := NewMatcher(MatchRegexp, "code", "([unclosed"); err == nil {
		t.Fatal("expected regexp compile error")
	}
	if _, err := NewMatcher(MatchType(99), "code", "x"); err == nil {
		t.Fatal("expected unknown match type error")
	}
	if _, err := NewMatcher(MatchEqual, "", "x"); err == nil {
		t.Fatal("expected empty name error")
	}
}

func TestMatcherTableRoundTrip(t *testing.T) {
	// reflect.DeepEqual must consider two identical matchers equal, which the
	// package relies on for selector comparisons in tests.
	m1, _ := NewMatcher(MatchRegexp, "job", "a.*")
	m2, _ := NewMatcher(MatchRegexp, "job", "a.*")
	if !reflect.DeepEqual(m1, m2) {
		t.Fatal("identical matchers should be DeepEqual")
	}
}
