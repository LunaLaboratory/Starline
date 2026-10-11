package registry

import (
	"errors"
	"fmt"
)

// EventType classifies a watch event.
type EventType string

// Event types.
const (
	Added    EventType = "ADDED"
	Modified EventType = "MODIFIED"
	Deleted  EventType = "DELETED"
)

// Event is one change notification. Deleted events still carry the last
// known object so watchers can clean up derived state.
type Event struct {
	Type            EventType
	Key             string
	Object          Object
	ResourceVersion uint64
}

// ErrCompacted is returned when a caller asks to watch from a resource
// version older than the retained event log; the client must re-list.
var ErrCompacted = errors.New("registry: requested resource version is compacted")

// WatcherBufferSize is the per-watcher channel capacity. Oversized
// bursts drop events instead of blocking the store.
const WatcherBufferSize = 64

// Watcher is a live change feed. Receive from Events and call Stop when
// done. A watcher must be stopped even if unused, or it leaks until the
// store is dropped.
type Watcher struct {
	ch      chan Event
	store   *Store
	id      uint64
	fromRV  uint64
	dropped uint64
	stopped bool
}

// Events returns the receive channel. It closes when the watcher stops.
func (w *Watcher) Events() <-chan Event { return w.ch }

// FromRV returns the resource version the watcher started from.
func (w *Watcher) FromRV() uint64 { return w.fromRV }

// Dropped returns how many events this watcher missed because its buffer
// was full.
func (w *Watcher) Dropped() uint64 { return w.store.countDropped(w.id) }

// Stop detaches the watcher and closes its channel. Calling Stop twice is
// safe.
func (w *Watcher) Stop() { w.store.stopWatcher(w.id) }

// Watch returns a Watcher fed with events after fromRV. fromRV 0 replays
// the entire retained log; the current revision means "only new events".
// Replayed events are buffered before the watcher is returned, so no
// event can slip in between replay and the first receive.
//
// If fromRV is older than the oldest retained event, Watch returns
// ErrCompacted and the caller should re-list then watch from the listed
// resource version.
func (s *Store) Watch(fromRV uint64) (*Watcher, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	if fromRV > s.rev {
		return nil, fmt.Errorf("registry: resource version %d is in the future (current %d)", fromRV, s.rev)
	}
	oldest := uint64(0)
	if n := len(s.events); n > 0 {
		oldest = s.events[0].ResourceVersion
	}
	if fromRV > 0 && fromRV < oldest {
		return nil, fmt.Errorf("%w: asked for %d, oldest retained is %d", ErrCompacted, fromRV, oldest)
	}
	w := &Watcher{
		ch:     make(chan Event, WatcherBufferSize),
		store:  s,
		id:     s.nextWID,
		fromRV: fromRV,
	}
	s.nextWID++
	s.watchers[w.id] = w
	for _, ev := range s.events {
		if ev.ResourceVersion > fromRV {
			w.ch <- ev // buffer is >= log size, so this never blocks
		}
	}
	return w, nil
}

// WatchCurrent returns a Watcher that only sees events after the current
// revision.
func (s *Store) WatchCurrent() *Watcher {
	w, err := s.Watch(s.Revision())
	if err != nil {
		// Watch(current) cannot fail: fromRV <= rev always holds.
		panic(fmt.Sprintf("registry: WatchCurrent: %v", err))
	}
	return w
}

// OldestEventRV returns the resource version of the oldest retained watch
// event, or 0 when the log is empty.
func (s *Store) OldestEventRV() uint64 {
	s.mu.RLock()
	defer s.mu.RUnlock()
	if len(s.events) == 0 {
		return 0
	}
	return s.events[0].ResourceVersion
}

// Dropped returns how many events any watcher missed in total.
func (s *Store) Dropped() uint64 {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.dropped
}

// stopWatcher detaches w and closes its channel. It must not be called
// while holding s.mu.
func (s *Store) stopWatcher(id uint64) {
	s.mu.Lock()
	defer s.mu.Unlock()
	w, ok := s.watchers[id]
	if !ok {
		return
	}
	delete(s.watchers, id)
	if !w.stopped {
		w.stopped = true
		close(w.ch)
	}
}

// countDropped reads a watcher's drop counter. The counter lives on the
// watcher but is only mutated under the store lock.
func (s *Store) countDropped(id uint64) uint64 {
	s.mu.RLock()
	defer s.mu.RUnlock()
	if w, ok := s.watchers[id]; ok {
		return w.dropped
	}
	return 0
}
