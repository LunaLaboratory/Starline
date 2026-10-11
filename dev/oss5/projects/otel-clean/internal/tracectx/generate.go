package tracectx

import (
	crand "crypto/rand"
	"fmt"

	"github.com/example/otel-clean/internal/otlp/model"
)

// NewSpanContext generates a fresh span context: a random trace id, a random
// span id, version MaxSupportedVersion, and no flags set. The sampled flag
// is left clear because the specification says it should default to 0 when a
// component starts a trace itself.
//
// Randomness is taken from crypto/rand. The specification requires that a
// trace id generator not use user identifiable input as a seed, which is what
// this does.
func NewSpanContext() (SpanContext, error) {
	var tid model.TraceID
	if _, err := crand.Read(tid[:]); err != nil {
		return SpanContext{}, fmt.Errorf("tracectx: cannot read random trace id: %w", err)
	}
	if !tid.Valid() {
		return SpanContext{}, fmt.Errorf("tracectx: random trace id is all zeroes")
	}
	sid, err := NewSpanID()
	if err != nil {
		return SpanContext{}, err
	}
	return SpanContext{
		Version: MaxSupportedVersion,
		TraceID: tid,
		SpanID:  sid,
		Flags:   0,
	}, nil
}

// NewSpanID generates a random span id.
func NewSpanID() (model.SpanID, error) {
	var sid model.SpanID
	if _, err := crand.Read(sid[:]); err != nil {
		return model.SpanID{}, fmt.Errorf("tracectx: cannot read random span id: %w", err)
	}
	if !sid.Valid() {
		return model.SpanID{}, fmt.Errorf("tracectx: random span id is all zeroes")
	}
	return sid, nil
}

// Child returns a span context for a new span inside the same trace: the same
// trace id and flags, and a fresh random span id. It is the mutation a
// participating service applies to its outgoing request.
func (sc SpanContext) Child() (SpanContext, error) {
	sid, err := NewSpanID()
	if err != nil {
		return SpanContext{}, err
	}
	return sc.WithSpanID(sid), nil
}
