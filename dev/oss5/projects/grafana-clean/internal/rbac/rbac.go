// Package rbac implements a small role based access control evaluator built
// from colon separated scope strings, wildcard matching and explicit denials.
//
// A scope is "kind:attribute:identifier", for example "dashboards:uid:abc".
// The attribute slot carries the action for resource level permissions such as
// "datasources:read" and the attribute name for instance level scopes such as
// "dashboards:uid:abc". A wildcard in any segment matches everything at that
// level, so "datasources:*" covers every datasource permission.
//
// The model is an original design for this project, informed by the public
// "kind:attribute:identifier" scope concept documented in the analysis report
// and by no third-party source code.
package rbac

import (
	"errors"
	"fmt"
	"sort"
	"strings"
)

// Wildcard matches every value of the scope segment it appears in.
const Wildcard = "*"

// Action names an operation a subject may perform.
type Action string

// The actions used by this package. Callers may define their own.
const (
	ActionRead   Action = "read"
	ActionWrite  Action = "write"
	ActionDelete Action = "delete"
	ActionAdmin  Action = "admin"
)

// Scope is a parsed "kind:attribute:identifier" permission scope.
//
// An empty Attribute or Identifier means the scope stops at that level, for
// example "dashboards" has Kind "dashboards" and nothing else. A segment that
// is a wildcard makes every following segment a wildcard too, so "dashboards:*"
// parses to Kind "dashboards", Attribute "*" and Identifier "*".
type Scope struct {
	Kind       string
	Attribute  string
	Identifier string
}

// ParseScope parses a scope string.
//
// It accepts one, two or three segments and joins everything after the second
// colon into the Identifier, so "dashboards:uid:folder:child" keeps the
// identifier "folder:child". The single segment "*" is the full wildcard.
// Segments must not be empty.
func ParseScope(s string) (Scope, error) {
	if s == "" {
		return Scope{}, fmt.Errorf("%w: scope is empty", ErrInvalidScope)
	}
	if s == Wildcard {
		return Scope{Kind: Wildcard, Attribute: Wildcard, Identifier: Wildcard}, nil
	}
	parts := strings.Split(s, ":")
	for _, p := range parts {
		if strings.TrimSpace(p) == "" {
			return Scope{}, fmt.Errorf("%w: scope %q has an empty segment", ErrInvalidScope, s)
		}
	}
	if len(parts) == 1 {
		return Scope{Kind: parts[0]}, nil
	}
	if len(parts) == 2 {
		if parts[1] == Wildcard {
			return Scope{Kind: parts[0], Attribute: Wildcard, Identifier: Wildcard}, nil
		}
		return Scope{Kind: parts[0], Attribute: parts[1]}, nil
	}
	if parts[1] == Wildcard {
		return Scope{Kind: parts[0], Attribute: Wildcard, Identifier: Wildcard}, nil
	}
	if parts[2] == Wildcard {
		return Scope{Kind: parts[0], Attribute: parts[1], Identifier: Wildcard}, nil
	}
	return Scope{Kind: parts[0], Attribute: parts[1], Identifier: strings.Join(parts[2:], ":")}, nil
}

// MustParseScope is ParseScope for scopes known to be valid, and panics
// otherwise. It is meant for package level variables and tests.
func MustParseScope(s string) Scope {
	scope, err := ParseScope(s)
	if err != nil {
		panic(err)
	}
	return scope
}

// IsWildcard reports whether the scope matches everything.
func (s Scope) IsWildcard() bool {
	return s.Kind == Wildcard && s.Attribute == Wildcard && s.Identifier == Wildcard
}

// String renders the scope in canonical form.
func (s Scope) String() string {
	if s.Kind == Wildcard {
		return Wildcard
	}
	if s.Attribute == "" {
		return s.Kind
	}
	if s.Attribute == Wildcard {
		return s.Kind + ":" + Wildcard
	}
	if s.Identifier == "" {
		return s.Kind + ":" + s.Attribute
	}
	return s.Kind + ":" + s.Attribute + ":" + s.Identifier
}

// Covers reports whether s, a granted scope, is a superset of want, the scope a
// request needs.
//
// Every level of granted scope must match the requested level, either exactly or
// with a wildcard. A narrower grant never covers a wider request: granting
// "dashboards:read" does not allow "dashboards:write" and does not allow any
// identifier scoped request.
func (s Scope) Covers(want Scope) bool {
	if s.Kind != Wildcard && s.Kind != want.Kind {
		return false
	}
	if s.Attribute != Wildcard && s.Attribute != want.Attribute {
		return false
	}
	if s.Identifier != Wildcard && s.Identifier != want.Identifier {
		return false
	}
	return true
}

