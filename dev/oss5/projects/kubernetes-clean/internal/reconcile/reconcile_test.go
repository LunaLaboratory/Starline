package reconcile

import (
	"context"
	"errors"
	"testing"
	"time"
)

func obj(key string, replicas int) Object {
	return Object{Key: key, Spec: map[string]any{"replicas": replicas}}
}

func changeKeys(cs []Change) []string {
	out := make([]string, len(cs))
	for i, c := range cs {
		out[i] = c.Key
	}
	return out
}

func TestDiffTable(t *testing.T) {
	tests := []struct {
		name        string
		desired     []Object
		observed    []Object
		wantCreates []string
		wantUpdates []string
		wantDeletes []string
	}{
		{
			name:     "empty world",
			desired:  nil,
			observed: nil,
		},
		{
			name:        "all creates",
			desired:     []Object{obj("a", 1), obj("b", 1)},
			observed:    nil,
			wantCreates: []string{"a", "b"},
		},
		{
			name:        "all deletes",
			desired:     nil,
			observed:    []Object{obj("a", 1), obj("c", 1)},
			wantDeletes: []string{"a", "c"},
		},
		{
			name:        "mixed",
			desired:     []Object{obj("keep", 2), obj("new", 1), obj("gone-other", 1)},
			observed:    []Object{obj("keep", 1), obj("stale", 1), obj("another", 1)},
			wantCreates: []string{"gone-other", "new"},
			wantUpdates: []string{"keep"},
			wantDeletes: []string{"another", "stale"},
		},
		{
			name:        "identical specs need no changes",
			desired:     []Object{obj("a", 1), obj("b", 2)},
			observed:    []Object{obj("a", 1), obj("b", 2)},
		},
		{
			name:        "different specs update",
			desired:     []Object{obj("a", 5)},
			observed:    []Object{obj("a", 1)},
			wantUpdates: []string{"a"},
		},
		{
			name:        "duplicate keys collapse to the last",
			desired:     []Object{obj("a", 1), obj("a", 2)},
			observed:    []Object{obj("b", 1), obj("b", 9)},
			wantCreates: []string{"a"},
			wantDeletes: []string{"b"},
		},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			plan := Diff(tt.desired, tt.observed)
			if got := changeKeys(plan.Actions(ActionCreate)); !equalStrings(got, tt.wantCreates) {
				t.Errorf("creates = %v, want %v", got, tt.wantCreates)
			}
			if got := changeKeys(plan.Actions(ActionUpdate)); !equalStrings(got, tt.wantUpdates) {
				t.Errorf("updates = %v, want %v", got, tt.wantUpdates)
			}
			if got := changeKeys(plan.Actions(ActionDelete)); !equalStrings(got, tt.wantDeletes) {
				t.Errorf("deletes = %v, want %v", got, tt.wantDeletes)
			}
			// Ordering within the plan: creates, updates, deletes.
			var order []Action
			for _, c := range plan.Changes {
				order = append(order, c.Action)
			}
			for i := 1; i < len(order); i++ {
				if actionRank(order[i-1]) > actionRank(order[i]) {
					t.Fatalf("plan ordering wrong: %v", order)
				}
			}
		})
	}
}

func actionRank(a Action) int {
	switch a {
	case ActionCreate:
		return 0
	case ActionUpdate:
		return 1
	default:
		return 2
	}
}

func TestDiffChangePayloads(t *testing.T) {
	plan := Diff([]Object{obj("a", 5), obj("b", 5)}, []Object{obj("b", 1)})
	upd := plan.Actions(ActionUpdate)
	if len(upd) != 1 {
		t.Fatalf("updates = %d, want 1", len(upd))
	}
	if upd[0].Key != "b" {
		t.Fatalf("update key = %q", upd[0].Key)
	}
	if upd[0].Desired.Spec["replicas"] != 5 || upd[0].Observed.Spec["replicas"] != 1 {
		t.Errorf("update payload wrong: %+v", upd[0])
	}
	del := plan.Actions(ActionDelete)
	cre := plan.Actions(ActionCreate)
	if len(del) != 0 {
		t.Errorf("deletes = %v, want none", del)
	}
	if len(cre) != 1 || cre[0].Key != "a" {
		t.Errorf("creates = %v, want [a]", cre)
	}
	// Deleted changes carry the observed object, not the desired one.
	plan2 := Diff(nil, []Object{obj("z", 9)})
	if len(plan2.Changes) != 1 || plan2.Changes[0].Observed.Spec["replicas"] != 9 {
		t.Errorf("delete payload = %+v", plan2.Changes)
	}
}

func TestReconcileOnceApplies(t *testing.T) {
	var created, updated, deleted []string
	r := &Reconciler{
		Name:     "test",
		Desired:  &StaticSource{Objects: []Object{obj("keep", 2), obj("new", 1)}},
		Observed: &StaticSource{Objects: []Object{obj("keep", 1), obj("old", 1)}},
		Applier: FuncApplier{
			CreateFn: func(o Object) error { created = append(created, o.Key); return nil },
			UpdateFn: func(d, o Object) error {
				updated = append(updated, d.Key)
				if d.Spec["replicas"] == o.Spec["replicas"] {
					t.Errorf("update %s: observed == desired", d.Key)
				}
				return nil
			},
			DeleteFn: func(o Object) error { deleted = append(deleted, o.Key); return nil },
		},
	}
	res, err := r.ReconcileOnce(context.Background())
	if err != nil {
		t.Fatalf("ReconcileOnce: %v", err)
	}
	if res.Applied != 3 {
		t.Errorf("applied = %d, want 3", res.Applied)
	}
	if !equalStrings(created, []string{"new"}) {
		t.Errorf("created = %v", created)
	}
	if !equalStrings(updated, []string{"keep"}) {
		t.Errorf("updated = %v", updated)
	}
	if !equalStrings(deleted, []string{"old"}) {
		t.Errorf("deleted = %v", deleted)
	}
}

