package rbac

import (
	"errors"
	"testing"
)

func newTestRBAC(t *testing.T) *RBAC {
	t.Helper()
	registry, err := NewRBAC(
		Admin(),
		Editor(),
		Viewer(),
		Role{
			Name:   "cleaner",
			Grants: []Permission{{Action: ActionDelete, Scope: "datasources:*"}},
		},
		Role{
			Name:   "secret",
			Grants: []Permission{{Action: ActionRead, Scope: "dashboards:*"}},
			Denies: []Permission{{Action: ActionRead, Scope: "dashboards:uid:private"}},
		},
	)
	if err != nil {
		t.Fatalf("NewRBAC: %v", err)
	}
	return registry
}

func TestEvaluatorCanTable(t *testing.T) {
	registry := newTestRBAC(t)
	tests := []struct {
		name      string
		roles     []string
		scope     string
		action    Action
		want      bool
		assignErr bool
	}{
		{name: "admin sees everything", roles: []string{"admin"}, scope: "datasources:read", want: true},
		{name: "admin on an instance scope", roles: []string{"admin"}, scope: "dashboards:uid:9", want: true},
		{name: "admin on a resource level scope", roles: []string{"admin"}, scope: "folders:write", want: true},
		{name: "editor reads", roles: []string{"editor"}, scope: "datasources:read", want: true},
		{name: "editor writes", roles: []string{"editor"}, scope: "dashboards:write", want: true},
		{name: "editor cannot delete datasources", roles: []string{"editor"}, scope: "datasources:delete", want: false},
		{name: "editor cannot delete dashboards", roles: []string{"editor"}, scope: "dashboards:delete", want: false},
		{name: "viewer reads", roles: []string{"viewer"}, scope: "folders:read", want: true},
		{name: "viewer cannot write", roles: []string{"viewer"}, scope: "folders:write", want: false},
		{name: "viewer cannot read other kinds", roles: []string{"viewer"}, scope: "teams:read", want: false},
		{name: "no roles denies", roles: nil, scope: "datasources:read", want: false},
		{name: "unknown role on an admin scope", roles: []string{"ghost"}, scope: "datasources:read", want: false, assignErr: true},
		{name: "cleaner deletes", roles: []string{"cleaner"}, scope: "datasources:delete", want: true},
		{name: "cleaner cannot read", roles: []string{"cleaner"}, scope: "datasources:read", want: false},
		{name: "combined roles", roles: []string{"viewer", "cleaner"}, scope: "datasources:read", want: true},
		{name: "combined roles delete", roles: []string{"viewer", "cleaner"}, scope: "datasources:delete", want: true},
		{name: "deny hides one instance", roles: []string{"secret"}, action: ActionRead, scope: "dashboards:uid:private", want: false},
		{name: "deny leaves the rest", roles: []string{"secret"}, action: ActionRead, scope: "dashboards:uid:public", want: true},
		{name: "malformed scope denies", roles: []string{"admin"}, scope: "dashboards::read", want: false},
		{name: "empty scope denies", roles: []string{"admin"}, scope: "", want: false},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			ev := NewEvaluator(registry)
			if len(tc.roles) > 0 {
				err := ev.Assign(tc.roles...)
				if tc.assignErr {
					if !errors.Is(err, ErrUnknownRole) {
						t.Fatalf("Assign(%v) error = %v, want ErrUnknownRole", tc.roles, err)
					}
				} else if err != nil {
					t.Fatalf("Assign(%v): %v", tc.roles, err)
				}
			}
			var got bool
			if tc.action != "" {
				got = ev.CanAction(tc.action, tc.scope)
			} else {
				got = ev.Can(tc.scope)
			}
			if got != tc.want {
				t.Errorf("Can(%q) / CanAction(%q, %q) with roles %v = %v, want %v", tc.scope, tc.action, tc.scope, tc.roles, got, tc.want)
			}
			if !tc.assignErr && len(tc.roles) > 0 {
				if len(ev.Assignments()) != len(tc.roles) {
					t.Errorf("Assignments() = %v, want %v", ev.Assignments(), tc.roles)
				}
			}
		})
	}
}

