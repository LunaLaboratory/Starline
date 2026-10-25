// Package pattern compiles a rule pattern into a pattern tree and matches that
// tree against code.
//
// A pattern is written in the same lexical rules as the scanned language, so
// it is parsed by the same parser and then converted: an identifier whose
// name starts with '$' becomes a metavariable, the "..." literal becomes a
// wildcard, and a keyword argument keeps its name. Everything else is a
// structural constraint that must be reproduced exactly.
//
// The split matters for licensing as much as for design: the grammar is the
// grammar of the scanned language, not a second language to learn, and the
// matcher below is the only place that interprets the two pattern-only
// constructs.
package pattern

import (
	"fmt"
	"strings"

	"lunalabs.projects/software/oss5/semgrepclean/internal/pyast"
	"lunalabs.projects/software/oss5/semgrepclean/internal/pyparse"
)

// Node is one node of a compiled pattern.
type Node interface {
	patNode()
	// Span returns the span the node came from in the pattern source.
	Span() pyast.Span
}

// Wildcard is the "..." wildcard: zero or more whole arguments in a call.
type Wildcard struct{ S pyast.Span }

func (*Wildcard) patNode()           {}
func (p *Wildcard) Span() pyast.Span { return p.S }

// MetaVar is "$X". It matches one expression and binds it; the same name used
// twice must describe structurally equal expressions.
type MetaVar struct {
	Name string
	S    pyast.Span
}

func (*MetaVar) patNode()           {}
func (p *MetaVar) Span() pyast.Span { return p.S }

// Ident matches an identifier of the same name.
type Ident struct {
	Name string
	S    pyast.Span
}

func (*Ident) patNode()           {}
func (p *Ident) Span() pyast.Span { return p.S }

// Lit matches a literal. IsString tells a string literal from a number.
type Lit struct {
	IsString bool
	Text     string
	S        pyast.Span
}

func (*Lit) patNode()           {}
func (p *Lit) Span() pyast.Span { return p.S }

// Attr matches attribute access. Attr is the attribute name, as an Ident, or
// a metavariable: "$X.foo" matches any receiver that carries the attribute
// foo, and "$X.$Y" binds both the receiver and the name.
type Attr struct {
	Value Node
	Attr  Node
	S     pyast.Span
}

func (*Attr) patNode()           {}
func (p *Attr) Span() pyast.Span { return p.S }

// Call matches a call to the same callee with a matching argument list.
type Call struct {
	Func Node
	Args []Node
	S    pyast.Span
}

func (*Call) patNode()           {}
func (p *Call) Span() pyast.Span { return p.S }

// KwArg matches a keyword argument with the same name.
type KwArg struct {
	Name  string
	Value Node
	S     pyast.Span
}

func (*KwArg) patNode()           {}
func (p *KwArg) Span() pyast.Span { return p.S }

// BinOp matches a binary operation with the same operator.
type BinOp struct {
	Op          string
	Left, Right Node
	S           pyast.Span
}

func (*BinOp) patNode()           {}
func (p *BinOp) Span() pyast.Span { return p.S }

// Compare matches a comparison with the same operator.
type Compare struct {
	Op          string
	Left, Right Node
	S           pyast.Span
}

func (*Compare) patNode()           {}
func (p *Compare) Span() pyast.Span { return p.S }

// Unary matches a prefix operator.
type Unary struct {
	Op      string
	Operand Node
	S       pyast.Span
}

func (*Unary) patNode()           {}
func (p *Unary) Span() pyast.Span { return p.S }

// Subscript matches subscripting.
type Subscript struct {
	Value Node
	Index Node
	S     pyast.Span
}

func (*Subscript) patNode()           {}
func (p *Subscript) Span() pyast.Span { return p.S }

// TupleLit matches a tuple literal.
type TupleLit struct {
	Elts []Node
	S    pyast.Span
}

func (*TupleLit) patNode()           {}
func (p *TupleLit) Span() pyast.Span { return p.S }

// ListLit matches a list literal.
type ListLit struct {
	Elts []Node
	S    pyast.Span
}

func (*ListLit) patNode()           {}
func (p *ListLit) Span() pyast.Span { return p.S }

