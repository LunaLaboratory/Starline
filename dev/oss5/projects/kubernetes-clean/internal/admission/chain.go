package admission

import "fmt"

// MutationChain runs mutators in registration order. The first mutator to
// return an error aborts the chain and no later mutator runs.
type MutationChain struct {
	Mutators []MutationInterface
}

// Admit applies the mutators in order and returns the resulting object.
func (c MutationChain) Admit(a Attributes) (Attributes, error) {
	cur := withContext(a)
	for i, m := range c.Mutators {
		if m == nil || !m.Handles(cur.Operation) {
			continue
		}
		next, err := m.Admit(cur)
		if err != nil {
			// Rejection: the request stops here; the original
			// attributes are returned so callers never observe a
			// half-mutated object.
			return a, fmt.Errorf("mutating admission %d: %w", i, err)
		}
		if next.Object == nil && a.Object != nil {
			// Defensive: a plugin that silently dropped the object.
			next.Object = cur.Object
		}
		cur = next
	}
	return cur, nil
}

// ValidationChain runs validators in registration order. The first
// validator to return an error aborts the chain.
type ValidationChain struct {
	Validators []ValidationInterface
}

// Validate applies the validators in order.
func (c ValidationChain) Validate(a Attributes) error {
	cur := withContext(a)
	for i, v := range c.Validators {
		if v == nil || !v.Handles(cur.Operation) {
			continue
		}
		if err := v.Validate(cur); err != nil {
			return fmt.Errorf("validating admission %d: %w", i, err)
		}
	}
	return nil
}

// Dispatcher runs one full admission pass: mutations first, then
// validation of the mutated object. A rejection in either phase rejects
// the request as a whole.
type Dispatcher struct {
	Mutations   MutationChain
	Validations ValidationChain
}

// Admit runs the mutation chain followed by the validation chain. On
// success the returned Attributes carry the mutated object.
func (d Dispatcher) Admit(a Attributes) (Attributes, error) {
	mutated, err := d.Mutations.Admit(a)
	if err != nil {
		return a, err
	}
	if err := d.Validations.Validate(mutated); err != nil {
		return a, err
	}
	return mutated, nil
}