func TestEvaluatorCanAction(t *testing.T) {
	registry := newTestRBAC(t)
	editor := NewEvaluator(registry)
	if err := editor.Assign("editor"); err != nil {
		t.Fatalf("Assign: %v", err)
	}
	if !editor.CanAction(ActionWrite, "dashboards:uid:42") {
		t.Error("editor may not write dashboards:uid:42")
	}
	if editor.CanAction(ActionDelete, "dashboards:uid:42") {
		t.Error("editor may delete a dashboard")
	}
	viewer := NewEvaluator(registry)
	if err := viewer.Assign("viewer"); err != nil {
		t.Fatalf("Assign: %v", err)
	}
	if viewer.CanAction(ActionWrite, "dashboards:uid:42") {
		t.Error("viewer may not write, so CanAction(write) must be false")
	}
	if !viewer.CanAction(ActionRead, "dashboards:uid:42") {
		t.Error("viewer may read dashboards:uid:42")
	}
	if editor.CanAction(ActionWrite, "dashboards::42") {
		t.Error("a malformed scope must deny")
	}
	// A wildcard action grant covers every action at its scope level.
	cleaner := NewEvaluator(registry)
	if err := cleaner.Assign("cleaner"); err != nil {
		t.Fatalf("Assign: %v", err)
	}
	if cleaner.CanAction("purge", "datasources:uid:1") {
		t.Error("cleaner has no purge action")
	}
}

func TestEvaluatorAssignRules(t *testing.T) {
	registry := newTestRBAC(t)
	ev := NewEvaluator(registry)
	if err := ev.Assign("admin"); err != nil {
		t.Fatalf("Assign(admin): %v", err)
	}
	if err := ev.Assign("viewer", "ghost"); !errors.Is(err, ErrUnknownRole) {
		t.Fatalf("Assign with an unknown role error = %v, want ErrUnknownRole", err)
	}
	if got := ev.Assignments(); len(got) != 1 || got[0] != "admin" {
		t.Errorf("Assignments() = %v, want [admin] after a rejected call", got)
	}
	if err := ev.Assign("viewer"); err != nil {
		t.Fatalf("Assign(viewer): %v", err)
	}
	ev.Revoke("admin")
	if got := ev.Assignments(); len(got) != 1 || got[0] != "viewer" {
		t.Errorf("Assignments() = %v, want [viewer]", got)
	}
	if !ev.Can("folders:read") || ev.Can("folders:write") {
		t.Error("revoked role still grants permissions")
	}
	// A denial in one role does not block a grant from another role: a role is
	// a self contained policy statement.
	both := NewEvaluator(registry)
	if err := both.Assign("editor", "cleaner"); err != nil {
		t.Fatalf("Assign: %v", err)
	}
	if !both.Can("datasources:delete") {
		t.Error("editor denies the delete but cleaner grants it, so the grant must stand")
	}
	// Errors are reported through Allows.
	if _, err := both.Allows(ActionRead, "dashboards::x"); !errors.Is(err, ErrInvalidScope) {
		t.Errorf("Allows on a malformed scope error = %v, want ErrInvalidScope", err)
	}
	if _, err := both.Allows(ActionRead, "dashboards:read"); err != nil {
		t.Errorf("Allows on a valid scope error = %v, want nil", err)
	}
}

func TestEvaluatorNilAndEmpty(t *testing.T) {
	var nilEvaluator *Evaluator
	if nilEvaluator.Can("*") {
		t.Error("a nil evaluator must deny")
	}
	if nilEvaluator.CanAction(ActionRead, "*") {
		t.Error("a nil evaluator must deny")
	}
	if err := nilEvaluator.Assign("admin"); !errors.Is(err, ErrUnknownRole) {
		t.Errorf("Assign on a nil evaluator error = %v, want ErrUnknownRole", err)
	}
	nilEvaluator.Revoke("admin")
	empty := NewEvaluator(nil)
	if empty.Can("*") {
		t.Error("an evaluator without a registry must deny")
	}
	if err := empty.Assign("admin"); err == nil {
		t.Error("Assign without a registry succeeded, want error")
	}
	allowed, err := empty.Allows(ActionRead, "dashboards:read")
	if err != nil || allowed {
		t.Error("empty evaluator allowed a permission")
	}
}
