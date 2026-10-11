package tracectx

import (
	"errors"
	"strings"
	"testing"

	"github.com/example/otel-clean/internal/otlp/model"
)

// Vectors from the W3C Trace Context Level 1 specification: the examples in
// "Examples of HTTP traceparent Headers" and the rules in "Versioning of
// traceparent".
const (
	validUnsampled = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-00"
	validSampled   = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"
	validAllFlags  = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-ff"
)

func TestParseTraceParentValid(t *testing.T) {
	cases := []struct {
		name     string
		in       string
		version  uint8
		traceID  string
		spanID   string
		flags    byte
		flagsHex string
		sampled  bool
	}{
		{"sampled", validSampled, 0x00, "4bf92f3577b34da6a3ce929d0e0e4736", "00f067aa0ba902b7", 0x01, "01", true},
		{"unsampled", validUnsampled, 0x00, "4bf92f3577b34da6a3ce929d0e0e4736", "00f067aa0ba902b7", 0x00, "00", false},
		{"all flags set", validAllFlags, 0x00, "4bf92f3577b34da6a3ce929d0e0e4736", "00f067aa0ba902b7", 0xff, "ff", true},
		{"spec example", "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
			0x00, "0af7651916cd43dd8448eb211c80319c", "b7ad6b7169203331", 0x01, "01", true},
		{"future version", "01-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
			0x01, "0af7651916cd43dd8448eb211c80319c", "b7ad6b7169203331", 0x01, "01", true},
		{"future version with unknown bits", "7f-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-03",
			0x7f, "0af7651916cd43dd8448eb211c80319c", "b7ad6b7169203331", 0x01, "01", true},
		{"future version with trailing data",
			"cc-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01-something-else",
			0xcc, "0af7651916cd43dd8448eb211c80319c", "b7ad6b7169203331", 0x01, "01", true},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			sc, err := parseTraceParent(tc.in)
			if err != nil {
				t.Fatalf("parseTraceParent(%q): %v", tc.in, err)
			}
			if sc.Version != tc.version {
				t.Errorf("version: got %#02x, want %#02x", sc.Version, tc.version)
			}
			if got := sc.TraceID.String(); got != tc.traceID {
				t.Errorf("trace id: got %s, want %s", got, tc.traceID)
			}
			if got := sc.SpanID.String(); got != tc.spanID {
				t.Errorf("parent id: got %s, want %s", got, tc.spanID)
			}
			if sc.Flags != tc.flags {
				t.Errorf("flags: got %#02x, want %#02x", sc.Flags, tc.flags)
			}
			if sc.IsSampled() != tc.sampled {
				t.Errorf("sampled: got %v, want %v", sc.IsSampled(), tc.sampled)
			}
			// Whatever the incoming version, the outgoing header is written
			// with the version this implementation knows.
			if want := sc.TraceParent(); want != "00-"+tc.traceID+"-"+tc.spanID+"-"+tc.flagsHex {
				t.Errorf("TraceParent: got %s, want 00-%s-%s", want, tc.traceID, tc.spanID)
			}
		})
	}
}

func TestParseTraceParentInvalid(t *testing.T) {
	cases := []struct {
		name string
		in   string
	}{
		{"empty", ""},
		{"one field", "00"},
		{"three fields", "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331"},
		{"five fields", "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01-00"},
		{"version of one digit", "0-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01"},
		{"version not hex", "zz-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01"},
		{"version forbidden", "ff-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01"},
		{"no version delimiter", "000af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01"},
		{"trace id too short", "00-0af7651916cd43dd8448eb211c80319-b7ad6b7169203331-01"},
		{"trace id too long", "00-0af7651916cd43dd8448eb211c80319cc-b7ad6b7169203331-01"},
		{"trace id not hex", "00-0af7651916cd43dd8448eb211c8031zc-b7ad6b7169203331-01"},
		{"trace id uppercase", "00-0AF7651916CD43DD8448EB211C80319C-b7ad6b7169203331-01"},
		{"trace id all zeroes", "00-00000000000000000000000000000000-b7ad6b7169203331-01"},
		{"parent id all zeroes", "00-0af7651916cd43dd8448eb211c80319c-0000000000000000-01"},
		{"parent id too short", "00-0af7651916cd43dd8448eb211c80319c-b7ad6b716920333-01"},
		{"parent id uppercase", "00-0af7651916cd43dd8448eb211c80319c-B7AD6B7169203331-01"},
		{"flags not hex", "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-zz"},
		{"flags too long", "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-011"},
		{"leading space", " 00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01"},
		{"trailing space", "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01 "},
		{"trailing tab", "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01\t"},
		{"future version too short", "cc-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-0"},
		{"future version bad layout", "cc-0af7651916cd43dd8448eb211c80319c_b7ad6b7169203331-01"},
		{"future version no dash after flags",
			"cc-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-0100extra"},
		{"future version all-zero trace id",
			"cc-00000000000000000000000000000000-b7ad6b7169203331-01"},
		{"future version all-zero parent id",
			"cc-0af7651916cd43dd8448eb211c80319c-0000000000000000-01"},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			if _, err := parseTraceParent(tc.in); err == nil {
				t.Fatalf("parseTraceParent(%q) must fail", tc.in)
			}
		})
	}
}

