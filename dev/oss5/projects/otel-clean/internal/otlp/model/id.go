package model

import (
	"encoding/hex"
	"encoding/json"
	"fmt"
)

// TraceIDLen is the length in bytes of a trace identifier (16).
//
// SpanIDLen is the length in bytes of a span identifier (8).
const (
	TraceIDLen = 16
	SpanIDLen  = 8
)

// TraceID uniquely identifies a trace.
//
// In OTLP/JSON a TraceID is encoded as a case-insensitive hex string of
// exactly 32 characters (OTLP specification, "JSON Protobuf Encoding"). The
// all-zero value is invalid according to the data model.
type TraceID [TraceIDLen]byte

// SpanID uniquely identifies a span inside a trace.
//
// In OTLP/JSON a SpanID is encoded as a case-insensitive hex string of
// exactly 16 characters. The all-zero value is invalid.
type SpanID [SpanIDLen]byte

// String returns the lowercase hex encoding of the identifier.
func (t TraceID) String() string {
	var b [TraceIDLen * 2]byte
	hex.Encode(b[:], t[:])
	return string(b[:])
}

// String returns the lowercase hex encoding of the identifier.
func (s SpanID) String() string {
	var b [SpanIDLen * 2]byte
	hex.Encode(b[:], s[:])
	return string(b[:])
}

// IsZero reports whether the identifier is unset (all zero bytes). OTLP
// treats such an identifier as invalid, in every signal.
func (t TraceID) IsZero() bool { return t == TraceID{} }

// IsZero reports whether the identifier is unset.
func (s SpanID) IsZero() bool { return s == SpanID{} }

// Valid reports whether the identifier may be used to identify a trace.
func (t TraceID) Valid() bool { return !t.IsZero() }

// Valid reports whether the identifier may be used to identify a span.
func (s SpanID) Valid() bool { return !s.IsZero() }

// ParseTraceID decodes a hex-encoded trace id. The input is case-insensitive
// and must be exactly 32 hexadecimal digits.
func ParseTraceID(s string) (TraceID, error) {
	return parseHexID(TraceIDLen, "trace id", s)
}

// ParseSpanID decodes a hex-encoded span id. The input is case-insensitive
// and must be exactly 16 hexadecimal digits.
func ParseSpanID(s string) (SpanID, error) {
	var out SpanID
	b, err := decodeHex(SpanIDLen, "span id", s)
	if err != nil {
		return out, err
	}
	copy(out[:], b)
	return out, nil
}

// MarshalJSON renders the identifier as a quoted hex string. The empty
// identifier is rendered as "" (which the data model defines as invalid).
func (t TraceID) MarshalJSON() ([]byte, error) {
	b := make([]byte, 0, TraceIDLen*2+2)
	b = append(b, '"')
	b = hex.AppendEncode(b, t[:])
	return append(b, '"'), nil
}

// MarshalJSON renders the identifier as a quoted hex string.
func (s SpanID) MarshalJSON() ([]byte, error) {
	b := make([]byte, 0, SpanIDLen*2+2)
	b = append(b, '"')
	b = hex.AppendEncode(b, s[:])
	return append(b, '"'), nil
}

// UnmarshalJSON accepts a quoted hex string of the exact expected length.
// Both cases are accepted; an empty string decodes to the zero identifier
// (which the data model defines as invalid but which is also how an absent
// identifier is represented in OTLP/JSON).
func (t *TraceID) UnmarshalJSON(data []byte) error {
	s, err := jsonString(data)
	if err != nil {
		return err
	}
	if s == "" {
		*t = TraceID{}
		return nil
	}
	v, err := ParseTraceID(s)
	if err != nil {
		return err
	}
	*t = v
	return nil
}

// UnmarshalJSON accepts a quoted hex string of the exact expected length.
func (s *SpanID) UnmarshalJSON(data []byte) error {
	str, err := jsonString(data)
	if err != nil {
		return err
	}
	if str == "" {
		*s = SpanID{}
		return nil
	}
	v, err := ParseSpanID(str)
	if err != nil {
		return err
	}
	*s = v
	return nil
}

func parseHexID(n int, what, s string) ([16]byte, error) {
	var out [16]byte
	b, err := decodeHex(n, what, s)
	if err != nil {
		return out, err
	}
	copy(out[:], b)
	return out, nil
}

func decodeHex(n int, what, s string) ([]byte, error) {
	if len(s) != n*2 {
		return nil, fmt.Errorf("model: %s must be %d hex characters, got %d", what, n*2, len(s))
	}
	b, err := hex.DecodeString(s)
	if err != nil {
		return nil, fmt.Errorf("model: %s %q is not hex: %w", what, s, err)
	}
	return b, nil
}

// jsonString converts a raw JSON value that must be a null or a string into
// a Go string. Anything else is an error.
func jsonString(data []byte) (string, error) {
	var s string
	if err := json.Unmarshal(data, &s); err != nil {
		return "", fmt.Errorf("model: expected a JSON string, got %s", preview(data))
	}
	return s, nil
}

func preview(data []byte) string {
	const max = 40
	if len(data) > max {
		return string(data[:max]) + "..."
	}
	return string(data)
}