// Permission is the right to perform an Action on every instance a Scope covers.
// An empty Action means the permission carries no action and never matches.
type Permission struct {
	Action Action
	Scope  string
}

// NewPermission builds a permission from an action and a scope string.
func NewPermission(action Action, scope string) (Permission, error) {
	if action == "" {
		return Permission{}, fmt.Errorf("%w: action is empty", ErrInvalidAction)
	}
	if _, err := ParseScope(scope); err != nil {
		return Permission{}, err
	}
	return Permission{Action: action, Scope: scope}, nil
}

// ParsePermission parses a permission of the form "action:scope", for example
// "read:dashboards:*". The action is everything before the first colon.
func ParsePermission(s string) (Permission, error) {
	action, scope, found := strings.Cut(s, ":")
	if !found {
		return Permission{}, fmt.Errorf("%w: permission %q needs an action and a scope", ErrInvalidPermission, s)
	}
	return NewPermission(Action(action), scope)
}

// ScopeOf parses the scope of the permission.
func (p Permission) ScopeOf() (Scope, error) {
	return ParseScope(p.Scope)
}

// String renders the permission as "action:scope".
func (p Permission) String() string {
	return string(p.Action) + ":" + p.Scope
}

// Covers reports whether the permission grants action on want.
func (p Permission) Covers(action Action, want Scope) (bool, error) {
	if p.Action == "" || (p.Action != Wildcard && p.Action != action) {
		return false, nil
	}
	granted, err := p.ScopeOf()
	if err != nil {
		return false, err
	}
	return granted.Covers(want), nil
}

// Role is a self contained policy statement: a set of grants and a set of
// denials that remove permissions from that same role.
type Role struct {
	Name   string
	Grants []Permission
	Denies []Permission
}

// Validate reports whether the role is usable: it needs a name and every
// permission must parse.
func (r Role) Validate() error {
	if strings.TrimSpace(r.Name) == "" {
		return fmt.Errorf("%w: role name is empty", ErrInvalidRole)
	}
	if err := validatePermissions(r.Grants); err != nil {
		return err
	}
	return validatePermissions(r.Denies)
}

func validatePermissions(perms []Permission) error {
	for _, p := range perms {
		if _, err := ParsePermission(p.String()); err != nil {
			return err
		}
	}
	return nil
}

// Allows reports whether the role permits action on want.
//
// A denial wins over a grant of the same role. Denials, like grants, have to
// cover the requested scope: a denial of "dashboards:uid:x" only removes the
// permission on that instance, a denial of "dashboards:*" removes every
// dashboard permission of this role.
func (r Role) Allows(action Action, want Scope) (bool, error) {
	granted := false
	for _, p := range r.Grants {
		ok, err := p.Covers(action, want)
		if err != nil {
			return false, err
		}
		if ok {
			granted = true
			break
		}
	}
	if !granted {
		return false, nil
	}
	for _, p := range r.Denies {
		ok, err := p.Covers(action, want)
		if err != nil {
			return false, err
		}
		if ok {
			return false, nil
		}
	}
	return true, nil
}

// Sentinel errors returned by this package.
var (
	// ErrInvalidScope is returned for a scope string that cannot be parsed.
	ErrInvalidScope = errors.New("rbac: invalid scope")
	// ErrInvalidAction is returned for a missing action.
	ErrInvalidAction = errors.New("rbac: invalid action")
	// ErrInvalidPermission is returned for a permission slice that does not
	// hold an action and a scope.
	ErrInvalidPermission = errors.New("rbac: invalid permission")
	// ErrInvalidRole is returned for a role that is not usable.
	ErrInvalidRole = errors.New("rbac: invalid role")
	// ErrDuplicateRole is returned when a role name is registered twice.
	ErrDuplicateRole = errors.New("rbac: duplicate role")
	// ErrUnknownRole is returned when a role name is not registered.
	ErrUnknownRole = errors.New("rbac: unknown role")
)

// RBAC is the registry of the roles a deployment knows about.
type RBAC struct {
	roles map[string]Role
}

// NewRBAC builds a registry from roles. Roles must be valid and their names
// must be unique.
func NewRBAC(roles ...Role) (*RBAC, error) {
	r := &RBAC{roles: make(map[string]Role, len(roles))}
	for _, role := range roles {
		if err := r.Add(role); err != nil {
			return nil, err
		}
	}
	return r, nil
}

