package registry

import (
	"encoding/json"
	"errors"
	"testing"
)

func pod(key string, image string) Object {
	return Object(`{"apiVersion":"v1","kind":"Pod","metadata":{"name":` +
		jsonString(key) + `},"spec":{"image":` + jsonString(image) + `}}`)
}

func jsonString(s string) string {
	b, _ := json.Marshal(s)
	return string(b)
}

func mustCreate(t *testing.T, s *Store, key string, obj Object) Record {
	t.Helper()
	rec, err := s.Create(key, obj)
	if err != nil {
		t.Fatalf("Create(%s): %v", key, err)
	}
	return rec
}

func TestCreateGetUpdateDelete(t *testing.T) {
	s := New()
	if s.Revision() != 0 {
		t.Fatalf("fresh revision = %d, want 0", s.Revision())
	}
	rec := mustCreate(t, s, "/pods/default/nginx", pod("nginx", "nginx:1.27"))
	if rec.ResourceVersion != 1 {
		t.Errorf("rv = %d, want 1", rec.ResourceVersion)
	}
	if s.Revision() != 1 {
		t.Errorf("store revision = %d, want 1", s.Revision())
	}

	if _, err := s.Get("/pods/default/nginx"); err != nil {
		t.Errorf("Get: %v", err)
	}
	if _, err := s.Get("/pods/default/missing"); !errors.Is(err, ErrNotFound) {
		t.Errorf("Get missing = %v, want ErrNotFound", err)
	}

	// Duplicate create fails with AlreadyExists.
	if _, err := s.Create("/pods/default/nginx", pod("nginx", "other")); !errors.Is(err, ErrAlreadyExists) {
		t.Errorf("dup Create = %v, want ErrAlreadyExists", err)
	}

	// Create with resourceVersion set in the payload is rejected.
	_, err := s.Create("/pods/default/rv", Object(`{"resourceVersion":"7"}`))
	if !errors.Is(err, ErrResourceVersionSet) {
		t.Errorf("Create with rv = %v, want ErrResourceVersionSet", err)
	}
	// An empty resourceVersion is accepted (common in fresh payloads).
	if _, err := s.Create("/pods/default/rv", Object(`{"resourceVersion":""}`)); err != nil {
		t.Errorf("Create with empty rv: %v", err)
	}

	upd, err := s.Update("/pods/default/nginx", pod("nginx", "nginx:1.28"))
	if err != nil {
		t.Fatalf("Update: %v", err)
	}
	if upd.ResourceVersion <= rec.ResourceVersion {
		t.Errorf("update rv %d must exceed %d", upd.ResourceVersion, rec.ResourceVersion)
	}
	if _, err := s.Update("/pods/default/missing", pod("x", "y")); !errors.Is(err, ErrNotFound) {
		t.Errorf("Update missing = %v, want ErrNotFound", err)
	}

	if err := s.Delete("/pods/default/nginx"); err != nil {
		t.Fatalf("Delete: %v", err)
	}
	if err := s.Delete("/pods/default/nginx"); !errors.Is(err, ErrNotFound) {
		t.Errorf("double Delete = %v, want ErrNotFound", err)
	}
	if !s.Exists("/pods/default/rv") || s.Exists("/pods/default/nginx") {
		t.Error("Exists is wrong after delete")
	}
}

func TestListPrefix(t *testing.T) {
	s := New()
	ns := []string{"default", "prod", "prod"}
	names := []string{"a", "a", "b"}
	for i := range ns {
		mustCreate(t, s, "/pods/"+ns[i]+"/"+names[i], pod(names[i], "img"))
	}
	mustCreate(t, s, "/nodes/node1", pod("node1", "img"))

	all := s.List("")
	if len(all) != 4 {
		t.Errorf("List() = %d records, want 4", len(all))
	}
	prod := s.List("/pods/prod")
	if len(prod) != 2 {
		t.Fatalf("List(/pods/prod) = %d, want 2", len(prod))
	}
	// Results are sorted by key.
	if prod[0].Key != "/pods/prod/a" || prod[1].Key != "/pods/prod/b" {
		t.Errorf("List order wrong: %s, %s", prod[0].Key, prod[1].Key)
	}
	if got := s.List("/nope"); len(got) != 0 {
		t.Errorf("List(/nope) = %d, want 0", len(got))
	}
	if s.Count() != 4 {
		t.Errorf("Count = %d, want 4", s.Count())
	}
	// A prefix that is not a path boundary still matches (string prefix).
	if got := s.List("/pods/"); len(got) != 3 {
		t.Errorf("List(/pods/) = %d, want 3", len(got))
	}
}

