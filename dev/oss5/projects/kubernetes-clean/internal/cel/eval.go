package cel

import (
	"fmt"
	"reflect"
	"strings"
	"unicode/utf8"
)

// Eval evaluates a compiled expression against env.
func Eval(node Node, env map[string]any) (any, error) {
	return evalNode(node, env)
}

// EvalString parses and evaluates src against env.
func EvalString(src string, env map[string]any) (any, error) {
	node, err := Parse(src)
	if err != nil {
		return nil, err
	}
	return Eval(node, env)
}

func evalNode(node Node, env map[string]any) (any, error) {
	switch n := node.(type) {
	case *Literal:
		return n.Value, nil
	case *Ident:
		v, ok := env[n.Name]
		if !ok {
			return nil, fmt.Errorf("cel: unknown identifier %q", n.Name)
		}
		return v, nil
	case *Select:
		target, err := evalNode(n.Target, env)
		if err != nil {
			return nil, err
		}
		v, found, err := selectField(target, n.Field)
		if err != nil {
			return nil, err
		}
		if !found {
			return nil, fmt.Errorf("cel: no such field %q", n.Field)
		}
		return v, nil
	case *Index:
		target, err := evalNode(n.Target, env)
		if err != nil {
			return nil, err
		}
		idx, err := evalNode(n.Index, env)
		if err != nil {
			return nil, err
		}
		return indexValue(target, idx)
	case *Call:
		return evalCall(n, env)
	case *Unary:
		x, err := evalNode(n.X, env)
		if err != nil {
			return nil, err
		}
		switch n.Op {
		case "!":
			b, ok := x.(bool)
			if !ok {
				return nil, fmt.Errorf("cel: ! on %s", typeName(x))
			}
			return !b, nil
		case "-":
			f, ok := toFloat(x)
			if !ok {
				return nil, fmt.Errorf("cel: unary - on %s", typeName(x))
			}
			if i, isInt := x.(int64); isInt {
				return -i, nil
			}
			return -f, nil
		}
		return nil, fmt.Errorf("cel: unknown unary op %q", n.Op)
	case *Binary:
		return evalBinary(n, env)
	}
	return nil, fmt.Errorf("cel: unsupported node %T", node)
}

func evalBinary(n *Binary, env map[string]any) (any, error) {
	// Short-circuit the logical operators so the right side is only
	// evaluated when it can change the result.
	switch n.Op {
	case "&&":
		l, err := evalNode(n.L, env)
		if err != nil {
			return nil, err
		}
		lb, ok := l.(bool)
		if !ok {
			return nil, fmt.Errorf("cel: && on %s", typeName(l))
		}
		if !lb {
			return false, nil
		}
		r, err := evalNode(n.R, env)
		if err != nil {
			return nil, err
		}
		rb, ok := r.(bool)
		if !ok {
			return nil, fmt.Errorf("cel: && on %s", typeName(r))
		}
		return rb, nil
	case "||":
		l, err := evalNode(n.L, env)
		if err != nil {
			return nil, err
		}
		lb, ok := l.(bool)
		if !ok {
			return nil, fmt.Errorf("cel: || on %s", typeName(l))
		}
		if lb {
			return true, nil
		}
		r, err := evalNode(n.R, env)
		if err != nil {
			return nil, err
		}
		rb, ok := r.(bool)
		if !ok {
			return nil, fmt.Errorf("cel: || on %s", typeName(r))
		}
		return rb, nil
	}

	l, err := evalNode(n.L, env)
	if err != nil {
		return nil, err
	}
	r, err := evalNode(n.R, env)
	if err != nil {
		return nil, err
	}
	switch n.Op {
	case "==":
		return valuesEqual(l, r), nil
	case "!=":
		return !valuesEqual(l, r), nil
	case "<", "<=", ">", ">=":
		return compare(n.Op, l, r)
	case "+":
		return addValues(l, r)
	case "-", "*", "/", "%":
		return arith(n.Op, l, r)
	}
	return nil, fmt.Errorf("cel: unknown operator %q", n.Op)
}

func evalCall(n *Call, env map[string]any) (any, error) {
	switch n.Fn {
	case "len":
		x, err := evalNode(n.Args[0], env)
		if err != nil {
			return nil, err
		}
		switch v := x.(type) {
		case string:
			return int64(utf8.RuneCountInString(v)), nil
		case []any:
			return int64(len(v)), nil
		case map[string]any:
			return int64(len(v)), nil
		}
		return nil, fmt.Errorf("cel: len() on %s", typeName(x))
	case "has":
		sel, ok := n.Args[0].(*Select)
		if !ok {
			return nil, fmt.Errorf("cel: has() requires a field selection, got %s", describe(n.Args[0]))
		}
		target, err := evalNode(sel.Target, env)
		if err != nil {
			return nil, err
		}
		_, found, err := selectField(target, sel.Field)
		if err != nil {
			return nil, err
		}
		return found, nil
	case "startsWith":
		a, err := evalNode(n.Args[0], env)
		if err != nil {
			return nil, err
		}
		b, err := evalNode(n.Args[1], env)
		if err != nil {
			return nil, err
		}
		s1, ok1 := a.(string)
		s2, ok2 := b.(string)
		if !ok1 || !ok2 {
			return nil, fmt.Errorf("cel: startsWith() needs strings, got %s and %s", typeName(a), typeName(b))
		}
		return strings.HasPrefix(s1, s2), nil
	}
	return nil, fmt.Errorf("cel: unknown function %q", n.Fn)
}

