// Package ruleyaml parses a small, well defined subset of YAML: the subset a
// rule file needs. It exists so that the tool stays dependency free, and so
// that a rule file is read the same way by every entry point.
//
// What the subset supports:
//
//   - a block mapping "key: value" and "key:" followed by an indented block,
//   - a block sequence, both "- item" and indented under a key,
//   - "- key: value" sequence items that carry a mapping,
//   - flow sequences "[a, b]",
//   - single and double quoted scalars, and plain scalars,
//   - literal block scalars "|" and "|-" (with the "+" chomping variant),
//   - whole line comments and trailing comments.
//
// What it deliberately does not support: anchors and aliases, tags ("!!str"),
// multiple documents, flow mappings, and the folded ">" block scalar. Each of
// those is rejected with a position and a message, because silently reading
// them wrong would turn a rule into a lie.
package ruleyaml

// Node is one parsed value. A mapping keeps its keys in document order, so
// that an error about a rule can point at the offending field the way a
// reader sees it.
type Node struct {
	Kind   Kind
	Scalar string
	Items  []*Node
	Keys   []string
	Fields map[string]*Node
	Line   int
}

// Kind classifies a Node.
type Kind int

// Node kinds.
const (
	KindScalar Kind = iota
	KindMapping
	KindSequence
)

// Is reports whether the node is a scalar, i.e. not a mapping and not a
// sequence.
func (n *Node) Is() bool { return n == nil || n.Kind == KindScalar }

// Empty reports whether the node carries no content at all, which is how the
// parser spells a key with nothing after its colon.
func (n *Node) Empty() bool { return n == nil || (n.Kind == KindScalar && n.Scalar == "") }

// Get returns the field of a mapping and reports whether it was there.
func (n *Node) Get(key string) (*Node, bool) {
	if n == nil || n.Kind != KindMapping {
		return nil, false
	}
	v, ok := n.Fields[key]
	return v, ok
}

// Strings returns the scalar items of a sequence. A nested mapping item is
// reported as the empty string, and the caller is expected to have checked the
// shape first.
func (n *Node) Strings() []string {
	if n == nil {
		return nil
	}
	out := make([]string, 0, len(n.Items))
	for _, it := range n.Items {
		out = append(out, it.Scalar)
	}
	return out
}

// String renders a Kind for diagnostics.
func (k Kind) String() string {
	switch k {
	case KindScalar:
		return "scalar"
	case KindMapping:
		return "mapping"
	case KindSequence:
		return "sequence"
	}
	return "node"
}