// SetLit matches a set literal.
type SetLit struct {
	Elts []Node
	S    pyast.Span
}

func (*SetLit) patNode()           {}
func (p *SetLit) Span() pyast.Span { return p.S }

// DictLit matches a dict literal.
type DictLit struct {
	Keys   []Node
	Values []Node
	S      pyast.Span
}

func (*DictLit) patNode()           {}
func (p *DictLit) Span() pyast.Span { return p.S }

// IfExp matches a conditional expression.
type IfExp struct {
	Body Node
	Test Node
	Else Node
	S    pyast.Span
}

func (*IfExp) patNode()           {}
func (p *IfExp) Span() pyast.Span { return p.S }

// Kind tells which statement form a pattern is.
type Kind int

// Pattern kinds.
const (
	KindExpr Kind = iota
	KindAssign
	KindReturn
)

// Pattern is one compiled rule pattern. Src is the pattern text as written,
// which is what a report shows back to the reader.
type Pattern struct {
	Kind    Kind
	Expr    Node
	Targets []Node
	Value   Node
	Src     string
}

// Error explains why a pattern could not be compiled.
type Error struct {
	Line int
	Msg  string
}

// Error implements error. Output is ASCII only.
func (e *Error) Error() string {
	if e.Line > 0 {
		return fmt.Sprintf("pattern line %d: %s", e.Line, e.Msg)
	}
	return "pattern: " + e.Msg
}

// Compile parses src as an expression, an assignment or a return and converts
// it into a pattern. The whole src must be one statement.
func Compile(src string) (*Pattern, error) {
	res := pyparse.Parse("<pattern>", src)
	if res.Failed() {
		e := res.Errors[0]
		return nil, &Error{Line: e.Line, Msg: e.Msg}
	}
	if len(res.File.Body) != 1 {
		return nil, &Error{Line: 1, Msg: fmt.Sprintf("a pattern must be one statement, found %d", len(res.File.Body))}
	}
	p := &Pattern{Src: src}
	switch st := res.File.Body[0].(type) {
	case *pyast.ExprStmt:
		p.Kind = KindExpr
		e, err := FromExpr(st.Value)
		if err != nil {
			return nil, err
		}
		p.Expr = e
	case *pyast.Assign:
		p.Kind = KindAssign
		for _, t := range st.Targets {
			n, err := FromExpr(t)
			if err != nil {
				return nil, err
			}
			p.Targets = append(p.Targets, n)
		}
		if st.Value == nil {
			return nil, &Error{Line: st.SpanOf().Line, Msg: "an annotated assignment without a value cannot be a pattern"}
		}
		v, err := FromExpr(st.Value)
		if err != nil {
			return nil, err
		}
		p.Value = v
	case *pyast.Return:
		p.Kind = KindReturn
		if st.Value == nil {
			return nil, &Error{Line: st.SpanOf().Line, Msg: "a bare return cannot be a pattern"}
		}
		v, err := FromExpr(st.Value)
		if err != nil {
			return nil, err
		}
		p.Value = v
	default:
		return nil, &Error{Line: st.SpanOf().Line, Msg: "a pattern must be an expression, an assignment or a return"}
	}
	if p.Kind == KindExpr {
		switch p.Expr.(type) {
		case *Wildcard, *MetaVar:
			return nil, &Error{Msg: "a pattern must be more specific than a wildcard or a metavariable"}
		}
	}
	return p, nil
}

