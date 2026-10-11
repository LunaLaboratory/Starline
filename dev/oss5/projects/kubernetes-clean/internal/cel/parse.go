package cel

import "fmt"

// Node is a CEL expression tree node.
type Node interface {
	node() // marker
}

// Literal is a constant: nil, bool, int64, float64 or string.
type Literal struct {
	Value any
}

// Ident is a variable reference resolved against the eval environment.
type Ident struct {
	Name string
}

// Select is x.field.
type Select struct {
	Target Node
	Field  string
}

// Index is x[expr].
type Index struct {
	Target Node
	Index  Node
}

// Call is a function application: len, has or startsWith.
type Call struct {
	Fn   string
	Args []Node
}

// Unary is "!" or "-" applied to X.
type Unary struct {
	Op string
	X  Node
}

// Binary is a two-operand operation.
type Binary struct {
	Op   string
	L, R Node
}

func (Literal) node() {}
func (Ident) node()   {}
func (Select) node()  {}
func (Index) node()   {}
func (Call) node()    {}
func (Unary) node()   {}
func (Binary) node()  {}

// parser is a recursive-descent parser over tokens.
type parser struct {
	toks []token
	pos  int
}

// Parse compiles src into an expression tree.
func Parse(src string) (Node, error) {
	toks, err := tokenize(src)
	if err != nil {
		return nil, err
	}
	p := &parser{toks: toks}
	node, err := p.parseOr()
	if err != nil {
		return nil, err
	}
	if p.peek().typ != tokEOF {
		return nil, fmt.Errorf("cel: unexpected %s after expression", p.peek())
	}
	return node, nil
}

func (p *parser) peek() token { return p.toks[p.pos] }

func (p *parser) next() token {
	t := p.toks[p.pos]
	if t.typ != tokEOF {
		p.pos++
	}
	return t
}

// isOp reports whether the current token is one of the given operators.
func (p *parser) isOp(ops ...string) bool {
	t := p.peek()
	if t.typ != tokOp {
		return false
	}
	for _, op := range ops {
		if t.text == op {
			return true
		}
	}
	return false
}

// expectOp consumes op or returns an error.
func (p *parser) expectOp(op string) error {
	if !p.isOp(op) {
		return fmt.Errorf("cel: expected %q, got %s", op, p.peek())
	}
	p.next()
	return nil
}

func (p *parser) parseOr() (Node, error) {
	left, err := p.parseAnd()
	if err != nil {
		return nil, err
	}
	for p.isOp("||") {
		p.next()
		right, err := p.parseAnd()
		if err != nil {
			return nil, err
		}
		left = &Binary{Op: "||", L: left, R: right}
	}
	return left, nil
}

func (p *parser) parseAnd() (Node, error) {
	left, err := p.parseCmp()
	if err != nil {
		return nil, err
	}
	for p.isOp("&&") {
		p.next()
		right, err := p.parseCmp()
		if err != nil {
			return nil, err
		}
		left = &Binary{Op: "&&", L: left, R: right}
	}
	return left, nil
}

// parseCmp parses one comparison. Chained comparisons (a < b < c) are
// rejected, as in CEL.
func (p *parser) parseCmp() (Node, error) {
	left, err := p.parseAdd()
	if err != nil {
		return nil, err
	}
	if p.isOp("==", "!=", "<", "<=", ">", ">=") {
		op := p.next().text
		right, err := p.parseAdd()
		if err != nil {
			return nil, err
		}
		node := &Binary{Op: op, L: left, R: right}
		if p.isOp("==", "!=", "<", "<=", ">", ">=") {
			return nil, fmt.Errorf("cel: chained comparison %q is not allowed", op)
		}
		return node, nil
	}
	return left, nil
}

func (p *parser) parseAdd() (Node, error) {
	left, err := p.parseMul()
	if err != nil {
		return nil, err
	}
	for p.isOp("+", "-") {
		op := p.next().text
		right, err := p.parseMul()
		if err != nil {
			return nil, err
		}
		left = &Binary{Op: op, L: left, R: right}
	}
	return left, nil
}

func (p *parser) parseMul() (Node, error) {
	left, err := p.parseUnary()
	if err != nil {
		return nil, err
	}
	for p.isOp("*", "/", "%") {
		op := p.next().text
		right, err := p.parseUnary()
		if err != nil {
			return nil, err
		}
		left = &Binary{Op: op, L: left, R: right}
	}
	return left, nil
}

func (p *parser) parseUnary() (Node, error) {
	if p.isOp("!", "-") {
		op := p.next().text
		x, err := p.parseUnary()
		if err != nil {
			return nil, err
		}
		return &Unary{Op: op, X: x}, nil
	}
	return p.parsePostfix()
}

func (p *parser) parsePostfix() (Node, error) {
	node, err := p.parsePrimary()
	if err != nil {
		return nil, err
	}
	for {
		switch {
		case p.isOp("."):
			p.next()
			t := p.peek()
			if t.typ != tokIdent {
				return nil, fmt.Errorf("cel: expected field name after %q, got %s", ".", t)
			}
			p.next()
			node = &Select{Target: node, Field: t.text}
		case p.isOp("["):
			p.next()
			idx, err := p.parseOr()
			if err != nil {
				return nil, err
			}
			if err := p.expectOp("]"); err != nil {
				return nil, err
			}
			node = &Index{Target: node, Index: idx}
		default:
			return node, nil
		}
	}
}

func (p *parser) parsePrimary() (Node, error) {
	t := p.peek()
	switch t.typ {
	case tokNumber:
		p.next()
		v, err := parseNumber(t.text)
		if err != nil {
			return nil, err
		}
		return &Literal{Value: v}, nil
	case tokString:
		p.next()
		return &Literal{Value: t.text}, nil
	case tokIdent:
		p.next()
		switch t.text {
		case "true":
			return &Literal{Value: true}, nil
		case "false":
			return &Literal{Value: false}, nil
		case "nil", "null":
			return &Literal{Value: nil}, nil
		}
		if p.isOp("(") {
			return p.parseCall(t.text)
		}
		return &Ident{Name: t.text}, nil
	case tokOp:
		if t.text == "(" {
			p.next()
			node, err := p.parseOr()
			if err != nil {
				return nil, err
			}
			if err := p.expectOp(")"); err != nil {
				return nil, err
			}
			return node, nil
		}
	}
	return nil, fmt.Errorf("cel: unexpected %s", t)
}

// parseCall parses the argument list of a built-in function. Unknown
// functions are rejected at parse time so policy mistakes fail fast.
func (p *parser) parseCall(name string) (Node, error) {
	if err := p.expectOp("("); err != nil {
		return nil, err
	}
	var args []Node
	if !p.isOp(")") {
		for {
			arg, err := p.parseOr()
			if err != nil {
				return nil, err
			}
			args = append(args, arg)
			if p.isOp(",") {
				p.next()
				continue
			}
			break
		}
	}
	if err := p.expectOp(")"); err != nil {
		return nil, err
	}
	if err := checkArity(name, len(args)); err != nil {
		return nil, err
	}
	return &Call{Fn: name, Args: args}, nil
}

// checkArity enforces the built-in signatures.
func checkArity(name string, n int) error {
	want := map[string]int{"len": 1, "has": 1, "startsWith": 2}[name]
	if want == 0 {
		return fmt.Errorf("cel: unknown function %q", name)
	}
	if n != want {
		return fmt.Errorf("cel: %s() takes %d argument(s), got %d", name, want, n)
	}
	return nil
}
