package registry

import (
	"errors"
	"testing"
	"time"
)

// drain collects events until the channel is empty or the deadline hits.
func drain(t *testing.T, w *Watcher, wait time.Duration) []Event {
	t.Helper()
	var out []Event
	deadline := time.After(2 * time.Second)
	for {
		select {
		case ev, ok := <-w.Events():
			if !ok {
				return out
			}
			out = append(out, ev)
			// Quick check for already-buffered siblings.
			select {
			case ev2, ok2 := <-w.Events():
				if !ok2 {
					return out
				}
				out = append(out, ev2)
			case <-time.After(wait):
				return out
			}
		case <-deadline:
			t.Fatal("watch timed out waiting for events")
		case <-time.After(50 * time.Millisecond):
			return out
		}
	}
}

func newStoreWith(n int) *Store {
	s := New()
	for i := 0; i < n; i++ {
		key := "/pods/default/p" + string(rune('a'+i))
		if _, err := s.Create(key, pod(string(rune('a'+i)), "img")); err != nil {
			panic(err)
		}
	}
	return s
}

func TestWatchReplayFromZero(t *testing.T) {
	s := newStoreWith(3)
	w, err := s.Watch(0)
	if err != nil {
		t.Fatalf("Watch(0): %v", err)
	}
	defer w.Stop()
	events := drain(t, w, 20*time.Millisecond)
	if len(events) != 3 {
		t.Fatalf("replayed %d events, want 3", len(events))
	}
	for i, ev := range events {
		if ev.Type != Added {
			t.Errorf("event %d type = %s, want ADDED", i, ev.Type)
		}
		if ev.ResourceVersion != uint64(i+1) {
			t.Errorf("event %d rv = %d, want %d", i, ev.ResourceVersion, i+1)
		}
	}
}

func TestWatchFromMiddle(t *testing.T) {
	s := newStoreWith(3)
	w, err := s.Watch(2)
	if err != nil {
		t.Fatalf("Watch(2): %v", err)
	}
	defer w.Stop()
	events := drain(t, w, 20*time.Millisecond)
	if len(events) != 1 || events[0].ResourceVersion != 3 {
		t.Fatalf("events = %+v, want only rv 3", events)
	}
}

func TestWatchLiveEvents(t *testing.T) {
	s := newStoreWith(1)
	w := s.WatchCurrent()
	defer w.Stop()

	s.Create("/pods/default/live", pod("live", "img"))
	s.Update("/pods/default/live", pod("live", "img2"))
	s.Delete("/pods/default/live")

	events := drain(t, w, 30*time.Millisecond)
	if len(events) != 3 {
		t.Fatalf("got %d events, want 3: %+v", len(events), events)
	}
	want := []EventType{Added, Modified, Deleted}
	for i, ev := range events {
		if ev.Type != want[i] {
			t.Errorf("event %d = %s, want %s", i, ev.Type, want[i])
		}
	}
	// Deleted events carry the last known object.
	if events[2].Object == nil {
		t.Error("deleted event should carry the last object")
	}
}

func TestWatchStopClosesChannel(t *testing.T) {
	s := newStoreWith(1)
	w := s.WatchCurrent()
	w.Stop()
	select {
	case _, ok := <-w.Events():
		if ok {
			t.Error("channel should be closed after Stop")
		}
	case <-time.After(time.Second):
		t.Fatal("channel not closed after Stop")
	}
	w.Stop() // must not panic (double stop)

	// A stopped watcher receives nothing further.
	s.Create("/pods/default/after", pod("after", "img"))
	select {
	case ev, ok := <-w.Events():
		if ok {
			t.Errorf("stopped watcher got %+v", ev)
		}
	case <-time.After(30 * time.Millisecond):
	}
}

func TestWatchFutureRevisionRejected(t *testing.T) {
	s := newStoreWith(2)
	if _, err := s.Watch(999); err == nil {
		t.Error("Watch(future) must fail")
	}
}

func TestWatchCompaction(t *testing.T) {
	s := NewWithEventLog(4)
	for i := 0; i < 10; i++ {
		s.Create("/pods/default/p"+string(rune('a'+i)), pod("p", "img"))
	}
	// Oldest retained event is now well past rv 1.
	if oldest := s.OldestEventRV(); oldest <= 1 {
		t.Fatalf("oldest event rv = %d, want > 1", oldest)
	}
	_, err := s.Watch(1)
	if !errors.Is(err, ErrCompacted) {
		t.Errorf("Watch(1) = %v, want ErrCompacted", err)
	}
	// Watching from a retained revision works. fromRV is exclusive, so
	// from the oldest event exactly (logSize-1) newer events remain.
	w, err := s.Watch(s.OldestEventRV())
	if err != nil {
		t.Fatalf("Watch(oldest): %v", err)
	}
	defer w.Stop()
	events := drain(t, w, 20*time.Millisecond)
	if len(events) != 3 {
		t.Errorf("replayed %d events, want 3", len(events))
	}
}

func TestWatchMultipleWatchers(t *testing.T) {
	s := newStoreWith(1)
	w1 := s.WatchCurrent()
	w2 := s.WatchCurrent()
	defer w1.Stop()
	defer w2.Stop()
	s.Create("/pods/default/x", pod("x", "img"))
	for i, w := range []*Watcher{w1, w2} {
		events := drain(t, w, 30*time.Millisecond)
		if len(events) != 1 {
			t.Errorf("watcher %d got %d events, want 1", i, len(events))
		}
	}
}

func TestWatcherDroppedOnOverflow(t *testing.T) {
	s := New()
	w := s.WatchCurrent()
	defer w.Stop()
	// Far more events than the buffer: some must be dropped, not blocking.
	for i := 0; i < WatcherBufferSize+20; i++ {
		if _, err := s.Create("/pods/default/p"+string(rune('a'+i%26))+string(rune('0'+i/26)), pod("p", "img")); err != nil {
			t.Fatal(err)
		}
	}
	if w.Dropped() == 0 {
		t.Error("expected some events to be dropped with a full buffer")
	}
	if s.Dropped() != w.Dropped() {
		t.Errorf("store dropped %d != watcher dropped %d", s.Dropped(), w.Dropped())
	}
}
