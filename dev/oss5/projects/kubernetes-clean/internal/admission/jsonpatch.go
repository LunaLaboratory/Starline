package admission

import (
	"encoding/json"
	"fmt"
	"strconv"
	"strings"
)

// jsonPatchOp is one RFC 6902 operation. Only add, replace and remove are
// supported; test/copy/move are out of scope (see SPEC.md).
type jsonPatchOp struct {
	Op    string `json:"op"`
	Path  string `json:"path"`
	Value any    `json:"value"`
}

// ApplyJSONPatch applies a JSON Patch document to a decoded JSON object and
// returns the result. The input is not modified. Supported operations:
//
//	add     - set a member (map) or insert/append an element (array;
//	          index equal to the length or "-" appends)
//	replace - overwrite an existing member or element
//	remove  - delete an existing member or element
//
// Paths are RFC 6901 JSON Pointers with the "~0" ("~") and "~1" ("/")
// escapes.
func ApplyJSONPatch(obj map[string]any, patch []byte) (map[string]any, int, error) {
	var ops []jsonPatchOp
	if err := json.Unmarshal(patch, &ops); err != nil {
		return nil, 0, fmt.Errorf("admission: invalid JSON Patch: %w", err)
	}
	cur := deepCopyObject(obj)
	applied := 0
	for i, op := range ops {
		tokens, err := parseJSONPointer(op.Path)
		if err != nil {
			return nil, applied, fmt.Errorf("admission: patch op %d: %w", i, err)
		}
		next, err := applyAt(cur, tokens, op.Op, op.Value)
		if err != nil {
			return nil, applied, fmt.Errorf("admission: patch op %d (%s): %w", i, op.Op, err)
		}
		doc, ok := next.(map[string]any)
		if !ok {
			return nil, applied, fmt.Errorf("admission: patch op %d: root is no longer an object", i)
		}
		cur = doc
		applied++
	}
	return cur, applied, nil
}

// applyAt applies one operation at tokens within node and returns the
// updated subtree. Writing every level back keeps array reallocation
// correct.
func applyAt(node any, tokens []string, op string, value any) (any, error) {
	if len(tokens) == 0 {
		// Whole-document target: the value must be an object.
		doc, ok := value.(map[string]any)
		if !ok || (op != "add" && op != "replace") {
			return nil, fmt.Errorf("unsupported whole-document op")
		}
		return doc, nil
	}
	head := tokens[0]
	rest := tokens[1:]
	if len(rest) == 0 {
		return applyLeaf(node, head, op, value)
	}
	switch n := node.(type) {
	case map[string]any:
		child, ok := n[head]
		if !ok {
			return nil, fmt.Errorf("path not found: %q", head)
		}
		newChild, err := applyAt(child, rest, op, value)
		if err != nil {
			return nil, err
		}
		n[head] = newChild
		return n, nil
	case []any:
		idx, err := parseIndex(head, len(n))
		if err != nil {
			return nil, err
		}
		newChild, err := applyAt(n[idx], rest, op, value)
		if err != nil {
			return nil, err
		}
		n[idx] = newChild
		return n, nil
	default:
		return nil, fmt.Errorf("cannot descend into %T", node)
	}
}

// applyLeaf applies one operation to the member or element named by head.
func applyLeaf(node any, head, op string, value any) (any, error) {
	switch n := node.(type) {
	case map[string]any:
		switch op {
		case "add", "replace":
			if op == "replace" {
				if _, ok := n[head]; !ok {
					return nil, fmt.Errorf("path not found: %q", head)
				}
			}
			n[head] = value
			return n, nil
		case "remove":
			if _, ok := n[head]; !ok {
				return nil, fmt.Errorf("path not found: %q", head)
			}
			delete(n, head)
			return n, nil
		}
	case []any:
		switch op {
		case "add":
			if head == "-" {
				return append(n, value), nil
			}
			idx, err := parseIndex(head, len(n)+1) // insert at == len
			if err != nil {
				return nil, err
			}
			n = append(n, nil)
			copy(n[idx+1:], n[idx:])
			n[idx] = value
			return n, nil
		case "replace":
			idx, err := parseIndex(head, len(n))
			if err != nil {
				return nil, err
			}
			n[idx] = value
			return n, nil
		case "remove":
			if head == "-" {
				if len(n) == 0 {
					return nil, fmt.Errorf("cannot remove from empty array")
				}
				return n[:len(n)-1], nil
			}
			idx, err := parseIndex(head, len(n))
			if err != nil {
				return nil, err
			}
			return append(n[:idx], n[idx+1:]...), nil
		}
	default:
		return nil, fmt.Errorf("cannot %s into %T", op, node)
	}
	return nil, fmt.Errorf("unsupported op %q", op)
}

// parseJSONPointer splits an RFC 6901 pointer into unescaped tokens.
func parseJSONPointer(path string) ([]string, error) {
	if path == "" {
		return nil, nil // whole document
	}
	if !strings.HasPrefix(path, "/") {
		return nil, fmt.Errorf("invalid JSON pointer %q", path)
	}
	raw := strings.Split(path[1:], "/")
	tokens := make([]string, len(raw))
	for i, tok := range raw {
		tok = strings.ReplaceAll(tok, "~1", "/")
		tok = strings.ReplaceAll(tok, "~0", "~")
		tokens[i] = tok
	}
	return tokens, nil
}

// parseIndex converts an array pointer token to a valid index in
// [0, max). max is len(n) for reads and len(n)+1 for appends.
func parseIndex(tok string, max int) (int, error) {
	idx, err := strconv.Atoi(tok)
	if err != nil {
		return 0, fmt.Errorf("invalid array index %q", tok)
	}
	if idx < 0 || idx >= max {
		return 0, fmt.Errorf("array index %d out of range [0,%d)", idx, max)
	}
	return idx, nil
}
