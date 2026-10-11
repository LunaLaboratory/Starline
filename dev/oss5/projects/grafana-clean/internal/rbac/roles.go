package rbac

// Viewer returns a read only role over the core resources.
func Viewer() Role {
	return Role{
		Name: "viewer",
		Grants: []Permission{
			{Action: ActionRead, Scope: "datasources:*"},
			{Action: ActionRead, Scope: "dashboards:*"},
			{Action: ActionRead, Scope: "folders:*"},
		},
	}
}

// Editor returns a read and write role. It may not delete anything.
func Editor() Role {
	role := Viewer()
	role.Name = "editor"
	role.Grants = append(role.Grants,
		Permission{Action: ActionWrite, Scope: "datasources:*"},
		Permission{Action: ActionWrite, Scope: "dashboards:*"},
		Permission{Action: ActionWrite, Scope: "folders:*"},
	)
	role.Denies = []Permission{
		{Action: ActionDelete, Scope: "datasources:*"},
	}
	return role
}

// Admin returns a role that may do everything.
func Admin() Role {
	return Role{
		Name:   "admin",
		Grants: []Permission{{Action: Wildcard, Scope: Wildcard}},
	}
}

// StandardRoleNames lists the names returned by DefaultRoles.
var StandardRoleNames = []string{"admin", "editor", "viewer"}

// DefaultRoles returns admin, editor and viewer in name order.
func DefaultRoles() []Role {
	return []Role{Admin(), Editor(), Viewer()}
}
