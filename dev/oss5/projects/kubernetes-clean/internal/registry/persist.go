package registry

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"sort"
)

// SnapshotFormat identifies the on-disk layout version.
const SnapshotFormat = "kubernetes-clean/registry-snapshot/v1"

// Snapshot is the file format: a revision plus every record. It is a plain
// JSON document so it is diffable and greppable.
type Snapshot struct {
	Format   string   `json:"format"`
	Revision uint64   `json:"revision"`
	Records  []Record `json:"records"`
}

// ErrBadSnapshotFormat is returned when a snapshot uses an unknown format.
var ErrBadSnapshotFormat = errors.New("registry: unknown snapshot format")

// Snapshot renders the current state as a Snapshot.
func (s *Store) Snapshot() Snapshot {
	s.mu.RLock()
	defer s.mu.RUnlock()
	snap := Snapshot{
		Format:   SnapshotFormat,
		Revision: s.rev,
		Records:  make([]Record, 0, len(s.records)),
	}
	for _, rec := range s.records {
		snap.Records = append(snap.Records, rec)
	}
	// Deterministic order: sort by key for reproducible files.
	sort.Slice(snap.Records, func(i, j int) bool { return snap.Records[i].Key < snap.Records[j].Key })
	return snap
}

// Restore replaces the store contents with snap. Watchers detached from
// the old revision keep running; the event log is reset, so a watcher
// started before Restore may see a gap (callers should restart watchers
// after a restore). Restore validates the snapshot before touching state.
func (s *Store) Restore(snap Snapshot) error {
	if snap.Format != SnapshotFormat {
		return fmt.Errorf("%w: %q", ErrBadSnapshotFormat, snap.Format)
	}
	records := make(map[string]Record, len(snap.Records))
	var maxRV uint64
	for _, rec := range snap.Records {
		if rec.Key == "" {
			return errors.New("registry: snapshot record with empty key")
		}
		if _, dup := records[rec.Key]; dup {
			return fmt.Errorf("registry: snapshot has duplicate key %q", rec.Key)
		}
		if rec.ResourceVersion > maxRV {
			maxRV = rec.ResourceVersion
		}
		records[rec.Key] = rec
	}
	if snap.Revision < maxRV {
		return fmt.Errorf("registry: snapshot revision %d < max record revision %d", snap.Revision, maxRV)
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	s.records = records
	s.rev = snap.Revision
	s.events = nil
	return nil
}

// Save writes a snapshot to path atomically: the data lands in a sibling
// temp file that is renamed over the destination, so a crash mid-save
// cannot truncate a previous good snapshot.
func (s *Store) Save(path string) error {
	snap := s.Snapshot()
	blob, err := json.MarshalIndent(snap, "", "  ")
	if err != nil {
		return fmt.Errorf("registry: marshal snapshot: %w", err)
	}
	blob = append(blob, '\n')
	dir := filepath.Dir(path)
	tmp, err := os.CreateTemp(dir, ".registry-snapshot-*.tmp")
	if err != nil {
		return fmt.Errorf("registry: create temp: %w", err)
	}
	tmpName := tmp.Name()
	if _, err := tmp.Write(blob); err != nil {
		tmp.Close()
		os.Remove(tmpName)
		return fmt.Errorf("registry: write temp: %w", err)
	}
	if err := tmp.Close(); err != nil {
		os.Remove(tmpName)
		return fmt.Errorf("registry: close temp: %w", err)
	}
	if err := os.Rename(tmpName, path); err != nil {
		os.Remove(tmpName)
		return fmt.Errorf("registry: rename: %w", err)
	}
	return nil
}

// Load restores the store from the snapshot at path. A missing file
// leaves the store empty (and is not an error), so Open works for fresh
// deployments.
func (s *Store) Load(path string) error {
	blob, err := os.ReadFile(path)
	if err != nil {
		if errors.Is(err, os.ErrNotExist) {
			return nil
		}
		return fmt.Errorf("registry: read snapshot: %w", err)
	}
	var snap Snapshot
	if err := json.Unmarshal(blob, &snap); err != nil {
		return fmt.Errorf("registry: decode snapshot: %w", err)
	}
	return s.Restore(snap)
}

// Open returns a Store loaded from path, or an empty store when the file
// does not exist yet.
func Open(path string) (*Store, error) {
	s := New()
	if err := s.Load(path); err != nil {
		return nil, err
	}
	return s, nil
}
