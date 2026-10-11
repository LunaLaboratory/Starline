package tracectx

import (
	"strings"
	"testing"
)

func TestParseTraceStateRoundTrip(t *testing.T) {
	cases := []string{
		"rojo=00f067aa0ba902b7",
		"rojo=00f067aa0ba902b7,congo=t61rcWkgMzE",
		"congo=ucfJifl5GOE,rojo=00f067aa0ba902b7",
		"vendorname1=opaqueValue1,vendorname2=opaqueValue2",
		"my-tracing_system=x",
		"b7ad6b7169203331@xyz=1",
		"rojo=a",
	}
	for _, in := range cases {
		t.Run(in, func(t *testing.T) {
			ts, err := ParseTraceState(in)
			if err != nil {
				t.Fatalf("ParseTraceState(%q): %v", in, err)
			}
			if got := ts.String(); got != in {
				t.Errorf("String(): got %q, want %q", got, in)
			}
		})
	}
}

// Empty and whitespace-only list members are allowed by the specification, so
// they are skipped rather than rejected.
func TestParseTraceStateSkipsEmptyMembers(t *testing.T) {
	in := "rojo=00f067aa0ba902b7,,congo=t61rcWkgMzE, ,bar=1"
	ts, err := ParseTraceState(in)
	if err != nil {
		t.Fatalf("parse: %v", err)
	}
	if len(ts) != 3 {
		t.Fatalf("members: got %d (%v)", len(ts), ts)
	}
	if ts[0].Key != "rojo" || ts[1].Key != "congo" || ts[2].Key != "bar" {
		t.Errorf("order was not preserved: %v", ts)
	}
	if got, want := ts.String(), "rojo=00f067aa0ba902b7,congo=t61rcWkgMzE,bar=1"; got != want {
		t.Errorf("String(): got %q, want %q", got, want)
	}
}

func TestParseTraceStateEmpty(t *testing.T) {
	for _, in := range []string{"", "   ", "\t", ",", ",,, ,,"} {
		ts, err := ParseTraceState(in)
		if err != nil {
			t.Errorf("ParseTraceState(%q): %v", in, err)
		}
		if len(ts) != 0 {
			t.Errorf("ParseTraceState(%q) = %v, want an empty list", in, ts)
		}
		if ts.String() != "" {
			t.Errorf("String() of an empty list must be empty, got %q", ts.String())
		}
	}
}

func TestParseTraceStateInvalid(t *testing.T) {
	cases := []struct {
		name string
		in   string
	}{
		{"no equals", "rojo"},
		{"equals first", "=value"},
		{"empty value", "rojo="},
		{"value of spaces", "rojo=  "},
		{"empty key", "=x"},
		{"uppercase key", "Rojo=x"},
		{"space in key", "rojo 1=x"},
		{"digit first key", "9rojo=x"},
		{"comma in value", "rojo=a,b"},
		{"equals in value", "rojo=a=b"},
		{"tab in value", "rojo=a\tb"},
		{"non-ascii in value", "rojo=a\xffb"},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			if _, err := ParseTraceState(tc.in); err == nil {
				t.Fatalf("ParseTraceState(%q) must fail", tc.in)
			}
		})
	}
}

// The specification says spaces and horizontal tabs surrounding list members
// are ignored, so a value ending in a space before the comma is written
// without it.
func TestParseTraceStateTrimsSurroundingOWS(t *testing.T) {
	ts, err := ParseTraceState(" rojo=x \t,\t congo=y ")
	if err != nil {
		t.Fatalf("parse: %v", err)
	}
	if got, want := ts.String(), "rojo=x,congo=y"; got != want {
		t.Errorf("String(): got %q, want %q", got, want)
	}
	// Whitespace-only members are allowed too, and are skipped.
	empty, err := ParseTraceState("  ,\t, ")
	if err != nil {
		t.Fatalf("parse whitespace-only list: %v", err)
	}
	if len(empty) != 0 {
		t.Errorf("whitespace-only members must be skipped, got %v", empty)
	}
}

func TestMemberValidationDirect(t *testing.T) {
	// A trailing space is only visible when the value is built by hand: the
	// parser trims surrounding OWS before it ever reaches here.
	if err := (Member{Key: "k", Value: "v "}).Validate(); err == nil {
		t.Error("a trailing space in a value must be rejected")
	}
	if err := (Member{Key: "k", Value: "v"}).Validate(); err != nil {
		t.Errorf("a plain member: %v", err)
	}
}

