package rbac

import (
	"testing"
)

// newTestEvaluator builds a small policy world used by several tests:
//
//	namespace "default": role pod-reader (get/list/watch pods),
//	    role secret-editor (patch secrets named "blue"/"green"),
//	    binding alice-binding -> pod-reader for user alice
//	namespace "prod": same secret-editor role, no bindings
//	cluster: clusterrole node-reader, binding sa-binding ->
//	    group system:serviceaccounts:default
func newTestEvaluator() *Evaluator {
	store := NewMemoryStore()

	store.PutRole(Role{
		Name:      "pod-reader",
		Namespace: "default",
		Rules: []PolicyRule{{
			Verbs:     []string{"get", "list", "watch"},
			APIGroups: []string{""},
			Resources: []string{"pods"},
		}},
	})
	store.PutRole(Role{
		Name:      "secret-editor",
		Namespace: "default",
		Rules: []PolicyRule{{
			Verbs:         []string{"patch", "update"},
			APIGroups:     []string{""},
			Resources:     []string{"secrets"},
			ResourceNames: []string{"blue", "green"},
		}},
	})
	store.PutRole(Role{
		Name:      "secret-editor",
		Namespace: "prod",
		Rules: []PolicyRule{{
			Verbs:     []string{"*"},
			APIGroups: []string{"*"},
			Resources: []string{"*"},
		}},
	})
	store.PutRoleBinding(RoleBinding{
		Name:      "alice-binding",
		Namespace: "default",
		RoleName:  "pod-reader",
		Subjects:  []Subject{{Kind: SubjectKindUser, Name: "alice"}},
	})
	// Dangling on purpose: role "ghost" does not exist.
	store.PutRoleBinding(RoleBinding{
		Name:      "broken-binding",
		Namespace: "default",
		RoleName:  "ghost",
		Subjects:  []Subject{{Kind: SubjectKindUser, Name: "bob"}},
	})
	// Binding that grants the restricted secrets rule.
	store.PutRoleBinding(RoleBinding{
		Name:      "carol-secrets",
		Namespace: "default",
		RoleName:  "secret-editor",
		Subjects:  []Subject{{Kind: SubjectKindUser, Name: "carol"}},
	})
	store.PutClusterRole(ClusterRole{
		Name: "node-reader",
		Rules: []PolicyRule{{
			Verbs:     []string{"get", "list"},
			APIGroups: []string{""},
			Resources: []string{"nodes"},
		}},
	})
	store.PutClusterRoleBinding(ClusterRoleBinding{
		Name:            "sa-binding",
		ClusterRoleName: "node-reader",
		Subjects: []Subject{
			ServiceAccountSubject("default", "builder"),
			{Kind: SubjectKindGroup, Name: "system:serviceaccounts:default"},
		},
	})
	return NewEvaluator(store)
}

func TestAllowedTable(t *testing.T) {
	ev := newTestEvaluator()
	tests := []struct {
		name string
		attr Attributes
		want bool
	}{{
		name: "alice can get pods in default",
		attr: Attributes{User: "alice", Verb: "get", Resource: "pods", APIGroup: "", Namespace: "default"},
		want: true,
	}, {
		name: "alice cannot delete pods",
		attr: Attributes{User: "alice", Verb: "delete", Resource: "pods", APIGroup: "", Namespace: "default"},
		want: false,
	}, {
		name: "alice cannot get pods in prod (namespace boundary)",
		attr: Attributes{User: "alice", Verb: "get", Resource: "pods", APIGroup: "", Namespace: "prod"},
		want: false,
	}, {
		name: "alice cannot list with no namespace",
		attr: Attributes{User: "alice", Verb: "list", Resource: "pods", APIGroup: ""},
		want: false,
	}, {
		name: "alice cannot get nodes",
		attr: Attributes{User: "alice", Verb: "get", Resource: "nodes", APIGroup: ""},
		want: false,
	}, {
		name: "bob is denied by the dangling binding",
		attr: Attributes{User: "bob", Verb: "get", Resource: "pods", APIGroup: "", Namespace: "default"},
		want: false,
	}, {
		name: "carol can patch secret blue by name",
		attr: Attributes{User: "carol", Verb: "patch", Resource: "secrets", APIGroup: "", Namespace: "default", Name: "blue"},
		want: true,
	}, {
		name: "carol cannot patch secret red by name",
		attr: Attributes{User: "carol", Verb: "patch", Resource: "secrets", APIGroup: "", Namespace: "default", Name: "red"},
		want: false,
	}, {
		name: "carol cannot list secrets (name-restricted rule)",
		attr: Attributes{User: "carol", Verb: "list", Resource: "secrets", APIGroup: "", Namespace: "default"},
		want: false,
	}, {
		name: "carol cannot create secrets (verb not granted)",
		attr: Attributes{User: "carol", Verb: "create", Resource: "secrets", APIGroup: "", Namespace: "default", Name: "blue"},
		want: false,
	}, {
		name: "service account subject matches cluster binding",
		attr: Attributes{User: "system:serviceaccount:default:builder", Verb: "list", Resource: "nodes", APIGroup: ""},
		want: true,
	}, {
		name: "service account of another namespace denied",
		attr: Attributes{User: "system:serviceaccount:other:builder", Verb: "list", Resource: "nodes", APIGroup: ""},
		want: false,
	}, {
		name: "group subject matches cluster binding",
		attr: Attributes{User: "stranger", Groups: []string{"system:serviceaccounts:default"}, Verb: "get", Resource: "nodes"},
		want: true,
	}, {
		name: "unknown user denied everywhere",
		attr: Attributes{User: "mallory", Verb: "get", Resource: "pods", Namespace: "default"},
		want: false,
	}}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got := ev.Allowed(tt.attr); got != tt.want {
				t.Errorf("Allowed(%+v) = %v, want %v", tt.attr, got, tt.want)
			}
		})
	}
}

