// Package rbac implements a minimal Role-Based Access Control evaluator.
//
// The data model and matching rules follow the public Kubernetes RBAC API
// (kubernetes.io/docs/reference/access-authn-authz/rbac). This package is a
// clean-room implementation: it imports no k8s.io/* packages and contains
// no upstream Kubernetes code.
//
// Scope:
//   - Role / ClusterRole with PolicyRule (verbs x apiGroups x resources x
//     resourceNames)
//   - RoleBinding / ClusterRoleBinding with subject references
//   - Wildcard "*" matching in every rule dimension
//   - User / Group / ServiceAccount subject matching
//   - Namespace scoping: a RoleBinding only grants the Roles of its own
//     namespace; a ClusterRoleBinding grants its ClusterRole everywhere
//
// Non-goals: rule aggregation, escalation prevention, informer caches
// (the Store interface is injected by the caller), subresource notation.
package rbac

// Wildcard matches any value in its dimension (verb, resource, apiGroup or
// resourceName).
const Wildcard = "*"

// Subject kinds.
const (
	SubjectKindUser = "User"
	// SubjectKindGroup is "Group".
	SubjectKindGroup = "Group"
	// SubjectKindServiceAccount is "ServiceAccount".
	SubjectKindServiceAccount = "ServiceAccount"
)

// Subject identifies a requester inside a binding: a user, a group, or a
// service account.
type Subject struct {
	// Kind is one of SubjectKindUser, SubjectKindGroup or
	// SubjectKindServiceAccount.
	Kind string
	// Name is the user name, the group name, or the service account name.
	Name string
	// Namespace is the service account's namespace. It is ignored for
	// User and Group subjects.
	Namespace string
}

// ServiceAccountSubject builds a ServiceAccount subject.
func ServiceAccountSubject(namespace, name string) Subject {
	return Subject{Kind: SubjectKindServiceAccount, Namespace: namespace, Name: name}
}

// PolicyRule is one allow rule: the cross product of verbs, apiGroups and
// resources, optionally restricted to the listed resourceNames.
type PolicyRule struct {
	Verbs     []string
	APIGroups []string
	Resources []string
	// ResourceNames restricts the rule to the listed object names. An
	// empty list means "every name", including list/watch requests that
	// carry no name at all.
	ResourceNames []string
}

// Role is a namespaced set of PolicyRules.
type Role struct {
	Name      string
	Namespace string
	Rules     []PolicyRule
}

// ClusterRole is a cluster-scoped set of PolicyRules.
type ClusterRole struct {
	Name  string
	Rules []PolicyRule
}

// RoleBinding grants the rules of a Role in the same namespace to its
// subjects.
type RoleBinding struct {
	Name      string
	Namespace string
	// RoleName references a Role in the same namespace.
	RoleName string
	Subjects []Subject
}

// ClusterRoleBinding grants the rules of a ClusterRole cluster-wide to its
// subjects.
type ClusterRoleBinding struct {
	Name string
	// ClusterRoleName references a ClusterRole.
	ClusterRoleName string
	Subjects        []Subject
}

// Attributes is one authorization request.
type Attributes struct {
	// User is the authenticated username, e.g. "alice" or
	// "system:serviceaccount:default:builder".
	User string
	// Groups are the authenticated group names.
	Groups []string
	Verb   string
	// APIGroup is "" for the core group, "apps" for apps/v1, and so on.
	APIGroup  string
	Resource  string
	Namespace string // "" for cluster-scoped requests
	Name      string // object name; "" for collection requests
}
