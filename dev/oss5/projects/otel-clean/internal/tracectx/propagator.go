// Package tracectx implements the W3C Trace Context propagation model:
// the traceparent header and the tracestate list.
//
// The rules implemented here come from the W3C Trace Context Level 1
// Recommendation (23 November 2021). The most important of them:
//
//   - traceparent is version-traceid-parentid-traceflags, all hex, lowercase.
//   - version ff is invalid; a version higher than the one implemented is
//     parsed "opportunistically" (trace id, parent id, and the sampled bit of
//     the flags only) and re-emitted with the highest supported version.
//   - an all-zero trace id or parent id is invalid.
//   - tracestate is a list of key/value members, at most 32 of them, and is
//     only parsed when traceparent parsed.
//
// Level 2 of the specification (the random trace flag bit) is not
// implemented; see SPEC.md.
//
// No upstream code was read or copied: the implementation follows the
// published text.
package tracectx

import (
	"fmt"
	"strconv"
	"strings"

	"github.com/example/otel-clean/internal/otlp/model"
)

// Header names. Header names are case-insensitive; MapCarrier normalizes
// them to lowercase, and carriers that receive their keys from an HTTP
// library should do the same.
const (
	HeaderTraceParent = "traceparent"
	HeaderTraceState  = "tracestate"
)

// Field lengths of a version 00 traceparent value.
const (
	traceParentVersionLen = 2
	traceParentTraceIDLen = 32
	traceParentSpanIDLen  = 16
	traceParentFlagsLen   = 2
)

// TraceParentLen is the exact length of a version 00 traceparent value:
// 2 + "-" + 32 + "-" + 16 + "-" + 2.
const TraceParentLen = traceParentVersionLen + 1 + traceParentTraceIDLen + 1 +
	traceParentSpanIDLen + 1 + traceParentFlagsLen

// MaxSupportedVersion is the highest traceparent version this package
// implements. Version 00 is the current specification version; anything
// higher is parsed as a future version and re-emitted as version 00.
const MaxSupportedVersion = 0x00

// ForbiddenVersion is the version value that traceparent must never use.
const ForbiddenVersion = 0xff

// Limits of a tracestate header.
const (
	TraceStateMaxMembers      = 32
	TraceStateMaxKeyLen       = 256
	TraceStateMaxValueLen     = 256
	TraceStateMaxTenantLen    = 241
	TraceStateMaxSystemLen    = 14
	TraceStateLargeEntryLen   = 128
	traceStateSuggestedMaxLen = 512
)

// Errors returned when parsing or building a header value.
var (
	// ErrNoTraceParent is returned when the carrier holds no usable
	// traceparent header. It is not a parse failure: it means "start a new
	// trace".
	ErrNoTraceParent = fmt.Errorf("tracectx: no %s header", HeaderTraceParent)

	// ErrInvalidTraceParent is returned for a traceparent value that breaks
	// any rule of the specification.
	ErrInvalidTraceParent = fmt.Errorf("tracectx: invalid %s", HeaderTraceParent)

	// ErrInvalidTraceState is returned for a tracestate value whose list
	// members are malformed.
	ErrInvalidTraceState = fmt.Errorf("tracectx: invalid %s", HeaderTraceState)

	// ErrInvalidSpanContext is returned when injecting an unusable
	// SpanContext (a zero trace id or span id).
	ErrInvalidSpanContext = fmt.Errorf("tracectx: invalid span context")
)

// Field indexes of a version 00 traceparent after splitting on "-".
const (
	fieldVersion      = 0
	fieldTraceID      = 1
	fieldSpanID       = 2
	fieldFlags        = 3
	traceParentFields = 4
)

// SpanContext is the position of one request in a trace graph: the trace id,
// the parent id, the trace flags and the vendor list.
type SpanContext struct {
	// Version is the traceparent version as received. It is kept so a
	// receiver can tell whether the flags were fully parsed; it is never
	// echoed back by Inject, which always writes MaxSupportedVersion.
	Version uint8
	TraceID model.TraceID
	SpanID  model.SpanID
	Flags   byte
	State   TraceState
}

