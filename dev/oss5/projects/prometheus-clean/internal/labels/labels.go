// Package labels implements the label model used by the rest of the module:
// an immutable, name-sorted set of name/value pairs, a stable hash over the
// set, and the four Prometheus matcher types.
package labels

import (
	"sort"
	"strconv"
	"strings"
)

// Label is one name/value pair.
type Label struct {
	Name  string
	Value string
}

// Labels is an immutable set of labels, sorted by Name without duplicates.
type Labels []Label

// New builds a Labels value from the given pairs. It returns an error if a
// name occurs twice or if a name is empty. The result is always sorted.
func New(ls ...Label) (Labels, error) {
	if len(ls) == 0 {
		return Labels{}, nil
	}
	out := make(Labels, len(ls))
	copy(out, ls)
	sort.SliceStable(out, func(i, j int) bool { return out[i].Name < out[j].Name })
	for i := 1; i < len(out); i++ {
		if out[i-1].Name == out[i].Name {
			return nil, &DuplicateError{Name: out[i].Name}
		}
	}
	if out[0].Name == "" {
		return nil, &EmptyNameError{}
	}
	return out, nil
}

// FromMap builds Labels from a map. The map is copied, so later changes of the
// map do not affect the result.
func FromMap(m map[string]string) (Labels, error) {
	ls := make(Labels, 0, len(m))
	for k, v := range m {
		ls = append(ls, Label{Name: k, Value: v})
	}
	return New(ls...)
}

// Get returns the value of the label with the given name. The second result
// reports whether the label exists.
func (ls Labels) Get(name string) (string, bool) {
	for _, l := range ls {
		if l.Name == name {
			return l.Value, true
		}
	}
	return "", false
}

// Has reports whether a label with the given name exists.
func (ls Labels) Has(name string) bool {
	_, ok := ls.Get(name)
	return ok
}

// Map returns the label set as a fresh map.
func (ls Labels) Map() map[string]string {
	m := make(map[string]string, len(ls))
	for _, l := range ls {
		m[l.Name] = l.Value
	}
	return m
}

// WithoutEmpty returns a copy without labels whose value is the empty string.
func (ls Labels) WithoutEmpty() Labels {
	out := make(Labels, 0, len(ls))
	for _, l := range ls {
		if l.Value != "" {
			out = append(out, l)
		}
	}
	return out
}

// Equal reports whether two label sets are identical.
func (ls Labels) Equal(other Labels) bool {
	if len(ls) != len(other) {
		return false
	}
	for i := range ls {
		if ls[i] != other[i] {
			return false
		}
	}
	return true
}

// IsEmpty reports whether the set has no labels at all.
func (ls Labels) IsEmpty() bool { return len(ls) == 0 }

// String renders the set in the Prometheus style, e.g. {__name__="up",
// job="node"}. An empty set renders as {}.
func (ls Labels) String() string {
	var b strings.Builder
	b.WriteByte('{')
	for i, l := range ls {
		if i > 0 {
			b.WriteString(", ")
		}
		b.WriteString(l.Name)
		b.WriteByte('=')
		b.WriteString(strconv.Quote(l.Value))
	}
	b.WriteByte('}')
	return b.String()
}

// Hash returns a 64-bit FNV-1a hash of the canonical form of the set. Two
// equal label sets always produce the same value; the hash is not
// cryptographic and is only used for identity inside this module.
func (ls Labels) Hash() uint64 {
	h := uint64(14695981039346656037) // FNV-1a 64 offset basis
	for _, l := range ls {
		for i := 0; i < len(l.Name); i++ {
			h ^= uint64(l.Name[i])
			h *= 1099511628211
		}
		h ^= uint64(0xff) // separator that cannot appear in a name
		h *= 1099511628211
		for i := 0; i < len(l.Value); i++ {
			h ^= uint64(l.Value[i])
			h *= 1099511628211
		}
		h ^= uint64(0xfe) // separator between pairs
		h *= 1099511628211
	}
	return h
}

// Errors returned by New.

type DuplicateError struct{ Name string }

func (e *DuplicateError) Error() string {
	return "labels: duplicate label name " + strconv.Quote(e.Name)
}

type EmptyNameError struct{}

func (e *EmptyNameError) Error() string { return "labels: empty label name" }