func TestReconcileOnceStopsOnError(t *testing.T) {
	boom := errors.New("boom")
	var created []string
	r := &Reconciler{
		Name:     "failing",
		Desired:  &StaticSource{Objects: []Object{obj("a", 1), obj("b", 1)}},
		Observed: &StaticSource{},
		Applier: FuncApplier{
			CreateFn: func(o Object) error {
				created = append(created, o.Key)
				if o.Key == "a" {
					return boom
				}
				return nil
			},
			UpdateFn: func(d, o Object) error { return nil },
			DeleteFn: func(o Object) error { return nil },
		},
	}
	res, err := r.ReconcileOnce(context.Background())
	if err == nil || !errors.Is(err, boom) {
		t.Fatalf("err = %v, want boom", err)
	}
	if res.Err == nil {
		t.Error("Result.Err should be set")
	}
	if !equalStrings(created, []string{"a"}) {
		t.Errorf("created = %v, want only [a] (pass must stop)", created)
	}
	if res.Applied != 0 {
		t.Errorf("applied = %d, want 0", res.Applied)
	}
}

func TestReconcileOnceSourceErrors(t *testing.T) {
	boom := errors.New("list failed")
	r := &Reconciler{
		Name:     "broken",
		Desired:  &StaticSource{Err: boom},
		Observed: &StaticSource{},
		Applier:  FuncApplier{},
	}
	if _, err := r.ReconcileOnce(context.Background()); !errors.Is(err, boom) {
		t.Errorf("desired error: %v, want boom", err)
	}
	r = &Reconciler{
		Name:     "broken",
		Desired:  &StaticSource{},
		Observed: &StaticSource{Err: boom},
		Applier:  FuncApplier{},
	}
	if _, err := r.ReconcileOnce(context.Background()); !errors.Is(err, boom) {
		t.Errorf("observed error: %v, want boom", err)
	}
}

func TestReconcileOnceCanceledContext(t *testing.T) {
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	r := &Reconciler{
		Name:     "canceled",
		Desired:  &StaticSource{Objects: []Object{obj("a", 1)}},
		Observed: &StaticSource{},
		Applier:  FuncApplier{},
	}
	if _, err := r.ReconcileOnce(ctx); !errors.Is(err, context.Canceled) {
		t.Errorf("err = %v, want context.Canceled", err)
	}
}

func TestRunPollsUntilCancel(t *testing.T) {
	desired := &StaticSource{Objects: []Object{obj("a", 1), obj("b", 2)}}
	observed := &StaticSource{Objects: []Object{obj("a", 1)}}
	r := &Reconciler{
		Name:     "looper",
		Desired:  desired,
		Observed: observed,
		Applier: FuncApplier{
			CreateFn: func(o Object) error {
				observed.Objects = append(observed.Objects, o)
				return nil
			},
			UpdateFn: func(d, o Object) error { return nil },
			DeleteFn: func(o Object) error { return nil },
		},
	}
	ctx, cancel := context.WithCancel(context.Background())
	go func() {
		// Cancel after the first pass has had time to settle the world.
		time.Sleep(150 * time.Millisecond)
		cancel()
	}()
	if err := r.Run(ctx, 5*time.Millisecond); err != nil {
		t.Fatalf("Run: %v", err)
	}
	if desired.ListCalls < 2 {
		t.Errorf("ListCalls = %d, want >= 2 (immediate pass plus ticks)", desired.ListCalls)
	}
	// The world has converged: b was created, so only one create remains
	// pending after convergence.
	plan := Diff(desired.Objects, observed.Objects)
	if len(plan.Actions(ActionCreate)) != 0 {
		t.Errorf("converged world still wants creates: %v", plan.Actions(ActionCreate))
	}
	if len(plan.Actions(ActionUpdate)) != 0 {
		t.Errorf("converged world still wants updates: %v", plan.Actions(ActionUpdate))
	}
}

func TestRunReturnsApplyError(t *testing.T) {
	boom := errors.New("cannot create")
	r := &Reconciler{
		Name:     "fails-fast",
		Desired:  &StaticSource{Objects: []Object{obj("a", 1)}},
		Observed: &StaticSource{},
		Applier: FuncApplier{
			CreateFn: func(Object) error { return boom },
		},
	}
	if err := r.Run(context.Background(), time.Millisecond); !errors.Is(err, boom) {
		t.Errorf("Run = %v, want boom", err)
	}
}

func TestEmptyPlanIsEmpty(t *testing.T) {
	if p := Diff([]Object{obj("a", 1)}, []Object{obj("a", 2)}); p.IsEmpty() {
		t.Error("key-equal sets still produce an update change")
	}
	p := Diff(nil, nil)
	if !p.IsEmpty() {
		t.Errorf("empty diff should be empty: %+v", p)
	}
	if len(p.Changes) != 0 {
		t.Errorf("Changes = %v, want none", p.Changes)
	}
}

func equalStrings(got, want []string) bool {
	if len(got) != len(want) {
		return false
	}
	for i := range got {
		if got[i] != want[i] {
			return false
		}
	}
	return true
}
