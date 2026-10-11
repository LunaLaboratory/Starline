package rbac

// MemoryStore is an in-memory Store. It is the reference implementation of
// the Store interface and is handy for tests, examples and small tools;
// production callers would back the same interface with an informer cache.
//
// The zero value is not usable; call NewMemoryStore.
type MemoryStore struct {
	roles           map[string]Role          // key: namespace + "/" + name
	clusterRoles    map[string]ClusterRole   // key: name
	roleBindings    map[string][]RoleBinding // key: namespace
	clusterBindings []ClusterRoleBinding
}

// NewMemoryStore returns an empty MemoryStore.
func NewMemoryStore() *MemoryStore {
	return &MemoryStore{
		roles:        map[string]Role{},
		clusterRoles: map[string]ClusterRole{},
		roleBindings: map[string][]RoleBinding{},
	}
}

// PutRole inserts or replaces a Role.
func (s *MemoryStore) PutRole(r Role) {
	s.roles[r.Namespace+"/"+r.Name] = r
}

// PutClusterRole inserts or replaces a ClusterRole.
func (s *MemoryStore) PutClusterRole(cr ClusterRole) {
	s.clusterRoles[cr.Name] = cr
}

// PutRoleBinding inserts or replaces a RoleBinding. The referenced Role
// must live in the same namespace (validated at decision time, not here).
func (s *MemoryStore) PutRoleBinding(rb RoleBinding) {
	s.roleBindings[rb.Namespace] = append(s.roleBindings[rb.Namespace], rb)
}

// PutClusterRoleBinding inserts or replaces a ClusterRoleBinding. An
// existing binding with the same name is replaced.
func (s *MemoryStore) PutClusterRoleBinding(crb ClusterRoleBinding) {
	for i := range s.clusterBindings {
		if s.clusterBindings[i].Name == crb.Name {
			s.clusterBindings[i] = crb
			return
		}
	}
	s.clusterBindings = append(s.clusterBindings, crb)
}

// Role implements Store.
func (s *MemoryStore) Role(namespace, name string) (Role, bool) {
	r, ok := s.roles[namespace+"/"+name]
	return r, ok
}

// ClusterRole implements Store.
func (s *MemoryStore) ClusterRole(name string) (ClusterRole, bool) {
	cr, ok := s.clusterRoles[name]
	return cr, ok
}

// RoleBindingsIn implements Store. Unknown namespaces have no bindings.
func (s *MemoryStore) RoleBindingsIn(namespace string) []RoleBinding {
	return s.roleBindings[namespace]
}

// ClusterRoleBindings implements Store.
func (s *MemoryStore) ClusterRoleBindings() []ClusterRoleBinding {
	return s.clusterBindings
}