// selectField reads a field from a JSON-like value. found is false when
// the object simply lacks the key; any error is a type mismatch.
func selectField(target any, field string) (v any, found bool, err error) {
	m, ok := target.(map[string]any)
	if !ok {
		return nil, false, fmt.Errorf("cel: field %q on %s", field, typeName(target))
	}
	v, found = m[field]
	return v, found, nil
}

// indexValue implements x[i] for maps with string keys and arrays with
// integer keys.
func indexValue(target, idx any) (any, error) {
	switch t := target.(type) {
	case map[string]any:
		key, ok := idx.(string)
		if !ok {
			return nil, fmt.Errorf("cel: map index must be a string, got %s", typeName(idx))
		}
		v, ok := t[key]
		if !ok {
			return nil, fmt.Errorf("cel: no such key %q", key)
		}
		return v, nil
	case []any:
		i, ok := asInt(idx)
		if !ok {
			return nil, fmt.Errorf("cel: array index must be an integer, got %s", typeName(idx))
		}
		if i < 0 || i >= int64(len(t)) {
			return nil, fmt.Errorf("cel: index %d out of range [0,%d)", i, len(t))
		}
		return t[i], nil
	}
	return nil, fmt.Errorf("cel: cannot index %s", typeName(target))
}

// valuesEqual implements == with cross-type numeric comparison.
func valuesEqual(l, r any) bool {
	if lf, ok := toFloat(l); ok {
		if rf, ok := toFloat(r); ok {
			return lf == rf
		}
		return false
	}
	if l == nil || r == nil {
		return l == nil && r == nil
	}
	return reflect.DeepEqual(l, r)
}

// compare implements ordering for numbers and strings.
func compare(op string, l, r any) (any, error) {
	if lf, ok := toFloat(l); ok {
		rf, ok := toFloat(r)
		if !ok {
			return nil, fmt.Errorf("cel: cannot compare number with %s", typeName(r))
		}
		switch op {
		case "<":
			return lf < rf, nil
		case "<=":
			return lf <= rf, nil
		case ">":
			return lf > rf, nil
		default:
			return lf >= rf, nil
		}
	}
	ls, ok1 := l.(string)
	rs, ok2 := r.(string)
	if ok1 && ok2 {
		switch op {
		case "<":
			return ls < rs, nil
		case "<=":
			return ls <= rs, nil
		case ">":
			return ls > rs, nil
		default:
			return ls >= rs, nil
		}
	}
	return nil, fmt.Errorf("cel: cannot order %s and %s with %q", typeName(l), typeName(r), op)
}

// addValues implements "+" for numbers and strings.
func addValues(l, r any) (any, error) {
	ls, ok1 := l.(string)
	rs, ok2 := r.(string)
	if ok1 && ok2 {
		return ls + rs, nil
	}
	if ok1 != ok2 {
		return nil, fmt.Errorf("cel: cannot add %s and %s", typeName(l), typeName(r))
	}
	lf, ok1 := toFloat(l)
	rf, ok2 := toFloat(r)
	if !ok1 || !ok2 {
		return nil, fmt.Errorf("cel: cannot add %s and %s", typeName(l), typeName(r))
	}
	li, iok := l.(int64)
	ri, riok := r.(int64)
	if iok && riok {
		return li + ri, nil
	}
	return lf + rf, nil
}

// arith implements -, *, / and %. Integer arithmetic stays integer;
// division always produces a float so 1/2 is 0.5, as in CEL.
func arith(op string, l, r any) (any, error) {
	lf, ok1 := toFloat(l)
	rf, ok2 := toFloat(r)
	if !ok1 || !ok2 {
		return nil, fmt.Errorf("cel: %q on %s and %s", op, typeName(l), typeName(r))
	}
	li, iok := l.(int64)
	ri, riok := r.(int64)
	bothInt := iok && riok
	switch op {
	case "-":
		if bothInt {
			return li - ri, nil
		}
		return lf - rf, nil
	case "*":
		if bothInt {
			return li * ri, nil
		}
		return lf * rf, nil
	case "/":
		if rf == 0 {
			return nil, fmt.Errorf("cel: division by zero")
		}
		return lf / rf, nil
	case "%":
		if !bothInt {
			return nil, fmt.Errorf("cel: %% needs integers")
		}
		if ri == 0 {
			return nil, fmt.Errorf("cel: modulo by zero")
		}
		return li % ri, nil
	}
	return nil, fmt.Errorf("cel: unknown operator %q", op)
}

// toFloat converts numeric values to float64 for comparison.
func toFloat(v any) (float64, bool) {
	switch n := v.(type) {
	case int64:
		return float64(n), true
	case float64:
		return n, true
	case int:
		return float64(n), true
	}
	return 0, false
}

// asInt converts numeric values to an int64 index.
func asInt(v any) (int64, bool) {
	switch n := v.(type) {
	case int64:
		return n, true
	case float64:
		if n == float64(int64(n)) {
			return int64(n), true
		}
	}
	return 0, false
}

// typeName names a value's JSON-ish type for error messages.
func typeName(v any) string {
	switch v.(type) {
	case nil:
		return "nil"
	case bool:
		return "bool"
	case string:
		return "string"
	case int64, float64, int:
		return "number"
	case []any:
		return "list"
	case map[string]any:
		return "map"
	}
	return fmt.Sprintf("%T", v)
}

// describe renders a node for error messages.
func describe(n Node) string {
	switch t := n.(type) {
	case *Ident:
		return t.Name
	case *Select:
		return describe(t.Target) + "." + t.Field
	case *Index:
		return describe(t.Target) + "[...]"
	case *Literal:
		return fmt.Sprintf("%v", t.Value)
	case *Call:
		return t.Fn + "(...)"
	}
	return "expression"
}