// Add registers a role. A role with a name that is already registered is
// rejected with ErrDuplicateRole.
func (r *RBAC) Add(role Role) error {
	if r == nil {
		return fmt.Errorf("%w: nil registry", ErrInvalidRole)
	}
	if err := role.Validate(); err != nil {
		return err
	}
	if _, exists := r.roles[role.Name]; exists {
		return fmt.Errorf("%w: %q", ErrDuplicateRole, role.Name)
	}
	r.roles[role.Name] = role
	return nil
}

// Len returns the number of registered roles.
func (r *RBAC) Len() int {
	if r == nil {
		return 0
	}
	return len(r.roles)
}

// Role returns a registered role by name.
func (r *RBAC) Role(name string) (Role, bool) {
	if r == nil {
		return Role{}, false
	}
	role, ok := r.roles[name]
	return role, ok
}

// Roles returns every registered role ordered by name.
func (r *RBAC) Roles() []Role {
	if r == nil {
		return nil
	}
	names := make([]string, 0, len(r.roles))
	for name := range r.roles {
		names = append(names, name)
	}
	sort.Strings(names)
	out := make([]Role, 0, len(names))
	for _, name := range names {
		out = append(out, r.roles[name])
	}
	return out
}

// Evaluator answers allow or deny questions for one subject, that is for the set
// of roles assigned to it. A nil Evaluator denies everything.
type Evaluator struct {
	rbac     *RBAC
	assigned map[string]bool
}

// NewEvaluator returns an evaluator with no assigned roles.
func NewEvaluator(rbac *RBAC) *Evaluator {
	return &Evaluator{rbac: rbac, assigned: make(map[string]bool)}
}

// Assign grants the given roles to the subject. An unknown role is rejected
// with ErrUnknownRole and no role from the same call is assigned.
func (e *Evaluator) Assign(roleNames ...string) error {
	if e == nil {
		return fmt.Errorf("%w: nil evaluator", ErrUnknownRole)
	}
	if e.rbac == nil {
		return fmt.Errorf("%w: nil registry", ErrUnknownRole)
	}
	for _, name := range roleNames {
		if _, ok := e.rbac.Role(name); !ok {
			return fmt.Errorf("%w: %q", ErrUnknownRole, name)
		}
	}
	for _, name := range roleNames {
		e.assigned[name] = true
	}
	return nil
}

// Revoke removes roles from the subject.
func (e *Evaluator) Revoke(roleNames ...string) {
	if e == nil {
		return
	}
	for _, name := range roleNames {
		delete(e.assigned, name)
	}
}

// Assignments returns the assigned role names in a stable order.
func (e *Evaluator) Assignments() []string {
	if e == nil {
		return nil
	}
	names := make([]string, 0, len(e.assigned))
	for name := range e.assigned {
		names = append(names, name)
	}
	sort.Strings(names)
	return names
}

// Allows reports whether the subject may perform action on the instances a
// scope covers, and why it cannot.
func (e *Evaluator) Allows(action Action, scope string) (bool, error) {
	want, err := ParseScope(scope)
	if err != nil {
		return false, err
	}
	return e.evaluate(action, want)
}

// Can reports whether the subject holds the permission described by a scope
// string such as "datasources:read" or "dashboards:*". The attribute slot of
// the scope carries the action, so Can is CanAction with the attribute as the
// action.
func (e *Evaluator) Can(scope string) bool {
	want, err := ParseScope(scope)
	if err != nil {
		return false
	}
	ok, err := e.evaluate(Action(want.Attribute), want)
	return err == nil && ok
}

// CanAction reports whether the subject may perform action on the instances a
// scope string covers, for example CanAction("write", "dashboards:uid:abc").
// It is Can for instance level checks and never reports errors: an unusable
// request simply denies.
func (e *Evaluator) CanAction(action Action, scope string) bool {
	want, err := ParseScope(scope)
	if err != nil {
		return false
	}
	ok, err := e.evaluate(action, want)
	return err == nil && ok
}

func (e *Evaluator) evaluate(action Action, want Scope) (bool, error) {
	if e == nil || e.rbac == nil {
		return false, nil
	}
	for _, name := range e.Assignments() {
		role, ok := e.rbac.Role(name)
		if !ok {
			continue
		}
		ok, err := role.Allows(action, want)
		if err != nil {
			return false, err
		}
		if ok {
			return true, nil
		}
	}
	return false, nil
}