func TestWildcardRules(t *testing.T) {
	store := NewMemoryStore()
	store.PutRole(Role{
		Name:      "wildcard",
		Namespace: "default",
		Rules: []PolicyRule{{
			Verbs:     []string{"*"},
			APIGroups: []string{"*"},
			Resources: []string{"*"},
		}},
	})
	store.PutRoleBinding(RoleBinding{
		Name:      "wild-bind",
		Namespace: "default",
		RoleName:  "wildcard",
		Subjects:  []Subject{{Kind: SubjectKindUser, Name: "wilda"}},
	})
	ev := NewEvaluator(store)
	checks := []Attributes{
		{User: "wilda", Verb: "get", Resource: "pods", APIGroup: "", Namespace: "default"},
		{User: "wilda", Verb: "delete", Resource: "deployments", APIGroup: "apps", Namespace: "default", Name: "web"},
		{User: "wilda", Verb: "watch", Resource: "anything", APIGroup: "example.com", Namespace: "default"},
	}
	for _, attr := range checks {
		if !ev.Allowed(attr) {
			t.Errorf("wildcard rule should allow %+v", attr)
		}
	}
}

func TestCan(t *testing.T) {
	ev := newTestEvaluator()
	sub := Subject{Kind: SubjectKindUser, Name: "alice"}
	if !ev.Can(sub, "get", "pods", "default") {
		t.Error("Can should allow get pods for alice in default")
	}
	if ev.Can(sub, "get", "pods", "prod") {
		t.Error("Can should deny get pods for alice in prod")
	}
	if ev.Can(Subject{Kind: SubjectKindUser, Name: "bob"}, "get", "pods", "default") {
		t.Error("Can should deny bob (dangling binding)")
	}
}

func TestRulesForUnion(t *testing.T) {
	store := NewMemoryStore()
	store.PutRole(Role{Name: "r1", Namespace: "default", Rules: []PolicyRule{{Verbs: []string{"get"}, APIGroups: []string{""}, Resources: []string{"pods"}}}})
	store.PutRole(Role{Name: "r2", Namespace: "default", Rules: []PolicyRule{{Verbs: []string{"list"}, APIGroups: []string{""}, Resources: []string{"pods"}}}})
	store.PutClusterRole(ClusterRole{Name: "cr", Rules: []PolicyRule{{Verbs: []string{"watch"}, APIGroups: []string{""}, Resources: []string{"pods"}}}})
	store.PutRoleBinding(RoleBinding{Name: "b1", Namespace: "default", RoleName: "r1", Subjects: []Subject{{Kind: SubjectKindUser, Name: "u"}}})
	store.PutRoleBinding(RoleBinding{Name: "b2", Namespace: "default", RoleName: "r2", Subjects: []Subject{{Kind: SubjectKindUser, Name: "u"}}})
	store.PutClusterRoleBinding(ClusterRoleBinding{Name: "cb", ClusterRoleName: "cr", Subjects: []Subject{{Kind: SubjectKindUser, Name: "u"}}})
	ev := NewEvaluator(store)

	rules := ev.RulesFor(Subject{Kind: SubjectKindUser, Name: "u"}, "default")
	if len(rules) != 3 {
		t.Fatalf("RulesFor union: got %d rules, want 3", len(rules))
	}
	for _, verb := range []string{"get", "list", "watch"} {
		if !ev.Can(Subject{Kind: SubjectKindUser, Name: "u"}, verb, "pods", "default") {
			t.Errorf("union should grant verb %q", verb)
		}
	}
}

func TestParseServiceAccountUser(t *testing.T) {
	tests := []struct {
		user string
		ns   string
		name string
		ok   bool
	}{
		{user: "system:serviceaccount:kube-system:default", ns: "kube-system", name: "default", ok: true},
		{user: "alice", ok: false},
		{user: "system:serviceaccount:onlyns", ok: false},
		{user: "system::x:y", ok: false},
		{user: "system:serviceaccount:ns:", ok: false},
	}
	for _, tt := range tests {
		ns, name, ok := ParseServiceAccountUser(tt.user)
		if ok != tt.ok || ns != tt.ns || name != tt.name {
			t.Errorf("ParseServiceAccountUser(%q) = (%q,%q,%v), want (%q,%q,%v)",
				tt.user, ns, name, ok, tt.ns, tt.name, tt.ok)
		}
	}
}

// errStore is a Store with no policy at all, proving the evaluator's
// deny-by-default posture.
type errStore struct{}

func (errStore) Role(string, string) (Role, bool)          { return Role{}, false }
func (errStore) ClusterRole(string) (ClusterRole, bool)    { return ClusterRole{}, false }
func (errStore) RoleBindingsIn(string) []RoleBinding       { return nil }
func (errStore) ClusterRoleBindings() []ClusterRoleBinding { return nil }

func TestEmptyStoreDenies(t *testing.T) {
	ev := NewEvaluator(errStore{})
	attr := Attributes{User: "alice", Verb: "get", Resource: "pods", Namespace: "default"}
	if ev.Allowed(attr) {
		t.Error("empty store must deny every request")
	}
	if got := ev.RulesFor(Subject{Kind: SubjectKindUser, Name: "alice"}, "default"); got != nil {
		t.Errorf("RulesFor on empty store = %v, want nil", got)
	}
}
