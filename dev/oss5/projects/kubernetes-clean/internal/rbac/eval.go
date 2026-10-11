package rbac

import "strings"

// Store resolves roles and bindings. The evaluator holds no state of its
// own: callers inject whatever cache (map, informer, database) they prefer.
type Store interface {
	// Role returns the namespaced Role.
	Role(namespace, name string) (Role, bool)
	// ClusterRole returns the cluster-scoped ClusterRole.
	ClusterRole(name string) (ClusterRole, bool)
	// RoleBindingsIn returns every RoleBinding of one namespace.
	RoleBindingsIn(namespace string) []RoleBinding
	// ClusterRoleBindings returns every ClusterRoleBinding.
	ClusterRoleBindings() []ClusterRoleBinding
}

// Evaluator answers authorization questions from a Store.
type Evaluator struct {
	store Store
}

// NewEvaluator builds an Evaluator on top of store.
func NewEvaluator(store Store) *Evaluator {
	return &Evaluator{store: store}
}

// RulesFor returns the union of rules that apply to subject inside
// namespace. Dangling references (a binding whose role does not exist) are
// skipped silently, mirroring the "deny by default" posture of an API
// server with an incomplete policy set.
func (e *Evaluator) RulesFor(subject Subject, namespace string) []PolicyRule {
	var rules []PolicyRule
	for _, rb := range e.store.RoleBindingsIn(namespace) {
		if !subjectMatches(rb.Subjects, subject) {
			continue
		}
		role, ok := e.store.Role(rb.Namespace, rb.RoleName)
		if !ok {
			continue
		}
		rules = append(rules, role.Rules...)
	}
	for _, crb := range e.store.ClusterRoleBindings() {
		if !subjectMatches(crb.Subjects, subject) {
			continue
		}
		cr, ok := e.store.ClusterRole(crb.ClusterRoleName)
		if !ok {
			continue
		}
		rules = append(rules, cr.Rules...)
	}
	return rules
}

// Allowed reports whether the rules granted to the requesting identity
// permit attr. The request is denied unless at least one rule allows it.
func (e *Evaluator) Allowed(attr Attributes) bool {
	for _, subject := range subjectsFor(attr) {
		for _, rule := range e.RulesFor(subject, attr.Namespace) {
			if RuleAllows(rule, attr) {
				return true
			}
		}
	}
	return false
}

// Can is a convenience wrapper: does any rule granted to subject in
// namespace allow (verb, resource)?
func (e *Evaluator) Can(subject Subject, verb, resource, namespace string) bool {
	attr := Attributes{Verb: verb, Resource: resource, Namespace: namespace}
	if subject.Kind == SubjectKindUser {
		attr.User = subject.Name
	}
	for _, rule := range e.RulesFor(subject, namespace) {
		if RuleAllows(rule, attr) {
			return true
		}
	}
	return false
}

// subjectsFor expands request attributes into the list of binding subjects
// that may match: the user, each group, and - when the username has the
// system:serviceaccount:<ns>:<name> shape - the service account itself.
func subjectsFor(attr Attributes) []Subject {
	subjects := make([]Subject, 0, len(attr.Groups)+2)
	if attr.User != "" {
		subjects = append(subjects, Subject{Kind: SubjectKindUser, Name: attr.User})
	}
	for _, g := range attr.Groups {
		subjects = append(subjects, Subject{Kind: SubjectKindGroup, Name: g})
	}
	if ns, name, ok := ParseServiceAccountUser(attr.User); ok {
		subjects = append(subjects, Subject{
			Kind:      SubjectKindServiceAccount,
			Namespace: ns,
			Name:      name,
		})
	}
	return subjects
}

// ParseServiceAccountUser splits a "system:serviceaccount:<ns>:<name>"
// username. Service account names are DNS labels and cannot contain ":",
// so a 4-segment split is unambiguous. ok is false for other usernames.
func ParseServiceAccountUser(user string) (namespace, name string, ok bool) {
	parts := strings.Split(user, ":")
	if len(parts) != 4 || parts[0] != "system" || parts[1] != "serviceaccount" {
		return "", "", false
	}
	if parts[2] == "" || parts[3] == "" {
		return "", "", false
	}
	return parts[2], parts[3], true
}

// RuleAllows reports whether one rule permits attr.
func RuleAllows(rule PolicyRule, attr Attributes) bool {
	if !matchesAny(rule.Verbs, attr.Verb) {
		return false
	}
	if !matchesAny(rule.APIGroups, attr.APIGroup) {
		return false
	}
	if !matchesAny(rule.Resources, attr.Resource) {
		return false
	}
	if len(rule.ResourceNames) > 0 {
		if attr.Name == "" {
			// A name-restricted rule never authorizes collection
			// requests (list/watch), which carry no object name.
			return false
		}
		if !matchesAny(rule.ResourceNames, attr.Name) {
			return false
		}
	}
	return true
}

// subjectMatches reports whether subject is present in the list. Groups
// match by name only; service accounts must agree on namespace too.
func subjectMatches(subjects []Subject, want Subject) bool {
	for _, s := range subjects {
		if s.Kind != want.Kind || s.Name != want.Name {
			continue
		}
		if want.Kind == SubjectKindServiceAccount && s.Namespace != want.Namespace {
			continue
		}
		return true
	}
	return false
}

// matchesAny reports whether want appears in list, honoring Wildcard.
func matchesAny(list []string, want string) bool {
	for _, v := range list {
		if v == Wildcard || v == want {
			return true
		}
	}
	return false
}
