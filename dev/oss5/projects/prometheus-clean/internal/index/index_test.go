package index

import (
	"testing"

	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
)

func mustLabels(t *testing.T, pairs ...string) labels.Labels {
	t.Helper()
	var ls []labels.Label
	for i := 0; i+1 < len(pairs); i += 2 {
		ls = append(ls, labels.Label{Name: pairs[i], Value: pairs[i+1]})
	}
	out, err := labels.New(ls...)
	if err != nil {
		t.Fatalf("labels.New: %v", err)
	}
	return out
}

func mustMatcher(t *testing.T, typ labels.MatchType, name, value string) *labels.Matcher {
	t.Helper()
	m, err := labels.NewMatcher(typ, name, value)
	if err != nil {
		t.Fatalf("NewMatcher(%s, %q, %q): %v", typ, name, value, err)
	}
	return m
}

func fill(t *testing.T) *Index {
	t.Helper()
	ix := New()
	sets := [][]string{
		{"__name__", "http_requests_total", "job", "api", "code", "200"},
		{"__name__", "http_requests_total", "job", "api", "code", "500"},
		{"__name__", "http_requests_total", "job", "web", "code", "200"},
		{"__name__", "up", "job", "api"},
		{"__name__", "up", "job", "web"},
		{"__name__", "up", "job", "db"},
	}
	for _, s := range sets {
		ix.Add(mustLabels(t, s...))
	}
	return ix
}

func idsOf(ix *Index, matchers ...*labels.Matcher) []uint64 {
	return ix.Select(matchers...)
}

func labelStrings(ix *Index, ids []uint64) []string {
	out := make([]string, 0, len(ids))
	for _, id := range ids {
		ls, _ := ix.Get(id)
		out = append(out, ls.String())
	}
	return out
}

func TestAddIsIdempotent(t *testing.T) {
	ix := New()
	a := mustLabels(t, "__name__", "up", "job", "api")
	id1 := ix.Add(a)
	id2 := ix.Add(mustLabels(t, "job", "api", "__name__", "up"))
	if id1 != id2 {
		t.Fatalf("same label set got ids %d and %d", id1, id2)
	}
	if ix.Len() != 1 {
		t.Fatalf("index holds %d series, want 1", ix.Len())
	}
}

func TestSelectEquality(t *testing.T) {
	ix := fill(t)
	got := idsOf(ix, mustMatcher(t, labels.MatchEqual, "__name__", "up"))
	if len(got) != 3 {
		t.Fatalf("up matched %d series, want 3: %v", len(got), labelStrings(ix, got))
	}
	got = idsOf(ix,
		mustMatcher(t, labels.MatchEqual, "__name__", "http_requests_total"),
		mustMatcher(t, labels.MatchEqual, "code", "200"))
	if len(got) != 2 {
		t.Fatalf("matched %d series, want 2: %v", len(got), labelStrings(ix, got))
	}
}

func TestSelectRegexp(t *testing.T) {
	ix := fill(t)
	got := idsOf(ix, mustMatcher(t, labels.MatchRegexp, "code", "2.."))
	if len(got) != 2 {
		t.Fatalf("regexp matched %d series, want 2: %v", len(got), labelStrings(ix, got))
	}
	got = idsOf(ix,
		mustMatcher(t, labels.MatchRegexp, "job", "a.*"),
		mustMatcher(t, labels.MatchNotRegexp, "code", "5.."))
	if len(got) != 1 {
		t.Fatalf("matched %d series, want 1: %v", len(got), labelStrings(ix, got))
	}
}

func TestSelectNotEqualOnMissingLabel(t *testing.T) {
	ix := fill(t)
	// up has no code label, so code!="200" matches the three up series plus
	// the http_requests_total series with code=500.
	got := idsOf(ix, mustMatcher(t, labels.MatchNotEqual, "code", "200"))
	if len(got) != 4 {
		t.Fatalf("matched %d series, want 4: %v", len(got), labelStrings(ix, got))
	}
	// A label that exists but with an empty value does not match code!="".
	ix.Add(mustLabels(t, "__name__", "x", "code", ""))
	got = idsOf(ix, mustMatcher(t, labels.MatchNotEqual, "code", ""))
	// Prometheus treats a missing label as an empty value, so every series
	// except the one with code="" matches: 200 twice, 500 once, three times
	// without a code label.
	if len(got) != 6 {
		t.Fatalf("matched %d series, want 6: %v", len(got), labelStrings(ix, got))
	}
	// ...while =="" matches only the label that really exists.
	got = idsOf(ix, mustMatcher(t, labels.MatchEqual, "code", ""))
	if len(got) != 1 {
		t.Fatalf("matched %d series, want 1: %v", len(got), labelStrings(ix, got))
	}
	// A label nobody carries at all.
	got = idsOf(ix, mustMatcher(t, labels.MatchRegexp, "nonexistent", ".*"))
	if len(got) != 0 {
		t.Fatalf("matched %d series, want 0", len(got))
	}
}

func TestSelectNoMatchersAndEmptyResult(t *testing.T) {
	ix := fill(t)
	if len(ix.Select()) != 6 {
		t.Fatal("no matcher must return every series")
	}
	if got := idsOf(ix, mustMatcher(t, labels.MatchEqual, "__name__", "missing")); len(got) != 0 {
		t.Fatalf("got %d series, want 0", len(got))
	}
	// Two matchers that contradict each other.
	if got := idsOf(ix,
		mustMatcher(t, labels.MatchEqual, "job", "api"),
		mustMatcher(t, labels.MatchEqual, "job", "web")); len(got) != 0 {
		t.Fatalf("got %d series, want 0", len(got))
	}
}

func TestDelete(t *testing.T) {
	ix := fill(t)
	ids := ix.Select(mustMatcher(t, labels.MatchEqual, "job", "db"))
	if len(ids) != 1 {
		t.Fatalf("db matched %d series, want 1", len(ids))
	}
	ix.Delete(ids[0])
	if ix.Len() != 5 {
		t.Fatalf("index holds %d series, want 5", ix.Len())
	}
	if got := ix.Select(mustMatcher(t, labels.MatchEqual, "job", "db")); len(got) != 0 {
		t.Fatalf("db still matches %d series", len(got))
	}
	if len(ix.LabelValues("job")) != 2 {
		t.Fatalf("job values = %v, want 2", ix.LabelValues("job"))
	}
	ix.Delete(9999) // deleting an unknown id is a no-op
}

func TestLabelNamesAndValues(t *testing.T) {
	ix := fill(t)
	if got := ix.LabelNames(); len(got) != 3 || got[0] != "__name__" || got[1] != "code" || got[2] != "job" {
		t.Fatalf("LabelNames = %v", got)
	}
	got := ix.LabelValues("job")
	if len(got) != 3 || got[0] != "api" || got[1] != "db" || got[2] != "web" {
		t.Fatalf("LabelValues(job) = %v", got)
	}
	if len(ix.LabelValues("nope")) != 0 {
		t.Fatal("unknown label name must have no values")
	}
}

func TestGetUnknown(t *testing.T) {
	ix := fill(t)
	if _, ok := ix.Get(9999); ok {
		t.Fatal("unknown id must not exist")
	}
}