// Valid reports whether the identifiers are usable.
func (sc SpanContext) Valid() bool {
	return sc.TraceID.Valid() && sc.SpanID.Valid()
}

// IsSampled reports the W3C sampled flag (bit 0 of the trace flags).
func (sc SpanContext) IsSampled() bool { return sc.Flags&flagSampled != 0 }

// WithSpanID returns a copy with a new parent id. This is the default
// mutation a vendor applies to an outgoing request.
func (sc SpanContext) WithSpanID(id model.SpanID) SpanContext {
	sc.SpanID = id
	return sc
}

// WithSampled returns a copy with the sampled flag set or cleared. Other flag
// bits are preserved unchanged.
func (sc SpanContext) WithSampled(sampled bool) SpanContext {
	if sampled {
		sc.Flags |= flagSampled
	} else {
		sc.Flags &^= flagSampled
	}
	return sc
}

// flagSampled is the only flag defined by version 00 of the specification.
const flagSampled = 0x01

// TraceParent renders the span context as a traceparent header value, always
// using MaxSupportedVersion.
func (sc SpanContext) TraceParent() string {
	return fmt.Sprintf("%02x-%s-%s-%02x", MaxSupportedVersion, sc.TraceID, sc.SpanID, sc.Flags)
}

// String renders the whole traceparent value.
func (sc SpanContext) String() string { return sc.TraceParent() }

// Carrier stores the propagation headers of one hop. Get reports whether the
// header is present, which is how "absent" is distinguished from "empty".
type Carrier interface {
	Get(key string) (string, bool)
	Set(key, value string)
	Delete(key string)
}

// MapCarrier is an in-memory Carrier. Header names are normalized to
// lowercase, matching the HTTP rule that they are case-insensitive.
type MapCarrier map[string]string

// Get implements Carrier.
func (m MapCarrier) Get(key string) (string, bool) {
	v, ok := m[strings.ToLower(key)]
	return v, ok
}

// Set implements Carrier.
func (m MapCarrier) Set(key, value string) { m[strings.ToLower(key)] = value }

// Delete implements Carrier.
func (m MapCarrier) Delete(key string) { delete(m, strings.ToLower(key)) }

// Propagator injects and extracts trace context. The zero value is ready to
// use.
type Propagator struct{}

// Inject writes the span context into the carrier. It returns
// ErrInvalidSpanContext when the identifiers are unusable. The tracestate
// header is omitted when the state list is empty, as the specification
// recommends not sending empty headers.
func (p Propagator) Inject(carrier Carrier, sc SpanContext) error {
	if carrier == nil {
		return fmt.Errorf("tracectx: nil carrier")
	}
	if !sc.Valid() {
		return fmt.Errorf("%w: traceId=%q spanId=%q", ErrInvalidSpanContext, sc.TraceID, sc.SpanID)
	}
	carrier.Set(HeaderTraceParent, sc.TraceParent())
	if len(sc.State) > 0 {
		carrier.Set(HeaderTraceState, sc.State.String())
	} else {
		carrier.Delete(HeaderTraceState)
	}
	return nil
}

// Extract reads the span context from the carrier.
//
// A missing or empty traceparent header is not an error: the result is the
// zero SpanContext, which the processing model reads as "start a new trace".
// A traceparent value that breaks a rule of the specification returns an
// error wrapping ErrInvalidTraceParent. tracestate is only read when
// traceparent parsed successfully.
func (p Propagator) Extract(carrier Carrier) (SpanContext, error) {
	if carrier == nil {
		return SpanContext{}, fmt.Errorf("tracectx: nil carrier")
	}
	raw, ok := carrier.Get(HeaderTraceParent)
	if !ok || strings.TrimSpace(raw) == "" {
		return SpanContext{}, ErrNoTraceParent
	}
	sc, err := parseTraceParent(raw)
	if err != nil {
		return SpanContext{}, err
	}
	state, ok := carrier.Get(HeaderTraceState)
	if ok && state != "" {
		ts, err := ParseTraceState(state)
		if err != nil {
			return SpanContext{}, fmt.Errorf("%w: %w", ErrInvalidTraceState, err)
		}
		sc.State = ts
	}
	return sc, nil
}