func TestParseTraceStateLimits(t *testing.T) {
	value := make([]string, TraceStateMaxMembers)
	for i := range value {
		value[i] = "k" + itoa(i) + "=v"
	}
	ok := strings.Join(value, ",")
	if _, err := ParseTraceState(ok); err != nil {
		t.Fatalf("%d members must be accepted: %v", TraceStateMaxMembers, err)
	}
	tooMany := strings.Join(append(value, "extra=v"), ",")
	if _, err := ParseTraceState(tooMany); err == nil {
		t.Fatalf("%d members must be rejected", TraceStateMaxMembers+1)
	}

	// A key longer than 256 characters.
	long := "k" + strings.Repeat("a", TraceStateMaxKeyLen) + "=v"
	if _, err := ParseTraceState(long); err == nil {
		t.Error("a key above the limit must be rejected")
	}
	// A value longer than 256 characters.
	longValue := "k=" + strings.Repeat("a", TraceStateMaxValueLen) + "z"
	if _, err := ParseTraceState(longValue); err == nil {
		t.Error("a value above the limit must be rejected")
	}
}

func TestKeyValidation(t *testing.T) {
	// A simple key must start with a letter; only a tenant-id may start with
	// a digit, which is why "1congo" is in the multi-tenant list below.
	valid := []string{
		"a",
		"rojo",
		"my-tracing-system",
		"a_b-c*d/e",
		"b7ad6b7169203331@xyz",
		"tenant-1@system-2",
		"1congo@xyz",
	}
	for _, key := range valid {
		if err := validateKey(key); err != nil {
			t.Errorf("key %q must be valid: %v", key, err)
		}
	}
	invalid := []string{
		"0",
		"1congo",
		"",
		"Uppercase",
		"rojo ",
		" rojo",
		"rojo!",
		"rojo=",
		"_rojo",
		"-rojo",
		"*rojo",
		"/rojo",
		"tenant@",
		"@system",
		"tenant@System",
		"tenant@system-2@3",
		"tenant@system-2@",
		"tenant@sys" + strings.Repeat("x", TraceStateMaxSystemLen),
	}
	for _, key := range invalid {
		if err := validateKey(key); err == nil {
			t.Errorf("key %q must be invalid", key)
		}
	}
}

func TestTraceStateGet(t *testing.T) {
	ts := TraceState{
		{Key: "rojo", Value: "00f067aa0ba902b7"},
		{Key: "congo", Value: "t61rcWkgMzE"},
	}
	if got, ok := ts.Get("congo"); !ok || got != "t61rcWkgMzE" {
		t.Errorf("Get(congo) = %q (%v)", got, ok)
	}
	if _, ok := ts.Get("missing"); ok {
		t.Error("Get of a missing key must report false")
	}
	if !ts.Has("rojo") || ts.Has("nope") {
		t.Error("Has is inconsistent with Get")
	}
}

func TestTraceStateSet(t *testing.T) {
	ts := TraceState{
		{Key: "rojo", Value: "00f067aa0ba902b7"},
		{Key: "congo", Value: "t61rcWkgMzE"},
	}

	// A new member goes to the front, because it corresponds to the
	// traceparent that was written alongside it.
	fresh, err := ts.Set("zebra", "value1")
	if err != nil {
		t.Fatalf("set: %v", err)
	}
	if len(fresh) != 3 || fresh[0].Key != "zebra" {
		t.Errorf("a new member must go first: %v", fresh)
	}
	if len(ts) != 2 {
		t.Error("the receiver must not be modified")
	}

	// An existing key is updated in place and moved to the front.
	moved, err := ts.Set("congo", "newvalue")
	if err != nil {
		t.Fatalf("set: %v", err)
	}
	if len(moved) != 2 || moved[0].Key != "congo" || moved[0].Value != "newvalue" {
		t.Errorf("an updated member must move to the front: %v", moved)
	}
	if v, _ := moved.Get("congo"); v != "newvalue" {
		t.Errorf("value: got %q", v)
	}

	// Setting more than the limit fails instead of silently dropping.
	full := TraceState{}
	for i := 0; i < TraceStateMaxMembers; i++ {
		next, err := full.Set("k"+itoa(i), "v")
		if err != nil {
			t.Fatalf("filling the list: %v", err)
		}
		full = next
	}
	if _, err := full.Set("overflow", "v"); err == nil {
		t.Error("exceeding the member limit must fail")
	}

	// Invalid input is rejected.
	for _, bad := range [][2]string{
		{"Uppercase", "v"},
		{"key", ""},
		{"key", "a,b"},
		{"key", "  "},
	} {
		if _, err := ts.Set(bad[0], bad[1]); err == nil {
			t.Errorf("Set(%q, %q) must fail", bad[0], bad[1])
		}
	}
}

