// Package registry implements a tiny generic object store with monotonic
// resource versions, optimistic locking and watch support.
//
// It models the subset of the Kubernetes API server storage layer that
// matters for learning: Create / Get / List / Update / Delete, a
// GuaranteedUpdate read-modify-write with optimistic locking, and a watch
// feed. Objects are opaque JSON payloads; the store tracks a single
// monotonically increasing resource version, the way a single etcd
// cluster's revision backs an API server. This package is a clean-room
// implementation: it imports no k8s.io/* packages and no etcd client, and
// contains no upstream Kubernetes code.
package registry

import (
	"encoding/json"
	"errors"
	"fmt"
	"sort"
	"sync"
)

// Object is an opaque JSON payload stored by the registry.
type Object = json.RawMessage

// Record is one stored object plus its storage metadata.
type Record struct {
	Key             string `json:"key"`
	ResourceVersion uint64 `json:"resourceVersion"`
	Object          Object `json:"object"`
}

// Errors returned by the store. They mirror the API server's client-facing
// conflict vocabulary (AlreadyExists -> HTTP 409, NotFound -> HTTP 404).
var (
	ErrNotFound      = errors.New("registry: key not found")
	ErrAlreadyExists = errors.New("registry: key already exists")
	ErrConflict      = errors.New("registry: resource version conflict")
	// ErrResourceVersionSet is returned by Create when the payload still
	// carries a resourceVersion: clients must not set it on create.
	ErrResourceVersionSet = errors.New("registry: resourceVersion must be unset on create")
)

// DefaultEventLogSize is how many watch events the store retains for
// replay. It stands in for the API server's watch cache window.
const DefaultEventLogSize = 1024

// Store is an in-memory registry with file persistence and watch.
//
// All methods are safe for concurrent use. A single RWMutex guards the
// whole store; this is intentionally simpler than the sharded, per-key
// locking of a real API server and keeps the optimistic-locking semantics
// easy to reason about.
type Store struct {
	mu       sync.RWMutex
	rev      uint64
	records  map[string]Record
	watchers map[uint64]*Watcher
	nextWID  uint64

	events    []Event // ring buffer, oldest first
	maxEvents int
	dropped   uint64 // events dropped for slow watchers
}

// New returns an empty Store with the default event log size.
func New() *Store {
	return NewWithEventLog(DefaultEventLogSize)
}

// NewWithEventLog returns a Store retaining at most maxEvents watch
// events for replay. Watchers that ask for a resource version older than
// the oldest retained event get ErrCompacted.
func NewWithEventLog(maxEvents int) *Store {
	if maxEvents < 1 {
		maxEvents = 1
	}
	return &Store{
		records:   map[string]Record{},
		watchers:  map[uint64]*Watcher{},
		maxEvents: maxEvents,
	}
}

// Revision returns the store's current resource version. Every accepted
// mutation bumps it by exactly one.
func (s *Store) Revision() uint64 {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.rev
}

// Create stores obj under key. It fails with ErrAlreadyExists when the key
// exists, and with ErrResourceVersionSet when the payload carries a
// non-empty resourceVersion field.
func (s *Store) Create(key string, obj Object) (Record, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if _, ok := s.records[key]; ok {
		return Record{}, ErrAlreadyExists
	}
	if err := checkUnsetResourceVersion(obj); err != nil {
		return Record{}, err
	}
	return s.putLocked(key, obj, Added), nil
}

// Get returns the record stored under key.
func (s *Store) Get(key string) (Record, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()
	rec, ok := s.records[key]
	if !ok {
		return Record{}, ErrNotFound
	}
	return rec, nil
}

// Exists reports whether key is present.
func (s *Store) Exists(key string) bool {
	s.mu.RLock()
	defer s.mu.RUnlock()
	_, ok := s.records[key]
	return ok
}

// List returns every record whose key starts with prefix, ordered by key.
// An empty prefix lists everything.
func (s *Store) List(prefix string) []Record {
	s.mu.RLock()
	defer s.mu.RUnlock()
	out := make([]Record, 0, len(s.records))
	for k, rec := range s.records {
		if len(prefix) == 0 || len(k) >= len(prefix) && k[:len(prefix)] == prefix {
			out = append(out, rec)
		}
	}
	sort.Slice(out, func(i, j int) bool { return out[i].Key < out[j].Key })
	return out
}

