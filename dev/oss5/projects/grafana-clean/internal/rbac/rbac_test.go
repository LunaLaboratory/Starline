package rbac

import (
	"errors"
	"reflect"
	"testing"
)

func TestParseScopeTable(t *testing.T) {
	tests := []struct {
		in      string
		want    Scope
		wantErr bool
	}{
		{in: "*", want: Scope{Kind: "*", Attribute: "*", Identifier: "*"}},
		{in: "dashboards", want: Scope{Kind: "dashboards"}},
		{in: "dashboards:read", want: Scope{Kind: "dashboards", Attribute: "read"}},
		{in: "datasources:*", want: Scope{Kind: "datasources", Attribute: "*", Identifier: "*"}},
		{in: "folders:read", want: Scope{Kind: "folders", Attribute: "read"}},
		{in: "dashboards:uid:abc", want: Scope{Kind: "dashboards", Attribute: "uid", Identifier: "abc"}},
		{in: "dashboards:uid:*", want: Scope{Kind: "dashboards", Attribute: "uid", Identifier: "*"}},
		{in: "dashboards:uid:folder:child", want: Scope{Kind: "dashboards", Attribute: "uid", Identifier: "folder:child"}},
		{in: "dashboards:*:abc", want: Scope{Kind: "dashboards", Attribute: "*", Identifier: "*"}},
		{in: "", wantErr: true},
		{in: ":", wantErr: true},
		{in: "dashboards::read", wantErr: true},
		{in: "dashboards: ", wantErr: true},
		{in: "   ", wantErr: true},
	}
	for _, tc := range tests {
		got, err := ParseScope(tc.in)
		if tc.wantErr {
			if err == nil {
				t.Errorf("ParseScope(%q) = %#v, want error", tc.in, got)
			} else if !errors.Is(err, ErrInvalidScope) {
				t.Errorf("ParseScope(%q) error = %v, want ErrInvalidScope", tc.in, err)
			}
			continue
		}
		if err != nil {
			t.Errorf("ParseScope(%q) unexpected error: %v", tc.in, err)
			continue
		}
		if got != tc.want {
			t.Errorf("ParseScope(%q) = %#v, want %#v", tc.in, got, tc.want)
		}
	}
}

func TestScopeStringRoundTrip(t *testing.T) {
	scopes := []string{
		"*", "dashboards", "dashboards:read", "datasources:*",
		"dashboards:uid:abc", "dashboards:uid:*", "folders:read",
	}
	for _, in := range scopes {
		parsed, err := ParseScope(in)
		if err != nil {
			t.Fatalf("ParseScope(%q): %v", in, err)
		}
		again, err := ParseScope(parsed.String())
		if err != nil {
			t.Fatalf("ParseScope(%q) from String(): %v", parsed.String(), err)
		}
		if again != parsed {
			t.Errorf("String() = %q, re-parsed as %#v, want %#v", parsed.String(), again, parsed)
		}
	}
	if got := (Scope{Kind: "dashboards"}).String(); got != "dashboards" {
		t.Errorf("String() = %q, want dashboards", got)
	}
	if !MustParseScope("*").IsWildcard() {
		t.Error("full wildcard not detected")
	}
	if MustParseScope("dashboards:*").IsWildcard() {
		t.Error("a kind scoped wildcard is not the full wildcard")
	}
}

func TestScopeCoversTable(t *testing.T) {
	tests := []struct {
		grant string
		want  string
		ok    bool
	}{
		{grant: "*", want: "dashboards:read", ok: true},
		{grant: "*", want: "anything:at:all", ok: true},
		{grant: "dashboards:*", want: "dashboards:read", ok: true},
		{grant: "dashboards:*", want: "dashboards:uid:abc", ok: true},
		{grant: "dashboards:read", want: "dashboards:read", ok: true},
		{grant: "dashboards:read", want: "dashboards:write", ok: false},
		{grant: "dashboards:read", want: "dashboards:uid:abc", ok: false},
		{grant: "dashboards:uid:*", want: "dashboards:uid:abc", ok: true},
		{grant: "dashboards:uid:abc", want: "dashboards:uid:abc", ok: true},
		{grant: "dashboards:uid:abc", want: "dashboards:uid:xyz", ok: false},
		{grant: "dashboards:uid:abc", want: "dashboards:read", ok: false},
		{grant: "dashboards", want: "dashboards", ok: true},
		{grant: "dashboards", want: "dashboards:read", ok: false},
		{grant: "folders:*", want: "dashboards:read", ok: false},
		{grant: "datasources:read", want: "datasources:read:uid:abc", ok: false},
	}
	for _, tc := range tests {
		grant := MustParseScope(tc.grant)
		want := MustParseScope(tc.want)
		if got := grant.Covers(want); got != tc.ok {
			t.Errorf("Scope(%q).Covers(%q) = %v, want %v", tc.grant, tc.want, got, tc.ok)
		}
	}
}

