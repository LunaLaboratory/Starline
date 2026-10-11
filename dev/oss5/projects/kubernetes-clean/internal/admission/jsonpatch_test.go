package admission

import "testing"

func mustPatch(t *testing.T, obj map[string]any, patch string) map[string]any {
	t.Helper()
	out, _, err := ApplyJSONPatch(obj, []byte(patch))
	if err != nil {
		t.Fatalf("ApplyJSONPatch(%s): %v", patch, err)
	}
	return out
}

func TestApplyJSONPatchMapOps(t *testing.T) {
	obj := map[string]any{
		"metadata": map[string]any{"name": "web"},
		"spec":     map[string]any{"replicas": float64(1)},
	}
	out := mustPatch(t, obj, `[
		{"op":"add","path":"/metadata/labels","value":{"app":"web"}},
		{"op":"replace","path":"/spec/replicas","value":3},
		{"op":"add","path":"/spec/strategy","value":{"type":"RollingUpdate"}}
	]`)
	meta := out["metadata"].(map[string]any)
	if name := meta["name"]; name != "web" {
		t.Errorf("name = %v", name)
	}
	labels := meta["labels"].(map[string]any)
	if labels["app"] != "web" {
		t.Errorf("labels = %v", labels)
	}
	spec := out["spec"].(map[string]any)
	if spec["replicas"] != float64(3) {
		t.Errorf("replicas = %v, want 3", spec["replicas"])
	}
	if spec["strategy"].(map[string]any)["type"] != "RollingUpdate" {
		t.Errorf("strategy = %v", spec["strategy"])
	}
	// The input must not be modified.
	if _, ok := obj["metadata"].(map[string]any)["labels"]; ok {
		t.Error("input object was mutated")
	}
}

func TestApplyJSONPatchNestedMapInsert(t *testing.T) {
	obj := map[string]any{"spec": map[string]any{"template": map[string]any{"spec": map[string]any{}}}}
	out := mustPatch(t, obj,
		`[{"op":"add","path":"/spec/template/spec/containers","value":[{"name":"app","image":"nginx"}]}]`)
	containers := out["spec"].(map[string]any)["template"].(map[string]any)["spec"].(map[string]any)["containers"].([]any)
	if len(containers) != 1 {
		t.Fatalf("containers = %v", containers)
	}
	c := containers[0].(map[string]any)
	if c["name"] != "app" || c["image"] != "nginx" {
		t.Errorf("container = %v", c)
	}
	// Deeper path in one op: add through an existing map chain.
	obj2 := map[string]any{"spec": map[string]any{"template": map[string]any{"spec": map[string]any{
		"containers": []any{map[string]any{"name": "app", "image": "nginx"}},
	}}}}
	out2 := mustPatch(t, obj2,
		`[{"op":"replace","path":"/spec/template/spec/containers/0/image","value":"nginx:1.27"}]`)
	c0 := out2["spec"].(map[string]any)["template"].(map[string]any)["spec"].(map[string]any)["containers"].([]any)[0].(map[string]any)
	if c0["image"] != "nginx:1.27" {
		t.Errorf("image = %v, want nginx:1.27", c0["image"])
	}
}