func TestExtract(t *testing.T) {
	p := Propagator{}
	c := MapCarrier{}
	c.Set(HeaderTraceParent, validSampled)
	c.Set(HeaderTraceState, "congo=t61rcWkgMzE,rojo=00f067aa0ba902b7")
	sc, err := p.Extract(c)
	if err != nil {
		t.Fatalf("extract: %v", err)
	}
	if !sc.IsSampled() {
		t.Error("the sampled flag was lost")
	}
	if sc.TraceID.String() != "4bf92f3577b34da6a3ce929d0e0e4736" {
		t.Errorf("trace id: got %s", sc.TraceID)
	}
	if len(sc.State) != 2 {
		t.Fatalf("tracestate: got %v", sc.State)
	}
	if v, ok := sc.State.Get("congo"); !ok || v != "t61rcWkgMzE" {
		t.Errorf("tracestate[conc]: got %q (%v)", v, ok)
	}
}

func TestExtractWithoutTraceParent(t *testing.T) {
	p := Propagator{}
	c := MapCarrier{}
	sc, err := p.Extract(c)
	if !errors.Is(err, ErrNoTraceParent) {
		t.Fatalf("an absent header must report ErrNoTraceParent, got %v", err)
	}
	if sc.Valid() {
		t.Error("the result must be unusable")
	}
	// An empty value is treated like an absent one.
	c.Set(HeaderTraceParent, "")
	if _, err := p.Extract(c); !errors.Is(err, ErrNoTraceParent) {
		t.Errorf("an empty header must report ErrNoTraceParent, got %v", err)
	}
	// Whitespace is not a valid traceparent either.
	c.Set(HeaderTraceParent, "   ")
	if _, err := p.Extract(c); !errors.Is(err, ErrNoTraceParent) {
		t.Errorf("a whitespace header must report ErrNoTraceParent, got %v", err)
	}
}

func TestExtractInvalid(t *testing.T) {
	p := Propagator{}
	for _, in := range []string{
		"zz-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
		"00-00000000000000000000000000000000-b7ad6b7169203331-01",
		"00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331",
		"ff-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
	} {
		c := MapCarrier{HeaderTraceParent: in}
		if _, err := p.Extract(c); !errors.Is(err, ErrInvalidTraceParent) {
			t.Errorf("Extract(%q) must wrap ErrInvalidTraceParent, got %v", in, err)
		}
	}
}

// tracestate must not be parsed when traceparent is broken, because the
// specification forbids that.
func TestExtractIgnoresTraceStateOnBrokenTraceParent(t *testing.T) {
	p := Propagator{}
	c := MapCarrier{
		HeaderTraceParent: "zz-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
		HeaderTraceState:  "congo=@bad",
	}
	if _, err := p.Extract(c); !errors.Is(err, ErrInvalidTraceParent) {
		t.Fatalf("the traceparent error must win, got %v", err)
	}
}

