package wal

import (
	"os"
	"path/filepath"
	"testing"
)

// writeFileHelper writes a small WAL to a real file below dir.
func writeFileHelper(t *testing.T, path string, recs []rec) error {
	t.Helper()
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}
	f, err := os.Create(path)
	if err != nil {
		return err
	}
	defer f.Close()
	w := NewWriter(f)
	for _, r := range recs {
		if err := w.Log(r.rt, r.payload); err != nil {
			return err
		}
	}
	return w.Close()
}

func openHelper(t *testing.T, path string) *os.File {
	t.Helper()
	f, err := os.Open(path)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { f.Close() })
	return f
}