// ExtractRestart implements the recovery rules of the W3C processing model.
// It returns the extracted context when it is usable; otherwise it drops
// both headers and returns a freshly generated context, which is what a
// vendor must do when it cannot parse what it received.
func (p Propagator) ExtractRestart(carrier Carrier) (SpanContext, error) {
	sc, err := p.Extract(carrier)
	if err == nil && sc.Valid() {
		return sc, nil
	}
	if _, ok := carrier.Get(HeaderTraceParent); ok {
		carrier.Delete(HeaderTraceParent)
	}
	if _, ok := carrier.Get(HeaderTraceState); ok {
		carrier.Delete(HeaderTraceState)
	}
	return NewSpanContext()
}

// parseTraceParent parses one traceparent value. Uppercase hex, a short
// header, a non-hex field, an all-zero identifier and version ff are all
// rejected. For a version higher than MaxSupportedVersion the header is
// parsed with the reduced guarantees the specification allows for future
// versions: only trace id, parent id and the sampled bit of the flags are
// read, and any trailing data is ignored.
func parseTraceParent(v string) (SpanContext, error) {
	if len(v) < TraceParentLen {
		return SpanContext{}, fmt.Errorf("%w: %q is %d characters, expected at least %d",
			ErrInvalidTraceParent, v, len(v), TraceParentLen)
	}
	if v[traceParentVersionLen] != '-' {
		return SpanContext{}, fmt.Errorf("%w: %q has no delimiter after the version",
			ErrInvalidTraceParent, v)
	}
	version, err := parseHexByte(v[:traceParentVersionLen])
	if err != nil {
		return SpanContext{}, fmt.Errorf("%w: %v", ErrInvalidTraceParent, err)
	}
	if version == ForbiddenVersion {
		return SpanContext{}, fmt.Errorf("%w: version %s is forbidden",
			ErrInvalidTraceParent, v[:traceParentVersionLen])
	}
	if version == MaxSupportedVersion {
		return parseVersion00(v, version)
	}
	return parseFutureVersion(v, version)
}

func parseVersion00(v string, version uint8) (SpanContext, error) {
	parts := strings.Split(v, "-")
	if len(parts) != traceParentFields {
		return SpanContext{}, fmt.Errorf("%w: %q has %d fields, expected %d",
			ErrInvalidTraceParent, v, len(parts), traceParentFields)
	}
	// traceparent requires lowercase hex (HEXDIGLC). The OTLP data model is
	// case-insensitive, but the HTTP header is not, so this check is done here
	// rather than in the shared id parser.
	if !isLowerHex(parts[fieldTraceID]) {
		return SpanContext{}, fmt.Errorf("%w: trace id %q is not lowercase hex",
			ErrInvalidTraceParent, parts[fieldTraceID])
	}
	if !isLowerHex(parts[fieldSpanID]) {
		return SpanContext{}, fmt.Errorf("%w: parent id %q is not lowercase hex",
			ErrInvalidTraceParent, parts[fieldSpanID])
	}
	if !isLowerHex(parts[fieldFlags]) {
		return SpanContext{}, fmt.Errorf("%w: flags %q are not lowercase hex",
			ErrInvalidTraceParent, parts[fieldFlags])
	}
	tid, err := model.ParseTraceID(parts[fieldTraceID])
	if err != nil {
		return SpanContext{}, fmt.Errorf("%w: %v", ErrInvalidTraceParent, err)
	}
	if !tid.Valid() {
		return SpanContext{}, fmt.Errorf("%w: trace id %s is all zeroes",
			ErrInvalidTraceParent, parts[fieldTraceID])
	}
	sid, err := model.ParseSpanID(parts[fieldSpanID])
	if err != nil {
		return SpanContext{}, fmt.Errorf("%w: %v", ErrInvalidTraceParent, err)
	}
	if !sid.Valid() {
		return SpanContext{}, fmt.Errorf("%w: parent id %s is all zeroes",
			ErrInvalidTraceParent, parts[fieldSpanID])
	}
	flags, err := parseHexByte(parts[fieldFlags])
	if err != nil {
		return SpanContext{}, fmt.Errorf("%w: %v", ErrInvalidTraceParent, err)
	}
	return SpanContext{
		Version: version,
		TraceID: tid,
		SpanID:  sid,
		Flags:   flags,
	}, nil
}