func TestExtractRejectsMalformedTraceState(t *testing.T) {
	p := Propagator{}
	for _, state := range []string{
		"congo=",
		"Congo=x",
		"congo=a=b",
		"congo=" + strings.Repeat("x", 300),
	} {
		c := MapCarrier{HeaderTraceParent: validSampled, HeaderTraceState: state}
		if _, err := p.Extract(c); !errors.Is(err, ErrInvalidTraceState) {
			t.Errorf("Extract with tracestate %q must wrap ErrInvalidTraceState, got %v", state, err)
		}
	}
	// An empty tracestate header is allowed.
	c := MapCarrier{HeaderTraceParent: validSampled, HeaderTraceState: ""}
	sc, err := p.Extract(c)
	if err != nil {
		t.Fatalf("an empty tracestate must be accepted: %v", err)
	}
	if len(sc.State) != 0 {
		t.Errorf("an empty tracestate yields %v", sc.State)
	}
}

func TestInjectRoundTrip(t *testing.T) {
	p := Propagator{}
	sid, err := model.ParseSpanID("b7ad6b7169203331")
	if err != nil {
		t.Fatal(err)
	}
	sc := SpanContext{
		TraceID: traceIDFixture(t),
		SpanID:  sid,
		Flags:   0x01,
		State: TraceState{
			{Key: "congo", Value: "t61rcWkgMzE"},
			{Key: "rojo", Value: "00f067aa0ba902b7"},
		},
	}
	c := MapCarrier{}
	if err := p.Inject(c, sc); err != nil {
		t.Fatalf("inject: %v", err)
	}
	wantTraceParent := "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01"
	if got := c[HeaderTraceParent]; got != wantTraceParent {
		t.Errorf("traceparent: got %s, want %s", got, wantTraceParent)
	}
	if got, want := c[HeaderTraceState], "congo=t61rcWkgMzE,rojo=00f067aa0ba902b7"; got != want {
		t.Errorf("tracestate: got %s, want %s", got, want)
	}

	back, err := p.Extract(c)
	if err != nil {
		t.Fatalf("extract: %v", err)
	}
	if back.TraceID != sc.TraceID || back.SpanID != sc.SpanID || back.Flags != sc.Flags {
		t.Errorf("round trip changed the context: %+v", back)
	}
	if back.State.String() != sc.State.String() {
		t.Errorf("round trip changed the state: %v", back.State)
	}
}

func TestInjectRejectsUnusableContext(t *testing.T) {
	p := Propagator{}
	c := MapCarrier{}
	if err := p.Inject(c, SpanContext{}); !errors.Is(err, ErrInvalidSpanContext) {
		t.Errorf("injecting the zero context must fail, got %v", err)
	}
	// A trace id without a span id is still unusable.
	if err := p.Inject(c, SpanContext{TraceID: traceIDFixture(t)}); !errors.Is(err, ErrInvalidSpanContext) {
		t.Errorf("injecting a half context must fail, got %v", err)
	}
	if len(c) != 0 {
		t.Errorf("a rejected inject must not write headers, got %v", c)
	}
}

func TestInjectDropsEmptyTraceState(t *testing.T) {
	p := Propagator{}
	sid, err := model.ParseSpanID("b7ad6b7169203331")
	if err != nil {
		t.Fatal(err)
	}
	sc := SpanContext{TraceID: traceIDFixture(t), SpanID: sid}
	c := MapCarrier{HeaderTraceState: "stale=value"}
	if err := p.Inject(c, sc); err != nil {
		t.Fatalf("inject: %v", err)
	}
	if _, ok := c[HeaderTraceState]; ok {
		t.Error("an empty state must not be sent")
	}
}

// A future version must be re-emitted with the version this implementation
// knows.
func TestInjectDowngradesVersion(t *testing.T) {
	p := Propagator{}
	sc, err := parseTraceParent("cc-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01")
	if err != nil {
		t.Fatal(err)
	}
	c := MapCarrier{}
	if err := p.Inject(c, sc); err != nil {
		t.Fatalf("inject: %v", err)
	}
	want := "00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01"
	if got := c[HeaderTraceParent]; got != want {
		t.Errorf("traceparent: got %s, want %s", got, want)
	}
}