// FromExpr converts an expression of the scanned grammar into a pattern node.
func FromExpr(e pyast.Expr) (Node, error) {
	s := e.SpanOf()
	switch t := e.(type) {
	case *pyast.Ident:
		if len(t.Name) > 1 && t.Name[0] == '$' {
			return &MetaVar{Name: t.Name[1:], S: s}, nil
		}
		if t.Name == "$" {
			return nil, &Error{Line: s.Line, Msg: "'$' alone is not a metavariable"}
		}
		return &Ident{Name: t.Name, S: s}, nil
	case *pyast.Num:
		return &Lit{Text: t.Lit, S: s}, nil
	case *pyast.Str:
		return &Lit{IsString: true, Text: t.Value(), S: s}, nil
	case *pyast.BinOp:
		l, err := FromExpr(t.Left)
		if err != nil {
			return nil, err
		}
		r, err := FromExpr(t.Right)
		if err != nil {
			return nil, err
		}
		return &BinOp{Op: t.Op, Left: l, Right: r, S: s}, nil
	case *pyast.Compare:
		l, err := FromExpr(t.Left)
		if err != nil {
			return nil, err
		}
		r, err := FromExpr(t.Right)
		if err != nil {
			return nil, err
		}
		return &Compare{Op: t.Op, Left: l, Right: r, S: s}, nil
	case *pyast.Unary:
		o, err := FromExpr(t.Operand)
		if err != nil {
			return nil, err
		}
		return &Unary{Op: t.Op, Operand: o, S: s}, nil
	case *pyast.Attr:
		v, err := FromExpr(t.Value)
		if err != nil {
			return nil, err
		}
		a, err := attrName(t.Attr, t.SpanOf())
		if err != nil {
			return nil, err
		}
		return &Attr{Value: v, Attr: a, S: s}, nil
	case *pyast.Subscript:
		v, err := FromExpr(t.Value)
		if err != nil {
			return nil, err
		}
		i, err := FromExpr(t.Index)
		if err != nil {
			return nil, err
		}
		return &Subscript{Value: v, Index: i, S: s}, nil
	case *pyast.Call:
		f, err := FromExpr(t.Func)
		if err != nil {
			return nil, err
		}
		out := &Call{Func: f, S: s}
		for _, a := range t.Args {
			v, err := FromExpr(a.Value)
			if err != nil {
				return nil, err
			}
			if a.Name != "" {
				out.Args = append(out.Args, &KwArg{Name: a.Name, Value: v, S: a.Value.SpanOf()})
				continue
			}
			out.Args = append(out.Args, v)
		}
		return out, nil
	case *pyast.ListLiteral:
		return fromExprList(t.Elts, s, func(e []Node, sp pyast.Span) Node { return &ListLit{Elts: e, S: sp} })
	case *pyast.TupleLiteral:
		return fromExprList(t.Elts, s, func(e []Node, sp pyast.Span) Node { return &TupleLit{Elts: e, S: sp} })
	case *pyast.SetLiteral:
		return fromExprList(t.Elts, s, func(e []Node, sp pyast.Span) Node { return &SetLit{Elts: e, S: sp} })
	case *pyast.DictLiteral:
		out := &DictLit{S: s}
		for i := range t.Keys {
			k, err := FromExpr(t.Keys[i])
			if err != nil {
				return nil, err
			}
			v, err := FromExpr(t.Values[i])
			if err != nil {
				return nil, err
			}
			out.Keys = append(out.Keys, k)
			out.Values = append(out.Values, v)
		}
		return out, nil
	case *pyast.IfExp:
		b, err := FromExpr(t.Body)
		if err != nil {
			return nil, err
		}
		te, err := FromExpr(t.Test)
		if err != nil {
			return nil, err
		}
		el, err := FromExpr(t.Else)
		if err != nil {
			return nil, err
		}
		return &IfExp{Body: b, Test: te, Else: el, S: s}, nil
	case *pyast.Ellipsis:
		return &Wildcard{S: s}, nil
	}
	return nil, &Error{Line: s.Line, Msg: fmt.Sprintf("%T is outside the pattern language", e)}
}

func fromExprList(list []pyast.Expr, s pyast.Span, mk func([]Node, pyast.Span) Node) (Node, error) {
	out := make([]Node, 0, len(list))
	for _, e := range list {
		n, err := FromExpr(e)
		if err != nil {
			return nil, err
		}
		out = append(out, n)
	}
	return mk(out, s), nil
}

// attrName compiles the attribute name of a pattern. Grammar-wise the name is
// one token, so the only pattern-only form it can take is a metavariable:
// "$X.$Y" binds the name that follows the dot. The wildcard is not expressible
// there, because "..." is not an identifier.
func attrName(name string, s pyast.Span) (Node, error) {
	if strings.HasPrefix(name, "$") {
		if len(name) == 1 {
			return nil, &Error{Line: s.Line, Msg: "'$' alone is not a metavariable"}
		}
		return &MetaVar{Name: name[1:], S: s}, nil
	}
	return &Ident{Name: name, S: s}, nil
}