func TestApplyJSONPatchArrayOps(t *testing.T) {
	obj := map[string]any{"items": []any{"a", "b", "c"}}
	out := mustPatch(t, obj, `[{"op":"add","path":"/items/1","value":"x"}]`)
	items := out["items"].([]any)
	if want := []any{"a", "x", "b", "c"}; !equalItems(items, want) {
		t.Errorf("insert: items = %v, want %v", items, want)
	}

	out = mustPatch(t, obj, `[{"op":"add","path":"/items/-","value":"d"}]`)
	if want := []any{"a", "b", "c", "d"}; !equalItems(out["items"].([]any), want) {
		t.Errorf("append: items = %v, want %v", out["items"], want)
	}

	out = mustPatch(t, obj, `[{"op":"add","path":"/items/3","value":"e"}]`)
	if want := []any{"a", "b", "c", "e"}; !equalItems(out["items"].([]any), want) {
		t.Errorf("append by index: items = %v, want %v", out["items"], want)
	}

	out = mustPatch(t, obj, `[{"op":"replace","path":"/items/0","value":"z"}]`)
	if want := []any{"z", "b", "c"}; !equalItems(out["items"].([]any), want) {
		t.Errorf("replace: items = %v, want %v", out["items"], want)
	}

	out = mustPatch(t, obj, `[{"op":"remove","path":"/items/1"}]`)
	if want := []any{"a", "c"}; !equalItems(out["items"].([]any), want) {
		t.Errorf("remove: items = %v, want %v", out["items"], want)
	}

	out = mustPatch(t, obj, `[{"op":"remove","path":"/items/-"}]`)
	if want := []any{"a", "b"}; !equalItems(out["items"].([]any), want) {
		t.Errorf("remove last: items = %v, want %v", out["items"], want)
	}
}

func TestApplyJSONPatchEscapes(t *testing.T) {
	obj := map[string]any{
		"weird/key": map[string]any{"tilde~name": "old"},
		"empty":     map[string]any{},
	}
	out := mustPatch(t, obj, `[
		{"op":"replace","path":"/weird~1key/tilde~0name","value":"new"},
		{"op":"add","path":"/empty/","value":"slashy"}
	]`)
	if got := out["weird/key"].(map[string]any)["tilde~name"]; got != "new" {
		t.Errorf("escaped path failed: %q", got)
	}
	if got := out["empty"].(map[string]any)[""]; got != "slashy" {
		t.Errorf("empty-key path failed: %v", out["empty"])
	}
}

func TestApplyJSONPatchRemoveNested(t *testing.T) {
	obj := map[string]any{"a": map[string]any{"b": map[string]any{"c": 1, "d": 2}}}
	out := mustPatch(t, obj, `[{"op":"remove","path":"/a/b/c"}]`)
	b := out["a"].(map[string]any)["b"].(map[string]any)
	if _, ok := b["c"]; ok {
		t.Error("c should be gone")
	}
	if b["d"] != 2 {
		t.Errorf("d should survive: %v", b)
	}
}

func TestApplyJSONPatchErrors(t *testing.T) {
	obj := map[string]any{
		"spec":   map[string]any{"replicas": float64(1)},
		"items":  []any{"a"},
		"matrix": [][]any{{1, 2}, {3, 4}},
	}
	tests := []struct{ name, patch string }{
		{"remove missing", `[{"op":"remove","path":"/spec/nope"}]`},
		{"replace missing", `[{"op":"replace","path":"/spec/nope","value":1}]`},
		{"bad array index", `[{"op":"add","path":"/items/9","value":"x"}]`},
		{"negative index", `[{"op":"replace","path":"/items/-1","value":"x"}]`},
		{"map key as index", `[{"op":"add","path":"/matrix/5","value":[9]}]`},
		{"non-numeric index", `[{"op":"replace","path":"/items/first","value":"x"}]`},
		{"descend into scalar", `[{"op":"add","path":"/spec/replicas/x","value":1}]`},
		{"unsupported op", `[{"op":"move","from":"/spec"}]`},
		{"bad pointer", `[{"op":"add","path":"spec","value":1}]`},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if _, _, err := ApplyJSONPatch(obj, []byte(tt.patch)); err == nil {
				t.Errorf("%s: expected error", tt.name)
			}
		})
	}
	if _, _, err := ApplyJSONPatch(obj, []byte(`{not json`)); err == nil {
		t.Error("malformed patch must error")
	}
}

func TestApplyJSONPatchEmpty(t *testing.T) {
	obj := map[string]any{"a": 1}
	out, n, err := ApplyJSONPatch(obj, []byte(`[]`))
	if err != nil || n != 0 {
		t.Fatalf("empty patch: out=%v n=%d err=%v", out, n, err)
	}
	if out["a"] != 1 {
		t.Errorf("empty patch changed the doc: %v", out)
	}
}

func equalItems(got []any, want []any) bool {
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
