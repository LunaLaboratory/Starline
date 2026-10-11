package admission

import (
	"context"
	"errors"
	"testing"
)

// recorder is a test plugin that appends its tag to a shared log so tests
// can assert execution order.
type recorder struct {
	tag string
	log *[]string
	ops []Operation // when non-nil, Handles is true only for these ops
	// fn overrides Admit; vfn overrides Validate.
	fn  func(a Attributes) (Attributes, error)
	vfn func(a Attributes) error
}

func (r recorder) Handles(op Operation) bool {
	if r.ops == nil {
		return true
	}
	for _, o := range r.ops {
		if o == op {
			return true
		}
	}
	return false
}

func (r recorder) Admit(a Attributes) (Attributes, error) {
	*r.log = append(*r.log, r.tag)
	if r.fn != nil {
		return r.fn(a)
	}
	return a, nil
}

func (r recorder) Validate(a Attributes) error {
	*r.log = append(*r.log, "v:"+r.tag)
	if r.vfn != nil {
		return r.vfn(a)
	}
	return nil
}

var (
	_ MutationInterface   = recorder{}
	_ ValidationInterface = recorder{}
)

func testAttrs() Attributes {
	return Attributes{
		Ctx:        context.Background(),
		Operation:  Create,
		APIGroup:   "apps",
		APIVersion: "v1",
		Kind:       "Deployment",
		Resource:   "deployments",
		Namespace:  "default",
		Name:       "web",
		User:       "alice",
		Object: map[string]any{
			"metadata": map[string]any{"name": "web"},
			"spec":     map[string]any{"replicas": float64(1)},
		},
	}
}

func TestMutationChainOrder(t *testing.T) {
	var log []string
	chain := MutationChain{Mutators: []MutationInterface{
		recorder{tag: "first", log: &log},
		recorder{tag: "second", log: &log},
		recorder{tag: "third", log: &log},
	}}
	if _, err := chain.Admit(testAttrs()); err != nil {
		t.Fatalf("Admit: %v", err)
	}
	want := []string{"first", "second", "third"}
	if len(log) != len(want) {
		t.Fatalf("mutators ran %v, want %v", log, want)
	}
	for i := range want {
		if log[i] != want[i] {
			t.Fatalf("mutators ran %v, want %v", log, want)
		}
	}
}

func TestMutationChainRejectsAndStops(t *testing.T) {
	var log []string
	chain := MutationChain{Mutators: []MutationInterface{
		recorder{tag: "ok", log: &log},
		recorder{tag: "deny", log: &log, fn: func(a Attributes) (Attributes, error) {
			return a, Deny("no way")
		}},
		recorder{tag: "never", log: &log},
	}}
	out, err := chain.Admit(testAttrs())
	if err == nil {
		t.Fatal("expected rejection")
	}
	if !IsDenied(err) {
		t.Errorf("error %v is not a denial", err)
	}
	if len(log) != 2 || log[0] != "ok" || log[1] != "deny" {
		t.Fatalf("chain log = %v, want [ok deny]", log)
	}
	// The returned attributes must be the original ones, not mutated.
	if len(out.Object) == 0 {
		t.Error("original attributes should be returned on rejection")
	}
}

func TestHandlesSkipsInapplicable(t *testing.T) {
	var log []string
	chain := MutationChain{Mutators: []MutationInterface{
		recorder{tag: "create-only", log: &log, ops: []Operation{Create}},
		recorder{tag: "update-only", log: &log, ops: []Operation{Update}},
	}}
	attrs := testAttrs()
	attrs.Operation = Update
	if _, err := chain.Admit(attrs); err != nil {
		t.Fatalf("Admit: %v", err)
	}
	if len(log) != 1 || log[0] != "update-only" {
		t.Fatalf("log = %v, want [update-only]", log)
	}
}

func TestDispatcherOrderMutationThenValidation(t *testing.T) {
	var log []string
	// The validator records the object it saw; the mutator tags it first.
	d := Dispatcher{
		Mutations: MutationChain{Mutators: []MutationInterface{
			recorder{tag: "mutate-a", log: &log, fn: func(a Attributes) (Attributes, error) {
				meta := a.Object["metadata"].(map[string]any)
				meta["labels"] = map[string]any{"injected": "true"}
				return a, nil
			}},
			recorder{tag: "mutate-b", log: &log},
		}},
		Validations: ValidationChain{Validators: []ValidationInterface{
			recorder{tag: "validate", log: &log, vfn: func(a Attributes) error {
				meta := a.Object["metadata"].(map[string]any)
				if _, ok := meta["labels"]; !ok {
					return errors.New("validator did not see the mutation")
				}
				return nil
			}},
		}},
	}
	out, err := d.Admit(testAttrs())
	if err != nil {
		t.Fatalf("Admit: %v", err)
	}
	if want := []string{"mutate-a", "mutate-b", "v:validate"}; !equalLog(log, want) {
		t.Fatalf("log = %v, want %v", log, want)
	}
	meta := out.Object["metadata"].(map[string]any)
	if _, ok := meta["labels"]; !ok {
		t.Error("returned object should carry the mutation")
	}
}

func TestDispatcherValidationRejection(t *testing.T) {
	var log []string
	d := Dispatcher{
		Mutations: MutationChain{Mutators: []MutationInterface{
			recorder{tag: "mutate", log: &log},
		}},
		Validations: ValidationChain{Validators: []ValidationInterface{
			recorder{tag: "v1", log: &log, vfn: func(Attributes) error {
				return Deny("invalid spec")
			}},
			recorder{tag: "v2", log: &log},
		}},
	}
	if _, err := d.Admit(testAttrs()); err == nil {
		t.Fatal("expected the request to be rejected by validation")
	}
	if want := []string{"mutate", "v:v1"}; !equalLog(log, want) {
		t.Fatalf("log = %v, want %v (v2 must not run)", log, want)
	}
}

func TestDispatcherNilContext(t *testing.T) {
	d := Dispatcher{}
	attrs := testAttrs()
	attrs.Ctx = nil
	if _, err := d.Admit(attrs); err != nil {
		t.Fatalf("Admit with nil ctx: %v", err)
	}
}

func equalLog(got, want []string) bool {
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
