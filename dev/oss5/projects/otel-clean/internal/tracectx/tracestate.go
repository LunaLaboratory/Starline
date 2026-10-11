package tracectx

import (
	"fmt"
	"strings"
)

// TraceState is a tracestate header value: an ordered list of list-members.
//
// The order is significant: the leftmost member is the one written by the
// most recent system, so it should correspond to the traceparent that was
// written alongside the header. Because of that, Set inserts or moves a
// member to the front instead of appending.
type TraceState []Member

// Member is one list-member: a key and its opaque value.
type Member struct {
	Key   string
	Value string
}

// Len returns the length of the rendered "key=value" entry, which is the unit
// used by the truncation rules of the specification.
func (m Member) Len() int { return len(m.Key) + 1 + len(m.Value) }

// String renders the member.
func (m Member) String() string { return m.Key + "=" + m.Value }

// ParseTraceState parses a tracestate header value.
//
// The specification allows empty and whitespace-only list-members (some
// intermediaries inject whitespace after a comma), so those are skipped
// rather than rejected. Any other malformed member, a duplicate key, or more
// than TraceStateMaxMembers members is an error wrapping
// ErrInvalidTraceState.
func ParseTraceState(v string) (TraceState, error) {
	if strings.TrimSpace(v) == "" {
		return nil, nil
	}
	raw := strings.Split(v, ",")
	out := make(TraceState, 0, len(raw))
	for _, part := range raw {
		m := strings.TrimSpace(part)
		if m == "" {
			continue
		}
		eq := strings.IndexByte(m, '=')
		if eq <= 0 {
			return nil, fmt.Errorf("%w: list-member %q has no key", ErrInvalidTraceState, m)
		}
		member := Member{Key: m[:eq], Value: m[eq+1:]}
		if err := member.Validate(); err != nil {
			return nil, fmt.Errorf("%w: list-member %q: %v", ErrInvalidTraceState, m, err)
		}
		out = append(out, member)
	}
	if len(out) > TraceStateMaxMembers {
		return nil, fmt.Errorf("%w: %d list-members, at most %d are allowed",
			ErrInvalidTraceState, len(out), TraceStateMaxMembers)
	}
	if err := out.Validate(); err != nil {
		return nil, err
	}
	return out, nil
}

// String renders the header value. An empty state renders as the empty
// string; carriers should omit the header in that case.
func (s TraceState) String() string {
	if len(s) == 0 {
		return ""
	}
	parts := make([]string, len(s))
	for i, m := range s {
		parts[i] = m.String()
	}
	return strings.Join(parts, ",")
}

// Len reports the number of members.
func (s TraceState) Len() int { return len(s) }

// Validate reports whether every member is well formed and no key repeats.
func (s TraceState) Validate() error {
	if len(s) > TraceStateMaxMembers {
		return fmt.Errorf("%w: %d list-members, at most %d are allowed",
			ErrInvalidTraceState, len(s), TraceStateMaxMembers)
	}
	seen := make(map[string]struct{}, len(s))
	for i, m := range s {
		if err := m.Validate(); err != nil {
			return fmt.Errorf("list-member %d: %w", i, err)
		}
		if _, dup := seen[m.Key]; dup {
			return fmt.Errorf("%w: duplicate key %q", ErrInvalidTraceState, m.Key)
		}
		seen[m.Key] = struct{}{}
	}
	return nil
}

// Validate reports whether the member's key and value obey the grammar:
// lowercase key characters, at most 256 characters each, and a value that
// holds printable ASCII without commas, equals signs or a trailing space.
func (m Member) Validate() error {
	if err := validateKey(m.Key); err != nil {
		return err
	}
	if len(m.Value) == 0 {
		return fmt.Errorf("value is empty")
	}
	if len(m.Value) > TraceStateMaxValueLen {
		return fmt.Errorf("value is %d characters, at most %d are allowed",
			len(m.Value), TraceStateMaxValueLen)
	}
	for i := 0; i < len(m.Value); i++ {
		c := m.Value[i]
		if c < 0x20 || c > 0x7e {
			return fmt.Errorf("value holds byte %#02x outside printable ASCII", c)
		}
		if c == ',' || c == '=' {
			return fmt.Errorf("value holds the separator %q", string(rune(c)))
		}
	}
	if m.Value[len(m.Value)-1] == ' ' {
		return fmt.Errorf("value has a trailing space")
	}
	return nil
}

