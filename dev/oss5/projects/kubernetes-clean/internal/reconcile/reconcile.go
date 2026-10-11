// Package reconcile implements a minimal desired-state reconciler.
//
// The controller compares a desired object set against an observed object
// set and applies the difference: creations for keys that only exist in
// the desired set, updates for keys present in both, deletions for keys
// that only exist in the observed set. It is the same shape a Kubernetes
// controller loop has, reduced to one readable diff.
//
// Non-goals (deliberate): work queues, rate limiting, requeue-on-error,
// informers/caches, level-triggered re-sync timers. ReconcileOnce is a
// plain snapshot diff; Run is a thin polling loop around it. Retry policy
// is left to the caller's Applier.
package reconcile

import (
	"context"
	"fmt"
	"reflect"
	"sort"
	"time"
)

// Object is one unit of state. Spec is an opaque payload; only Key is
// interpreted by the reconciler.
type Object struct {
	Key  string
	Spec map[string]any
}

// Source lists the current state of one side of the world.
type Source interface {
	List() ([]Object, error)
}

// StaticSource is a Source backed by a slice. Useful for tests and
// examples.
type StaticSource struct {
	Objects   []Object
	Err       error
	ListCalls int
}

// List implements Source.
func (s *StaticSource) List() ([]Object, error) {
	s.ListCalls++
	if s.Err != nil {
		return nil, s.Err
	}
	out := make([]Object, len(s.Objects))
	copy(out, s.Objects)
	return out, nil
}

// Action names one kind of change in a plan.
type Action string

// Plan actions.
const (
	ActionCreate Action = "create"
	ActionUpdate Action = "update"
	ActionDelete Action = "delete"
)

// Change is one planned mutation.
type Change struct {
	Action   Action
	Key      string
	Desired  Object // zero for deletions
	Observed Object // zero for creations
}

// Plan is the ordered set of changes that would make observed match
// desired: creations, then updates, then deletions, each sorted by key.
type Plan struct {
	Changes []Change
}

// IsEmpty reports whether the plan has no changes.
func (p Plan) IsEmpty() bool { return len(p.Changes) == 0 }

// Actions returns the changes that carry one action, in plan order.
func (p Plan) Actions(a Action) []Change {
	var out []Change
	for _, c := range p.Changes {
		if c.Action == a {
			out = append(out, c)
		}
	}
	return out
}

// Diff computes the plan that turns observed into desired. Duplicate keys
// within one side collapse to the last occurrence. The result is
// deterministic: creates, then updates, then deletes, all sorted by key.
func Diff(desired, observed []Object) Plan {
	d := indexObjects(desired)
	o := indexObjects(observed)

	var creates, updates, deletes []Change
	for key, want := range d {
		have, ok := o[key]
		if !ok {
			creates = append(creates, Change{Action: ActionCreate, Key: key, Desired: want})
			continue
		}
		// Only update when the content actually differs: a reconciler
		// that rewrites identical objects forever is not a diff.
		if !reflect.DeepEqual(want.Spec, have.Spec) {
			updates = append(updates, Change{Action: ActionUpdate, Key: key, Desired: want, Observed: have})
		}
	}
	for key, have := range o {
		if _, ok := d[key]; !ok {
			deletes = append(deletes, Change{Action: ActionDelete, Key: key, Observed: have})
		}
	}
	sortChanges(creates)
	sortChanges(updates)
	sortChanges(deletes)

	plan := Plan{}
	plan.Changes = append(plan.Changes, creates...)
	plan.Changes = append(plan.Changes, updates...)
	plan.Changes = append(plan.Changes, deletes...)
	return plan
}

func indexObjects(objs []Object) map[string]Object {
	m := make(map[string]Object, len(objs))
	for _, o := range objs {
		m[o.Key] = o
	}
	return m
}

func sortChanges(cs []Change) {
	sort.Slice(cs, func(i, j int) bool { return cs[i].Key < cs[j].Key })
}

// Applier performs one planned change.
type Applier interface {
	Create(o Object) error
	Update(desired, observed Object) error
	Delete(o Object) error
}

// FuncApplier adapts three functions into an Applier.
type FuncApplier struct {
	CreateFn func(o Object) error
	UpdateFn func(desired, observed Object) error
	DeleteFn func(o Object) error
}

// Create implements Applier.
func (f FuncApplier) Create(o Object) error { return f.CreateFn(o) }

// Update implements Applier.
func (f FuncApplier) Update(desired, observed Object) error { return f.UpdateFn(desired, observed) }

// Delete implements Applier.
func (f FuncApplier) Delete(o Object) error { return f.DeleteFn(o) }

// Reconciler ties a desired source, an observed source and an applier
// together.
type Reconciler struct {
	Name     string
	Desired  Source
	Observed Source
	Applier  Applier
}

// Result summarizes one pass.
type Result struct {
	Plan    Plan
	Applied int
	// Errored changes are skipped; the first error stops the pass so a
	// half-applied plan cannot cascade.
	Err error
}

// ReconcileOnce lists both sides, computes the plan and applies it. On
// the first applier error it stops and returns the error together with
// the plan, so the caller can retry or requeue the remaining changes.
func (r *Reconciler) ReconcileOnce(ctx context.Context) (Result, error) {
	var res Result
	if err := ctx.Err(); err != nil {
		return res, err
	}
	desired, err := r.Desired.List()
	if err != nil {
		return res, fmt.Errorf("reconciler %s: list desired: %w", r.Name, err)
	}
	if err := ctx.Err(); err != nil {
		return res, err
	}
	observed, err := r.Observed.List()
	if err != nil {
		return res, fmt.Errorf("reconciler %s: list observed: %w", r.Name, err)
	}
	res.Plan = Diff(desired, observed)
	for _, c := range res.Plan.Changes {
		if err := ctx.Err(); err != nil {
			return res, err
		}
		if err := r.apply(c); err != nil {
			res.Err = fmt.Errorf("reconciler %s: %s %s: %w", r.Name, c.Action, c.Key, err)
			return res, res.Err
		}
		res.Applied++
	}
	return res, nil
}

func (r *Reconciler) apply(c Change) error {
	switch c.Action {
	case ActionCreate:
		return r.Applier.Create(c.Desired)
	case ActionUpdate:
		return r.Applier.Update(c.Desired, c.Observed)
	case ActionDelete:
		return r.Applier.Delete(c.Observed)
	}
	return fmt.Errorf("unknown action %q", c.Action)
}

// Run polls ReconcileOnce immediately and then every interval until ctx is
// canceled. It returns the last error that stopped a pass, or nil when
// the context ends. A nil interval defaults to one second.
func (r *Reconciler) Run(ctx context.Context, interval time.Duration) error {
	if interval <= 0 {
		interval = time.Second
	}
	if _, err := r.ReconcileOnce(ctx); err != nil {
		return err
	}
	ticker := time.NewTicker(interval)
	defer ticker.Stop()
	for {
		select {
		case <-ctx.Done():
			return nil
		case <-ticker.C:
			if _, err := r.ReconcileOnce(ctx); err != nil {
				return err
			}
		}
	}
}