func TestPermissionCovers(t *testing.T) {
	read, err := NewPermission(ActionRead, "dashboards:*")
	if err != nil {
		t.Fatalf("NewPermission: %v", err)
	}
	if ok, err := read.Covers(ActionRead, MustParseScope("dashboards:uid:7")); err != nil || !ok {
		t.Errorf("read:dashboards:* covers read on dashboards:uid:7 = %v, %v", ok, err)
	}
	if ok, err := read.Covers(ActionWrite, MustParseScope("dashboards:uid:7")); err != nil || ok {
		t.Errorf("read permission covers write = %v, %v", ok, err)
	}
	any := Permission{Action: Wildcard, Scope: "*"}
	if ok, err := any.Covers("custom", MustParseScope("things:read")); err != nil || !ok {
		t.Errorf("wildcard action covers anything = %v, %v", ok, err)
	}
	if _, err := NewPermission("", "*"); !errors.Is(err, ErrInvalidAction) {
		t.Errorf("empty action error = %v, want ErrInvalidAction", err)
	}
	if _, err := NewPermission(ActionRead, ""); !errors.Is(err, ErrInvalidScope) {
		t.Errorf("empty scope error = %v, want ErrInvalidScope", err)
	}
	broken := Permission{Action: ActionRead, Scope: "not:valid:"}
	if _, err := broken.Covers(ActionRead, MustParseScope("*")); !errors.Is(err, ErrInvalidScope) {
		t.Errorf("broken scope error = %v, want ErrInvalidScope", err)
	}
	if _, err := ParsePermission("read"); !errors.Is(err, ErrInvalidPermission) {
		t.Errorf("permission without a colon error = %v, want ErrInvalidPermission", err)
	}
	p, err := ParsePermission("write:dashboards:uid:9")
	if err != nil {
		t.Fatalf("ParsePermission: %v", err)
	}
	if p.Action != ActionWrite || p.Scope != "dashboards:uid:9" {
		t.Errorf("ParsePermission = %#v, want write on dashboards:uid:9", p)
	}
	if got := p.String(); got != "write:dashboards:uid:9" {
		t.Errorf("String() = %q", got)
	}
}

func TestRoleAllowsAndDeny(t *testing.T) {
	editor := Editor()
	if err := editor.Validate(); err != nil {
		t.Fatalf("Validate: %v", err)
	}
	if ok, err := editor.Allows(ActionWrite, MustParseScope("dashboards:uid:7")); err != nil || !ok {
		t.Errorf("editor write on a dashboard = %v, %v; want true", ok, err)
	}
	if ok, err := editor.Allows(ActionDelete, MustParseScope("datasources:read")); err != nil || ok {
		t.Errorf("editor delete on a datasource = %v, %v; want false", ok, err)
	}
	if ok, err := editor.Allows(ActionRead, MustParseScope("dashboards:uid:7")); err != nil || !ok {
		t.Errorf("editor read on a dashboard = %v, %v; want true", ok, err)
	}
	scoped := Role{
		Name:   "scoped",
		Grants: []Permission{{Action: ActionRead, Scope: "dashboards:*"}},
		Denies: []Permission{{Action: ActionRead, Scope: "dashboards:uid:secret"}},
	}
	if err := scoped.Validate(); err != nil {
		t.Fatalf("Validate: %v", err)
	}
	if ok, _ := scoped.Allows(ActionRead, MustParseScope("dashboards:uid:secret")); ok {
		t.Error("a deny on the exact identifier was ignored")
	}
	if ok, _ := scoped.Allows(ActionRead, MustParseScope("dashboards:uid:public")); !ok {
		t.Error("a deny on one identifier removed every permission")
	}
	if err := (Role{Grants: []Permission{{Action: ActionRead, Scope: "dashboards:*"}}}).Validate(); !errors.Is(err, ErrInvalidRole) {
		t.Errorf("role without a name error = %v, want ErrInvalidRole", err)
	}
	if err := (Role{Name: "bad", Grants: []Permission{{Action: "", Scope: "*"}}}).Validate(); !errors.Is(err, ErrInvalidAction) {
		t.Errorf("role with an empty action error = %v, want ErrInvalidAction", err)
	}
	if err := (Role{Name: "bad", Denies: []Permission{{Action: ActionRead, Scope: ":"}}}).Validate(); !errors.Is(err, ErrInvalidScope) {
		t.Errorf("role with a broken scope error = %v, want ErrInvalidScope", err)
	}
}

func TestRBACRegistry(t *testing.T) {
	registry, err := NewRBAC(DefaultRoles()...)
	if err != nil {
		t.Fatalf("NewRBAC: %v", err)
	}
	if registry.Len() != len(StandardRoleNames) {
		t.Fatalf("Len() = %d, want %d", registry.Len(), len(StandardRoleNames))
	}
	names := make([]string, 0, registry.Len())
	for _, role := range registry.Roles() {
		names = append(names, role.Name)
	}
	if !reflect.DeepEqual(names, StandardRoleNames) {
		t.Errorf("Roles() names = %v, want %v", names, StandardRoleNames)
	}
	if _, ok := registry.Role("editor"); !ok {
		t.Error("editor role is missing")
	}
	if _, ok := registry.Role("ghost"); ok {
		t.Error("an unknown role resolved")
	}
	if err := registry.Add(Admin()); !errors.Is(err, ErrDuplicateRole) {
		t.Errorf("duplicate role error = %v, want ErrDuplicateRole", err)
	}
	if err := registry.Add(Role{Name: "broken", Grants: []Permission{{Action: ActionRead, Scope: ""}}}); !errors.Is(err, ErrInvalidScope) {
		t.Errorf("invalid role error = %v, want ErrInvalidScope", err)
	}
	if _, err := NewRBAC(Admin(), Admin()); !errors.Is(err, ErrDuplicateRole) {
		t.Errorf("NewRBAC with duplicates error = %v, want ErrDuplicateRole", err)
	}
	var nilRegistry *RBAC
	if nilRegistry.Len() != 0 || nilRegistry.Roles() != nil {
		t.Error("nil registry accessors misbehave")
	}
	if err := nilRegistry.Add(Admin()); err == nil {
		t.Error("Add on a nil registry succeeded, want error")
	}
}