// Count returns the number of stored records.
func (s *Store) Count() int {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return len(s.records)
}

// Update replaces the object under key unconditionally. Callers that need
// read-modify-write safety must use GuaranteedUpdate instead; Update is
// the administrative "overwrite whatever is there" path.
func (s *Store) Update(key string, obj Object) (Record, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if _, ok := s.records[key]; !ok {
		return Record{}, ErrNotFound
	}
	return s.putLocked(key, obj, Modified), nil
}

// GuaranteedUpdate is the optimistic read-modify-write primitive: it reads
// the current object, hands it to mutate, and writes the result only if
// the stored resource version still equals expectedRV. On mismatch it
// returns ErrConflict and calls neither mutate nor any watcher.
//
// Unlike the upstream API server (which retries the caller's function),
// this implementation surfaces the conflict to the caller, who decides
// whether to re-read and retry. See SPEC.md.
func (s *Store) GuaranteedUpdate(key string, expectedRV uint64, mutate func(cur Object) (Object, error)) (Record, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	cur, ok := s.records[key]
	if !ok {
		return Record{}, ErrNotFound
	}
	if cur.ResourceVersion != expectedRV {
		return Record{}, fmt.Errorf("%w: key %q is at %d, expected %d",
			ErrConflict, key, cur.ResourceVersion, expectedRV)
	}
	next, err := mutate(cur.Object)
	if err != nil {
		return Record{}, err
	}
	return s.putLocked(key, next, Modified), nil
}

// GuaranteedDelete deletes key only when its resource version still
// equals expectedRV.
func (s *Store) GuaranteedDelete(key string, expectedRV uint64) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	cur, ok := s.records[key]
	if !ok {
		return ErrNotFound
	}
	if cur.ResourceVersion != expectedRV {
		return fmt.Errorf("%w: key %q is at %d, expected %d",
			ErrConflict, key, cur.ResourceVersion, expectedRV)
	}
	delete(s.records, key)
	s.emitLocked(Event{Type: Deleted, Key: key, Object: cur.Object, ResourceVersion: 0})
	return nil
}

// Delete removes key unconditionally.
func (s *Store) Delete(key string) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	cur, ok := s.records[key]
	if !ok {
		return ErrNotFound
	}
	delete(s.records, key)
	s.emitLocked(Event{Type: Deleted, Key: key, Object: cur.Object, ResourceVersion: 0})
	return nil
}

// putLocked writes the record, bumps the revision and emits an event.
// The caller must hold s.mu.
func (s *Store) putLocked(key string, obj Object, t EventType) Record {
	s.rev++
	rec := Record{Key: key, ResourceVersion: s.rev, Object: obj}
	s.records[key] = rec
	s.emitLocked(Event{Type: t, Key: key, Object: obj, ResourceVersion: rec.ResourceVersion})
	return rec
}

// emitLocked appends one event to the ring buffer and fans it out to
// watchers. Sends are non-blocking: a watcher whose buffer is full misses
// the event and the drop is counted. The caller must hold s.mu.
func (s *Store) emitLocked(ev Event) {
	s.events = append(s.events, ev)
	if len(s.events) > s.maxEvents {
		s.events = s.events[len(s.events)-s.maxEvents:]
	}
	for _, w := range s.watchers {
		select {
		case w.ch <- ev:
		default:
			w.dropped++
			s.dropped++
		}
	}
}

// checkUnsetResourceVersion rejects create payloads that carry a
// resourceVersion, mirroring the API server's "must not set" rule.
func checkUnsetResourceVersion(obj Object) error {
	var probe map[string]json.RawMessage
	if err := json.Unmarshal(obj, &probe); err != nil {
		// Non-object payloads (arrays, scalars) are stored as-is.
		return nil
	}
	raw, ok := probe["resourceVersion"]
	if !ok {
		return nil
	}
	var rv string
	if err := json.Unmarshal(raw, &rv); err != nil {
		return ErrResourceVersionSet
	}
	if rv != "" {
		return ErrResourceVersionSet
	}
	return nil
}
