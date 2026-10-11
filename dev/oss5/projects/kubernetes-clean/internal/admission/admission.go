// Package admission implements a minimal admission control chain.
//
// The two-phase shape follows the public Kubernetes design: mutating
// admission plugins run first (before storage), then validating plugins
// run on the mutated object (inside the storage transaction). The first
// plugin to reject aborts the whole request. This package is a clean-room
// implementation: it imports no k8s.io/* packages and contains no
// upstream Kubernetes code.
package admission

import (
	"context"
	"errors"
)

// Operation is the kind of API operation being admitted.
type Operation string

// Operations. The strings match the public admission.k8s.io vocabulary.
const (
	Create Operation = "CREATE"
	Update Operation = "UPDATE"
	Delete Operation = "DELETE"
)

// Attributes describes one request flowing through the chain. Object is a
// decoded JSON document (generic map); OldObject is the previous state for
// updates and deletes. Ctx carries the request context so that plugins
// such as webhooks can honor deadlines.
type Attributes struct {
	Ctx        context.Context
	Operation  Operation
	APIGroup   string // "" for the core group
	APIVersion string
	Kind       string
	Resource   string
	Namespace  string
	Name       string
	User       string
	Object     map[string]any
	OldObject  map[string]any
}

// MutationInterface mutates the object before it reaches storage. The
// returned Attributes carry the (possibly) transformed object.
type MutationInterface interface {
	Admit(a Attributes) (Attributes, error)
	// Handles reports whether the plugin applies to op.
	Handles(op Operation) bool
}

// ValidationInterface validates the object as it is about to be persisted.
type ValidationInterface interface {
	Validate(a Attributes) error
	// Handles reports whether the plugin applies to op.
	Handles(op Operation) bool
}

// DeniedError is a rejection from an admission plugin. Reasons must be
// safe to surface to the API client.
type DeniedError struct {
	Reason string
}

// Error implements error.
func (e *DeniedError) Error() string { return "admission denied: " + e.Reason }

// Deny builds a rejection with a human-readable reason.
func Deny(reason string) error { return &DeniedError{Reason: reason} }

// IsDenied reports whether err is a rejection (as opposed to an internal
// failure such as a webhook timeout).
func IsDenied(err error) bool {
	var de *DeniedError
	return errors.As(err, &de)
}

// withContext guarantees a non-nil context so plugins never have to check.
func withContext(a Attributes) Attributes {
	if a.Ctx == nil {
		a.Ctx = context.Background()
	}
	return a
}

// deepCopyValue returns a deep copy of a decoded JSON value.
func deepCopyValue(v any) any {
	switch t := v.(type) {
	case map[string]any:
		out := make(map[string]any, len(t))
		for k, vv := range t {
			out[k] = deepCopyValue(vv)
		}
		return out
	case []any:
		out := make([]any, len(t))
		for i, vv := range t {
			out[i] = deepCopyValue(vv)
		}
		return out
	default:
		return v
	}
}

// deepCopyObject returns a deep copy of a decoded JSON object.
func deepCopyObject(m map[string]any) map[string]any {
	if m == nil {
		return nil
	}
	return deepCopyValue(m).(map[string]any)
}

// errNilClient is returned when a webhook has no client configured.
var errNilClient = errors.New("admission: webhook has no client")
