package cel

import (
	"reflect"
	"testing"
)

// env is the evaluation environment shared by the table tests: a
// Kubernetes-ish object with scalars, a list and a nested map.
func env() map[string]any {
	return map[string]any{
		"a": map[string]any{
			"b": "x",
			"n": int64(2),
			"d": 1.5,
			"t": true,
			"z": nil,
			"nested": map[string]any{
				"flag": false,
			},
		},
		"c": []any{"one", "two", "three"},
		"s": "hello",
		"i": int64(7),
		"f": 2.0,
		"b": true,
	}
}

func TestEvalTable(t *testing.T) {
	tests := []struct {
		expr string
		want any
	}{{
		expr: `a.b == "x" && len(c) > 1`,
		want: true,
	}, {
		expr: `a.b == "y"`,
		want: false,
	}, {
		expr: `has(a.b)`,
		want: true,
	}, {
		expr: `has(a.z)`,
		want: true, // the key exists with a null value
	}, {
		expr: `!has(a.missing)`,
		want: true,
	}, {
		expr: `len(c) == 3`,
		want: true,
	}, {
		expr: `len(s) == 5`,
		want: true,
	}, {
		expr: `startsWith(s, "he")`,
		want: true,
	}, {
		expr: `startsWith(s, "lo")`,
		want: false,
	}, {
		expr: `i + 1 == 8`,
		want: true,
	}, {
		expr: `f * 2 == 4.0`,
		want: true,
	}, {
		expr: `i / 2 == 3.5`,
		want: true,
	}, {
		expr: `i % 3 == 1`,
		want: true,
	}, {
		expr: `-i == -7`,
		want: true,
	}, {
		expr: `i >= 7 && i <= 7`,
		want: true,
	}, {
		expr: `s < "z"`,
		want: true,
	}, {
		expr: `a.nested.flag == false`,
		want: true,
	}, {
		expr: `c[0] == "one"`,
		want: true,
	}, {
		expr: `c[len(c) - 1] == "three"`,
		want: true,
	}, {
		expr: `a["b"] == "x"`,
		want: true,
	}, {
		expr: `(i > 10) || (b && has(a.b))`,
		want: true,
	}, {
		expr: `!b`,
		want: false,
	}, {
		expr: `a.z == nil`,
		want: true,
	}, {
		expr: `"ab" + "cd" == "abcd"`,
		want: true,
	}, {
		expr: `1 + 2 * 3 == 7`,
		want: true,
	}, {
		expr: `(1 + 2) * 3 == 9`,
		want: true,
	}, {
		expr: `b`,
		want: true,
	}, {
		expr: `a.t`,
		want: true,
	}, {
		expr: `i`,
		want: int64(7),
	}, {
		expr: `a.n`,
		want: int64(2),
	}, {
		expr: `a.d`,
		want: 1.5,
	}}
	for _, tt := range tests {
		t.Run(tt.expr, func(t *testing.T) {
			got, err := EvalString(tt.expr, env())
			if err != nil {
				t.Fatalf("EvalString(%q): %v", tt.expr, err)
			}
			if !reflect.DeepEqual(got, tt.want) {
				t.Errorf("EvalString(%q) = %#v, want %#v", tt.expr, got, tt.want)
			}
		})
	}
}

func TestEvalErrors(t *testing.T) {
	tests := []struct{ name, expr string }{
		{"unknown field", `a.missing`},
		{"unknown ident", `nope == 1`},
		{"type mismatch add", `i + "x"`},
		{"compare bool", `b < 2`},
		{"bad index type", `c["x"]`},
		{"index out of range", `c[9]`},
		{"len on number", `len(i)`},
		{"has on non-select", `has(a)`},
		{"has on ident", `has(b)`},
		{"division by zero", `i / 0`},
		{"modulo by zero", `i % 0`},
		{"not on number", `!i`},
		{"negate string", `-"s"`},
		{"wrong arity len", `len(a, b)`},
		{"wrong arity startsWith", `startsWith(s)`},
		{"unknown function", `upper(s) == "X"`},
		{"startsWith on int", `startsWith(i, s)`},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got, err := EvalString(tt.expr, env()); err == nil {
				t.Errorf("EvalString(%q) = %#v, want error", tt.expr, got)
			}
		})
	}
}

func TestParseErrors(t *testing.T) {
	tests := []struct{ name, expr string }{
		{"unclosed paren", `(1 + 2`},
		{"unclosed bracket", `c[0`},
		{"trailing tokens", `1 2`},
		{"dangling dot", `a.`},
		{"dangling operator", `1 +`},
		{"chained comparison", `1 < 2 < 3`},
		{"empty expression", ``},
		{"bad character", `1 $ 2`},
		{"unterminated string", `"abc`},
		{"bad number", `1.2.3`},
		{"unknown escape", `"a\qb"`},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if _, err := Parse(tt.expr); err == nil {
				t.Errorf("Parse(%q) succeeded, want error", tt.expr)
			}
		})
	}
}

func TestShortCircuit(t *testing.T) {
	// false && <error> must be false without evaluating the right side.
	got, err := EvalString(`b && i + "x" == "x"`, env())
	if err == nil {
		t.Errorf("b && (i + \"x\") should evaluate the bad right side, got %#v", got)
	}
	// A false left operand short-circuits before the erroring right side.
	got, err = EvalString(`!b && i + "x" == "x"`, env())
	if err != nil {
		t.Fatalf("short-circuit failed: %v", err)
	}
	if got != false {
		t.Errorf("got %#v, want false", got)
	}
	// true || <error> short-circuits to true.
	got, err = EvalString(`b || i + "x" == "x"`, env())
	if err != nil {
		t.Fatalf("short-circuit || failed: %v", err)
	}
	if got != true {
		t.Errorf("got %#v, want true", got)
	}
}

func TestNumberTypes(t *testing.T) {
	tests := []struct {
		expr string
		want any
	}{
		{`1`, int64(1)},
		{`1.0`, 1.0},
		{`-1`, int64(-1)},
		{`1e2`, 100.0},
		{`2 * 3`, int64(6)},
		{`7 / 2`, 3.5},
	}
	for _, tt := range tests {
		got, err := EvalString(tt.expr, nil)
		if err != nil {
			t.Fatalf("EvalString(%q): %v", tt.expr, err)
		}
		if !reflect.DeepEqual(got, tt.want) {
			t.Errorf("EvalString(%q) = %#v, want %#v", tt.expr, got, tt.want)
		}
	}
}

func TestValuePrecedenceWithScalarEnv(t *testing.T) {
	// Absent identifiers must error even inside short-circuited branches
	// that would have been evaluated in CEL's error-propagation model;
	// this implementation uses straightforward short-circuiting.
	if _, err := EvalString(`missing == nil`, map[string]any{}); err == nil {
		t.Error("unknown identifier must error")
	}
}