func TestTraceStateDelete(t *testing.T) {
	ts := TraceState{
		{Key: "rojo", Value: "00f067aa0ba902b7"},
		{Key: "congo", Value: "t61rcWkgMzE"},
	}
	out := ts.Delete("rojo")
	if len(out) != 1 || out[0].Key != "congo" {
		t.Errorf("delete: got %v", out)
	}
	if out.Has("rojo") {
		t.Error("the key is still present")
	}
	// Deleting a missing key is a no-op.
	if got := out.Delete("absent"); len(got) != 1 {
		t.Errorf("deleting a missing key changed the list: %v", got)
	}
}

// The specification asks that entries longer than 128 characters go first,
// then that entries are removed from the end of the list.
func TestTraceStateTruncate(t *testing.T) {
	base := truncateFixture()
	if total := len(base.String()); total < SuggestedLimit() {
		t.Fatalf("fixture is only %d characters", total)
	}
	// Big enough to hold everything: nothing changes.
	if got := base.Truncate(1024); got.String() != base.String() {
		t.Errorf("a large enough limit must not change the list: %v", got)
	}
	// Too small for everything: the large entry goes first.
	tight := base.Truncate(len(base.String()) - 1)
	if tight.Has("large") {
		t.Errorf("the large entry must be dropped first: %v", tight)
	}
	if !tight.Has("small1") {
		t.Errorf("the small entries must survive: %v", tight)
	}
	// Only room for two entries: the middle one goes.
	limit := len("small1=" + strings.Repeat("v", 10) + ",small2=" + strings.Repeat("v", 10))
	cut := base.Truncate(limit)
	if cut.Has("large") || cut.Has("small3") {
		t.Errorf("truncation must drop whole entries from the end: %v", cut)
	}
	if !cut.Has("small1") || !cut.Has("small2") {
		t.Errorf("truncation kept the wrong entries: %v", cut)
	}
	// A limit that fits nothing drops everything.
	if got := base.Truncate(3); len(got) != 0 {
		t.Errorf("an impossible limit must drop everything, got %v", got)
	}
}

// truncateFixture builds a tracestate that is longer than the suggested 512
// character limit and holds one oversized entry, so every branch of Truncate
// is reachable: the oversized entry, the tail, and the case where nothing has
// to go.
func truncateFixture() TraceState {
	out := TraceState{{Key: "small1", Value: strings.Repeat("v", 10)}}
	out = append(out, Member{Key: "large", Value: strings.Repeat("x", 200)})
	for i := 2; i <= 18; i++ {
		out = append(out, Member{
			Key:   "small" + itoa(i),
			Value: strings.Repeat("v", 10),
		})
	}
	return out
}

func TestTraceStateValidate(t *testing.T) {
	good := TraceState{
		{Key: "a", Value: "1"},
		{Key: "b", Value: "2"},
	}
	if err := good.Validate(); err != nil {
		t.Errorf("a well formed list: %v", err)
	}
	dup := TraceState{{Key: "a", Value: "1"}, {Key: "a", Value: "2"}}
	if err := dup.Validate(); err == nil {
		t.Error("a duplicate key must be reported")
	}
}

func TestMemberLength(t *testing.T) {
	m := Member{Key: "abc", Value: "defg"}
	if m.Len() != 8 {
		t.Errorf("Len: got %d, want 8", m.Len())
	}
	if m.String() != "abc=defg" {
		t.Errorf("String: got %q", m.String())
	}
}

func TestSuggestedLimit(t *testing.T) {
	if SuggestedLimit() != 512 {
		t.Errorf("the recommended limit is 512 characters, got %d", SuggestedLimit())
	}
}

func itoa(i int) string {
	if i < 10 {
		return string(rune('0' + i))
	}
	return itoa(i/10) + string(rune('0'+i%10))
}