func TestExtractRestart(t *testing.T) {
	p := Propagator{}
	// Usable input is passed through untouched.
	c := MapCarrier{HeaderTraceParent: validSampled}
	sc, err := p.ExtractRestart(c)
	if err != nil {
		t.Fatalf("extract restart: %v", err)
	}
	if sc.TraceID.String() != "4bf92f3577b34da6a3ce929d0e0e4736" {
		t.Errorf("the context must pass through, got %s", sc.TraceID)
	}
	// Broken input is replaced by a fresh context and the headers are gone.
	bad := MapCarrier{
		HeaderTraceParent: "zz-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01",
		HeaderTraceState:  "congo=t61rcWkgMzE",
	}
	fresh, err := p.ExtractRestart(bad)
	if err != nil {
		t.Fatalf("extract restart on broken input: %v", err)
	}
	if !fresh.Valid() {
		t.Fatal("a restarted trace must be usable")
	}
	if fresh.IsSampled() {
		t.Error("a fresh context starts unsampled")
	}
	if fresh.TraceID.String() == "0af7651916cd43dd8448eb211c80319c" {
		t.Error("the fresh context must not reuse the broken trace id")
	}
	if _, ok := bad[HeaderTraceParent]; ok {
		t.Error("a restarted trace must drop the broken header")
	}
	if _, ok := bad[HeaderTraceState]; ok {
		t.Error("a restarted trace must drop the stale tracestate")
	}
	// Missing input is also a restart.
	empty, err := p.ExtractRestart(MapCarrier{})
	if err != nil {
		t.Fatalf("extract restart on empty input: %v", err)
	}
	if !empty.Valid() {
		t.Error("an empty carrier must still yield a usable context")
	}
}

func TestNewSpanContextIsRandom(t *testing.T) {
	first, err := NewSpanContext()
	if err != nil {
		t.Fatal(err)
	}
	second, err := NewSpanContext()
	if err != nil {
		t.Fatal(err)
	}
	if first.TraceID == second.TraceID && first.SpanID == second.SpanID {
		t.Error("two generated contexts must differ")
	}
	if !first.Valid() || !first.SpanID.Valid() {
		t.Error("a generated context must be valid")
	}
	if first.IsSampled() {
		t.Error("a generated context must start unsampled")
	}
	if first.Flags != 0 {
		t.Errorf("flags: got %#02x", first.Flags)
	}
}

func TestSpanContextMutations(t *testing.T) {
	base, err := NewSpanContext()
	if err != nil {
		t.Fatal(err)
	}
	child, err := base.Child()
	if err != nil {
		t.Fatal(err)
	}
	if child.TraceID != base.TraceID {
		t.Error("a child must share the trace id")
	}
	if child.SpanID == base.SpanID {
		t.Error("a child needs a new span id")
	}
	if child.Flags != base.Flags {
		t.Error("a child keeps the flags")
	}
	sampled := base.WithSampled(true)
	if !sampled.IsSampled() || base.IsSampled() {
		t.Error("WithSampled must not modify the receiver")
	}
	if sampled.WithSampled(false).IsSampled() {
		t.Error("WithSampled(false) must clear the bit")
	}
	// Other flag bits must survive.
	other := base.WithSampled(true)
	other.Flags |= 0x80
	if !other.IsSampled() {
		t.Error("bit 0 must be readable when other bits are set")
	}
	if cleared := other.WithSampled(false); cleared.Flags != 0x80 {
		t.Errorf("clearing bit 0 must not touch the others, got %#02x", cleared.Flags)
	}
}

func TestCarrierIsCaseInsensitive(t *testing.T) {
	c := MapCarrier{}
	c.Set("TraceParent", validSampled)
	if _, ok := c.Get("traceparent"); !ok {
		t.Error("the header name must be matched case-insensitively")
	}
	if _, ok := c["traceparent"]; !ok {
		t.Error("the header name must be stored lowercased")
	}
	c.Delete("TRACEPARENT")
	if len(c) != 0 {
		t.Errorf("Delete must be case-insensitive too, got %v", c)
	}
}

func TestMarshalTable(t *testing.T) {
	if !strings.Contains(validSampled, "-") {
		t.Fatal("sanity")
	}
	if got := MaxSupportedVersion; got != 0x00 {
		t.Errorf("MaxSupportedVersion: got %#02x", got)
	}
	if got := TraceParentLen; got != 55 {
		t.Errorf("TraceParentLen: got %d, want 55", got)
	}
}

func traceIDFixture(t *testing.T) model.TraceID {
	t.Helper()
	id, err := model.ParseTraceID("0af7651916cd43dd8448eb211c80319c")
	if err != nil {
		t.Fatal(err)
	}
	return id
}