func TestGuaranteedUpdateConflict(t *testing.T) {
	s := New()
	rec := mustCreate(t, s, "/pods/default/nginx", pod("nginx", "nginx:1"))

	// Wrong (stale) resource version: conflict, nothing written.
	_, err := s.GuaranteedUpdate("/pods/default/nginx", rec.ResourceVersion+5, func(cur Object) (Object, error) {
		t.Error("mutate must not run on conflict")
		return cur, nil
	})
	if !errors.Is(err, ErrConflict) {
		t.Fatalf("stale update = %v, want ErrConflict", err)
	}

	// Mutate error: nothing written, no revision bump.
	rvBefore := s.Revision()
	_, err = s.GuaranteedUpdate("/pods/default/nginx", rec.ResourceVersion, func(cur Object) (Object, error) {
		return nil, errors.New("boom")
	})
	if err == nil || err.Error() != "boom" {
		t.Fatalf("mutate error = %v, want boom", err)
	}
	if s.Revision() != rvBefore {
		t.Error("failed mutate must not bump the revision")
	}

	// Correct version: mutation lands and carries the new rv.
	out, err := s.GuaranteedUpdate("/pods/default/nginx", rec.ResourceVersion, func(cur Object) (Object, error) {
		return pod("nginx", "nginx:2"), nil
	})
	if err != nil {
		t.Fatalf("GuaranteedUpdate: %v", err)
	}
	if out.ResourceVersion <= rec.ResourceVersion {
		t.Errorf("new rv %d must exceed %d", out.ResourceVersion, rec.ResourceVersion)
	}
	got, _ := s.Get("/pods/default/nginx")
	if got.ResourceVersion != out.ResourceVersion {
		t.Errorf("stored rv %d != returned %d", got.ResourceVersion, out.ResourceVersion)
	}

	// Replaying the same request now conflicts (someone else moved on).
	if _, err := s.GuaranteedUpdate("/pods/default/nginx", rec.ResourceVersion, func(cur Object) (Object, error) {
		return cur, nil
	}); !errors.Is(err, ErrConflict) {
		t.Error("replayed stale update must conflict")
	}

	// GuaranteedUpdate on a missing key is NotFound.
	if _, err := s.GuaranteedUpdate("/pods/default/ghost", 1, func(cur Object) (Object, error) {
		return cur, nil
	}); !errors.Is(err, ErrNotFound) {
		t.Errorf("missing key = %v, want ErrNotFound", err)
	}
}

func TestGuaranteedDelete(t *testing.T) {
	s := New()
	rec := mustCreate(t, s, "/pods/default/nginx", pod("nginx", "img"))
	if err := s.GuaranteedDelete("/pods/default/nginx", rec.ResourceVersion+1); !errors.Is(err, ErrConflict) {
		t.Errorf("stale delete = %v, want ErrConflict", err)
	}
	if err := s.GuaranteedDelete("/pods/default/nginx", rec.ResourceVersion); err != nil {
		t.Fatalf("GuaranteedDelete: %v", err)
	}
	if s.Exists("/pods/default/nginx") {
		t.Error("key should be gone")
	}
	if err := s.GuaranteedDelete("/pods/default/nginx", rec.ResourceVersion); !errors.Is(err, ErrNotFound) {
		t.Errorf("second delete = %v, want ErrNotFound", err)
	}
}

func TestConcurrentGuaranteedUpdateSingleWinner(t *testing.T) {
	s := New()
	rec := mustCreate(t, s, "/pods/default/nginx", pod("nginx", "v0"))

	const n = 16
	errs := make(chan error, n)
	oks := make(chan uint64, n)
	for i := 0; i < n; i++ {
		go func(i int) {
			out, err := s.GuaranteedUpdate("/pods/default/nginx", rec.ResourceVersion, func(cur Object) (Object, error) {
				return pod("nginx", "v"+jsonString(string(rune('a'+i)))), nil
			})
			if err != nil {
				errs <- err
				return
			}
			oks <- out.ResourceVersion
		}(i)
	}
	var conflicts, wins int
	for i := 0; i < n; i++ {
		select {
		case err := <-errs:
			if !errors.Is(err, ErrConflict) {
				t.Errorf("unexpected error: %v", err)
			}
			conflicts++
		case <-oks:
			wins++
		}
	}
	if wins != 1 || conflicts != n-1 {
		t.Fatalf("wins=%d conflicts=%d, want 1 and %d", wins, conflicts, n-1)
	}
	got, _ := s.Get("/pods/default/nginx")
	if got.ResourceVersion != rec.ResourceVersion+1 {
		t.Errorf("rv = %d, want %d", got.ResourceVersion, rec.ResourceVersion+1)
	}
}