func validateKey(key string) error {
	if key == "" {
		return fmt.Errorf("key is empty")
	}
	if len(key) > TraceStateMaxKeyLen {
		return fmt.Errorf("key is %d characters, at most %d are allowed",
			len(key), TraceStateMaxKeyLen)
	}
	if at := strings.IndexByte(key, '@'); at >= 0 {
		tenant, system := key[:at], key[at+1:]
		// A tenant-id may start with a letter or a digit; a system-id must
		// start with a letter.
		if !validKeyChars(tenant, TraceStateMaxTenantLen, true) {
			return fmt.Errorf("tenant-id %q is not valid", tenant)
		}
		if !validKeyChars(system, TraceStateMaxSystemLen, false) {
			return fmt.Errorf("system-id %q is not valid", system)
		}
		return nil
	}
	if !validKeyChars(key, TraceStateMaxKeyLen, false) {
		return fmt.Errorf("key %q is not a simple key", key)
	}
	return nil
}

// validKeyChars checks the character set and the length of a tracestate key,
// or of one part of a multi-tenant key. Key characters are lowercase letters,
// digits, "_", "-", "*" and "/"; only a tenant-id may start with a digit.
func validKeyChars(s string, max int, digitStartOK bool) bool {
	if s == "" || len(s) > max {
		return false
	}
	for i := 0; i < len(s); i++ {
		c := s[i]
		switch {
		case c >= 'a' && c <= 'z':
		case c >= '0' && c <= '9':
		case c == '_', c == '-', c == '*', c == '/':
		default:
			return false
		}
		if i == 0 {
			isLetter := c >= 'a' && c <= 'z'
			isDigit := c >= '0' && c <= '9'
			if !isLetter && !(digitStartOK && isDigit) {
				return false
			}
		}
	}
	return true
}

// Get returns the value stored for key.
func (s TraceState) Get(key string) (string, bool) {
	for _, m := range s {
		if m.Key == key {
			return m.Value, true
		}
	}
	return "", false
}

// Has reports whether key is present.
func (s TraceState) Has(key string) bool {
	_, ok := s.Get(key)
	return ok
}

// Set returns a list with key set to value. A new member is placed at the
// front of the list; an existing key keeps a single entry and is moved to the
// front, because the specification says a modified key should be the
// leftmost one. The receiver is not modified.
func (s TraceState) Set(key, value string) (TraceState, error) {
	m := Member{Key: key, Value: value}
	if err := m.Validate(); err != nil {
		return nil, fmt.Errorf("%w: %v", ErrInvalidTraceState, err)
	}
	out := make(TraceState, 0, len(s)+1)
	out = append(out, m)
	for _, existing := range s {
		if existing.Key == key {
			continue
		}
		out = append(out, existing)
	}
	if len(out) > TraceStateMaxMembers {
		return nil, fmt.Errorf("%w: %d list-members would exceed the limit of %d",
			ErrInvalidTraceState, len(out), TraceStateMaxMembers)
	}
	return out, nil
}

// Delete returns a list without key, preserving the order of the rest.
func (s TraceState) Delete(key string) TraceState {
	out := make(TraceState, 0, len(s))
	for _, m := range s {
		if m.Key == key {
			continue
		}
		out = append(out, m)
	}
	return out
}

// Truncate shortens the list so that its rendered form fits in maxLen bytes,
// following the specification: whole entries only, entries longer than
// TraceStateLargeEntryLen removed first, then entries removed from the end.
// The input is returned unchanged when it already fits.
func (s TraceState) Truncate(maxLen int) TraceState {
	if maxLen <= 0 || len(s.String()) <= maxLen {
		return s
	}
	work := make(TraceState, 0, len(s))
	for _, m := range s {
		if m.Len() > TraceStateLargeEntryLen {
			continue
		}
		work = append(work, m)
	}
	if len(work.String()) <= maxLen {
		return work
	}
	for len(work) > 0 && len(work.String()) > maxLen {
		work = work[:len(work)-1]
	}
	return work
}

// SuggestedLimit is the size of tracestate a vendor should be able to
// propagate: 512 characters including separators.
func SuggestedLimit() int { return traceStateSuggestedMaxLen }
