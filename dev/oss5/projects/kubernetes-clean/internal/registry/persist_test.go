package registry

import (
	"bytes"
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"testing"
)

// compactJSON strips insignificant whitespace so that payloads can be
// compared across a MarshalIndent round-trip.
func compactJSON(t *testing.T, obj Object) string {
	t.Helper()
	var buf bytes.Buffer
	if err := json.Compact(&buf, obj); err != nil {
		t.Fatalf("compact: %v", err)
	}
	return buf.String()
}

func TestSaveLoadRoundTrip(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "snapshot.json")

	s := New()
	for _, name := range []string{"a", "b", "c"} {
		if _, err := s.Create("/pods/default/"+name, pod(name, "img")); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := s.GuaranteedUpdate("/pods/default/b", 2, func(Object) (Object, error) {
		return pod("b", "img2"), nil
	}); err != nil {
		t.Fatal(err)
	}
	if err := s.Delete("/pods/default/c"); err != nil {
		t.Fatal(err)
	}
	if err := s.Save(path); err != nil {
		t.Fatalf("Save: %v", err)
	}

	loaded, err := Open(path)
	if err != nil {
		t.Fatalf("Open: %v", err)
	}
	if loaded.Revision() != s.Revision() {
		t.Errorf("revision = %d, want %d", loaded.Revision(), s.Revision())
	}
	if loaded.Count() != s.Count() {
		t.Fatalf("count = %d, want %d", loaded.Count(), s.Count())
	}
	want := s.List("")
	got := loaded.List("")
	for i := range want {
		if got[i].Key != want[i].Key || got[i].ResourceVersion != want[i].ResourceVersion {
			t.Errorf("record %d = %+v, want %+v", i, got[i], want[i])
		}
		// MarshalIndent re-indents embedded RawMessage payloads, so
		// compare the compacted JSON, not the raw bytes.
		if compactJSON(t, got[i].Object) != string(want[i].Object) {
			t.Errorf("record %d object = %s, want %s", i, compactJSON(t, got[i].Object), want[i].Object)
		}
	}

	// The restored store keeps working: new writes continue the revision.
	rec, err := loaded.Create("/pods/default/d", pod("d", "img"))
	if err != nil {
		t.Fatalf("Create after load: %v", err)
	}
	if rec.ResourceVersion <= s.Revision() {
		t.Errorf("rv after restore = %d, want > %d", rec.ResourceVersion, s.Revision())
	}
}

func TestLoadMissingFileIsEmpty(t *testing.T) {
	dir := t.TempDir()
	s, err := Open(filepath.Join(dir, "nope.json"))
	if err != nil {
		t.Fatalf("Open missing: %v", err)
	}
	if s.Count() != 0 || s.Revision() != 0 {
		t.Errorf("store = (%d records, rv %d), want empty", s.Count(), s.Revision())
	}
}

func TestSaveOverwritesAtomically(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "snap.json")

	s := New()
	if _, err := s.Create("/pods/default/a", pod("a", "v1")); err != nil {
		t.Fatal(err)
	}
	if err := s.Save(path); err != nil {
		t.Fatal(err)
	}
	if _, err := s.Update("/pods/default/a", pod("a", "v2")); err != nil {
		t.Fatal(err)
	}
	// Saving over an existing snapshot must succeed and leave no temp files.
	if err := s.Save(path); err != nil {
		t.Fatalf("second Save: %v", err)
	}
	entries, err := os.ReadDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	if len(entries) != 1 || entries[0].Name() != "snap.json" {
		t.Fatalf("dir contents = %v, want only snap.json", entries)
	}
	s2, err := Open(path)
	if err != nil {
		t.Fatal(err)
	}
	got, _ := s2.Get("/pods/default/a")
	if compactJSON(t, got.Object) != string(pod("a", "v2")) {
		t.Errorf("object = %s, want v2", compactJSON(t, got.Object))
	}
}

func TestRestoreValidation(t *testing.T) {
	tests := []struct {
		name string
		snap Snapshot
	}{
		{"bad format", Snapshot{Format: "other/v9", Revision: 1}},
		{"empty key", Snapshot{Format: SnapshotFormat, Revision: 5, Records: []Record{{Key: ""}}}},
		{"dup key", Snapshot{Format: SnapshotFormat, Revision: 5, Records: []Record{
			{Key: "a", ResourceVersion: 1}, {Key: "a", ResourceVersion: 2}}}},
		{"revision below max", Snapshot{Format: SnapshotFormat, Revision: 1, Records: []Record{
			{Key: "a", ResourceVersion: 9}}}},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			s := New()
			if err := s.Restore(tt.snap); err == nil {
				t.Error("expected a validation error")
			}
			if s.Count() != 0 {
				t.Error("failed restore must not touch the store")
			}
		})
	}

	// A valid restore replaces the previous content.
	s := New()
	if _, err := s.Create("/pods/default/a", pod("a", "v1")); err != nil {
		t.Fatal(err)
	}
	if err := s.Restore(Snapshot{Format: SnapshotFormat, Revision: 7, Records: []Record{
		{Key: "/pods/default/b", ResourceVersion: 3, Object: pod("b", "img")},
	}}); err != nil {
		t.Fatalf("Restore: %v", err)
	}
	if s.Count() != 1 || s.Revision() != 7 {
		t.Fatalf("after restore: count=%d rev=%d", s.Count(), s.Revision())
	}
	if _, err := s.Get("/pods/default/a"); !errors.Is(err, ErrNotFound) {
		t.Error("old key should be gone after restore")
	}
}

func TestSaveIsDeterministic(t *testing.T) {
	dir := t.TempDir()
	s := New()
	for _, n := range []string{"c", "a", "b"} {
		if _, err := s.Create("/pods/default/"+n, pod(n, "img")); err != nil {
			t.Fatal(err)
		}
	}
	if err := s.Save(filepath.Join(dir, "one.json")); err != nil {
		t.Fatal(err)
	}
	if err := s.Save(filepath.Join(dir, "two.json")); err != nil {
		t.Fatal(err)
	}
	one, err := os.ReadFile(filepath.Join(dir, "one.json"))
	if err != nil {
		t.Fatal(err)
	}
	two, err := os.ReadFile(filepath.Join(dir, "two.json"))
	if err != nil {
		t.Fatal(err)
	}
	if string(one) != string(two) {
		t.Error("snapshots should be byte-identical")
	}
	// Records appear sorted by key.
	first := indexOf(string(one), `"/pods/default/a"`)
	second := indexOf(string(one), `"/pods/default/b"`)
	if first < 0 || second < 0 || first > second {
		t.Errorf("snapshot not sorted: a at %d, b at %d", first, second)
	}
}

func indexOf(haystack, needle string) int {
	for i := 0; i+len(needle) <= len(haystack); i++ {
		if haystack[i:i+len(needle)] == needle {
			return i
		}
	}
	return -1
}