func parseFutureVersion(v string, version uint8) (SpanContext, error) {
	// Offsets of the fixed fields, counted from the start of the value:
	// version [0,2), dash, trace id [3,35), dash, parent id [36,52), dash,
	// flags [53,55), then anything at all.
	const (
		tidStart = traceParentVersionLen + 1
		tidEnd   = tidStart + traceParentTraceIDLen
		sidStart = tidEnd + 1
		sidEnd   = sidStart + traceParentSpanIDLen
		flagEnd  = sidEnd + 1 + traceParentFlagsLen
	)
	if v[tidEnd] != '-' || v[sidEnd] != '-' {
		return SpanContext{}, fmt.Errorf("%w: %q is not laid out like a traceparent",
			ErrInvalidTraceParent, v)
	}
	if len(v) > flagEnd && v[flagEnd] != '-' {
		return SpanContext{}, fmt.Errorf("%w: %q is not followed by a dash after the flags",
			ErrInvalidTraceParent, v)
	}
	if !isLowerHex(v[tidStart:tidEnd]) || !isLowerHex(v[sidStart:sidEnd]) ||
		!isLowerHex(v[sidEnd+1:flagEnd]) {
		return SpanContext{}, fmt.Errorf("%w: %q is not lowercase hex",
			ErrInvalidTraceParent, v)
	}
	tid, err := model.ParseTraceID(v[tidStart:tidEnd])
	if err != nil {
		return SpanContext{}, fmt.Errorf("%w: %v", ErrInvalidTraceParent, err)
	}
	if !tid.Valid() {
		return SpanContext{}, fmt.Errorf("%w: trace id %s is all zeroes",
			ErrInvalidTraceParent, v[tidStart:tidEnd])
	}
	sid, err := model.ParseSpanID(v[sidStart:sidEnd])
	if err != nil {
		return SpanContext{}, fmt.Errorf("%w: %v", ErrInvalidTraceParent, err)
	}
	if !sid.Valid() {
		return SpanContext{}, fmt.Errorf("%w: parent id %s is all zeroes",
			ErrInvalidTraceParent, v[sidStart:sidEnd])
	}
	flags, err := parseHexByte(v[sidEnd+1 : flagEnd])
	if err != nil {
		return SpanContext{}, fmt.Errorf("%w: %v", ErrInvalidTraceParent, err)
	}
	// Only the sampled bit is defined for this implementation's readers;
	// unknown bits must be cleared on the way out.
	return SpanContext{
		Version: version,
		TraceID: tid,
		SpanID:  sid,
		Flags:   flags & flagSampled,
	}, nil
}

// parseHexByte decodes exactly two lowercase hexadecimal digits.
func parseHexByte(s string) (byte, error) {
	if len(s) != traceParentVersionLen {
		return 0, fmt.Errorf("tracectx: %q is not two characters", s)
	}
	if !isLowerHex(s) {
		return 0, fmt.Errorf("tracectx: %q is not lowercase hex", s)
	}
	n, err := strconv.ParseUint(s, 16, 8)
	if err != nil {
		return 0, fmt.Errorf("tracectx: %q is not a hex byte: %w", s, err)
	}
	return byte(n), nil
}

// isLowerHex reports whether s is non-empty and holds only 0-9 and a-f.
// traceparent requires lowercase hex (HEXDIGLC); uppercase input is invalid.
func isLowerHex(s string) bool {
	if s == "" {
		return false
	}
	for i := 0; i < len(s); i++ {
		c := s[i]
		if (c < '0' || c > '9') && (c < 'a' || c > 'f') {
			return false
		}
	}
	return true
}
