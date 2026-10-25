package pyparse

import (
	"fmt"

	"lunalabs.projects/software/oss5/semgrepclean/internal/lex"
	"lunalabs.projects/software/oss5/semgrepclean/internal/pyast"
)

// binLevels are the left associative binary operator levels, from the
// loosest to the tightest. Comparisons are not here: they are parsed
// separately so that they can be signalled by the pattern layer.
var binLevels = [][]string{
	{"or"},
	{"and"},
	{"|"},
	{"^"},
	{"&"},
	{"<<", ">>"},
	{"+", "-"},
	{"*", "/", "//", "%", "@"},
}

func (p *parser) expr() pyast.Expr {
	return p.ternary()
}

func (p *parser) ternary() pyast.Expr {
	body := p.binExpr(0)
	if p.bail {
		return body
	}
	t := p.cur()
	if t.Kind != lex.Name || t.Text != "if" {
		return body
	}
	p.advance()
	test := p.binExpr(0)
	p.expectName("else")
	els := p.ternary()
	return &pyast.IfExp{Body: body, Test: test, Else: els, Span: p.spanFrom(body)}
}

func (p *parser) binExpr(level int) pyast.Expr {
	if level >= len(binLevels) {
		return p.unary()
	}
	left := p.unaryAt(level + 1)
	for !p.bail {
		op, ok := p.acceptOps(binLevels[level])
		if !ok {
			return left
		}
		right := p.unaryAt(level + 1)
		left = &pyast.BinOp{Op: op, Left: left, Right: right, Span: p.spanFrom(left)}
	}
	return left
}

func (p *parser) unaryAt(level int) pyast.Expr {
	if level == len(binLevels) {
		return p.unary()
	}
	return p.binExpr(level)
}

func (p *parser) unary() pyast.Expr {
	t := p.cur()
	if t.Kind == lex.Op && (t.Text == "+" || t.Text == "-" || t.Text == "~") {
		p.advance()
		operand := p.unary()
		return &pyast.Unary{Op: t.Text, Operand: operand, Span: pyast.Span{Line: t.Line, Col: t.Col, EndLine: p.lastLine}}
	}
	if t.Kind == lex.Name && t.Text == "not" {
		p.advance()
		operand := p.unary()
		return &pyast.Unary{Op: "not", Operand: operand, Span: pyast.Span{Line: t.Line, Col: t.Col, EndLine: p.lastLine}}
	}
	return p.comparison()
}

func (p *parser) comparison() pyast.Expr {
	left := p.power()
	if p.bail {
		return left
	}
	for {
		op, ok := p.acceptComparison()
		if !ok || p.bail {
			return left
		}
		right := p.power()
		left = &pyast.Compare{Op: op, Left: left, Right: right, Span: p.spanFrom(left)}
		if p.bail {
			return left
		}
	}
}

// acceptComparison consumes one comparison operator, including the two word
// forms "not in" and "is not".
func (p *parser) acceptComparison() (string, bool) {
	t := p.cur()
	if t.Kind == lex.Name {
		switch t.Text {
		case "in":
			if p.noCmpIn {
				return "", false
			}
			p.advance()
			return "in", true
		case "is":
			p.advance()
			if q := p.cur(); q.Kind == lex.Name && q.Text == "not" {
				p.advance()
				return "is not", true
			}
			return "is", true
		case "not":
			if q := p.peek(1); q.Kind == lex.Name && q.Text == "in" && !p.noCmpIn {
				p.advance()
				p.advance()
				return "not in", true
			}
			return "", false
		}
		return "", false
	}
	if t.Kind != lex.Op {
		return "", false
	}
	switch t.Text {
	case "==", "!=", "<", ">", "<=", ">=":
		p.advance()
		return t.Text, true
	}
	return "", false
}

func (p *parser) power() pyast.Expr {
	base := p.postfix()
	if p.bail {
		return base
	}
	if p.cur().Is(lex.Op, "**") {
		p.advance()
		right := p.unary()
		return &pyast.BinOp{Op: "**", Left: base, Right: right, Span: p.spanFrom(base)}
	}
	return base
}

func (p *parser) postfix() pyast.Expr {
	e := p.atom()
	for !p.bail {
		t := p.cur()
		switch {
		case t.Is(lex.Op, "."):
			p.advance()
			name := p.cur()
			if name.Kind != lex.Name {
				p.errorf(name, "expected an attribute name after '.', found %s", describe(name))
				return e
			}
			p.advance()
			e = &pyast.Attr{Value: e, Attr: name.Text, Span: spanBetween(e, name)}
		case t.Is(lex.Op, "("):
			p.advance()
			args := p.callArgs()
			e = &pyast.Call{Func: e, Args: args, Span: spanBetween(e, p.prev())}
		case t.Is(lex.Op, "["):
			p.advance()
			idx := p.expr()
			e = &pyast.Subscript{Value: e, Index: idx, Span: p.spanFrom(e)}
			p.expectOp("]")
		default:
			return e
		}
	}
	return e
}

// callArgs parses an argument list. l.pos is just past the opening "(".
func (p *parser) callArgs() []pyast.Arg {
	var args []pyast.Arg
	if p.cur().Is(lex.Op, ")") {
		p.advance()
		return nil
	}
	for !p.bail {
		p.rejectComprehension()
		arg := pyast.Arg{}
		switch {
		case p.cur().Is(lex.Op, "*"):
			p.advance()
			arg.Star = pyast.StarOne
		case p.cur().Is(lex.Op, "**"):
			p.advance()
			arg.Star = pyast.StarTwo
		}
		if arg.Star == pyast.StarNone {
			if t := p.cur(); t.Kind == lex.Name && p.peek(1).Is(lex.Op, "=") {
				p.advance()
				p.advance()
				arg.Name = t.Text
			}
		}
		arg.Value = p.expr()
		p.rejectComprehension()
		args = append(args, arg)
		if p.bail {
			return args
		}
		if p.acceptOp(",") {
			if p.cur().Is(lex.Op, ")") {
				p.advance()
				return args
			}
			continue
		}
		p.expectOp(")")
		return args
	}
	return args
}

// atom parses one primary expression.
func (p *parser) atom() pyast.Expr {
	t := p.cur()
	switch {
	case t.Kind == lex.Number:
		p.advance()
		return &pyast.Num{Lit: t.Text, Span: single(t)}
	case t.Kind == lex.String:
		return p.stringLiteral()
	case t.Is(lex.Op, "("):
		p.advance()
		return p.parenOrTuple()
	case t.Is(lex.Op, "["):
		p.advance()
		return p.listLiteral()
	case t.Is(lex.Op, "{"):
		p.advance()
		return p.dictOrSet()
	case t.Is(lex.Op, "..."):
		p.advance()
		return &pyast.Ellipsis{Span: single(t)}
	case t.Kind == lex.Name:
		switch t.Text {
		case "lambda":
			p.errorf(t, "lambda is outside the supported subset")
			return &pyast.Ident{Name: t.Text, Span: single(t)}
		case "None", "True", "False":
			p.advance()
			return &pyast.Ident{Name: t.Text, Span: single(t)}
		}
		p.advance()
		return &pyast.Ident{Name: t.Text, Span: single(t)}
	}
	p.errorf(t, "expected an expression, found %s", describe(t))
	return &pyast.Ident{Name: "_", Span: single(t)}
}

func (p *parser) stringLiteral() pyast.Expr {
	t := p.cur()
	p.advance()
	parts := []string{t.Text}
	for p.cur().Kind == lex.String {
		parts = append(parts, p.cur().Text)
		p.advance()
	}
	return &pyast.Str{Parts: parts, Span: pyast.Span{Line: t.Line, Col: t.Col, EndLine: p.lastLine}}
}

func (p *parser) parenOrTuple() pyast.Expr {
	var elts []pyast.Expr
	comma := false
	if p.cur().Is(lex.Op, ")") {
		p.advance()
		return &pyast.TupleLiteral{Span: single(p.prev())}
	}
	for !p.bail {
		p.rejectComprehension()
		elts = append(elts, p.expr())
		p.rejectComprehension()
		if p.bail {
			break
		}
		if p.acceptOp(",") {
			comma = true
			if p.cur().Is(lex.Op, ")") {
				break
			}
			continue
		}
		break
	}
	p.expectOp(")")
	if len(elts) == 1 && !comma {
		return elts[0]
	}
	return &pyast.TupleLiteral{Elts: elts, Span: p.spanFrom(elts[0])}
}

func (p *parser) listLiteral() pyast.Expr {
	var elts []pyast.Expr
	if p.cur().Is(lex.Op, "]") {
		p.advance()
		return &pyast.ListLiteral{Span: single(p.prev())}
	}
	for !p.bail {
		p.rejectComprehension()
		elts = append(elts, p.expr())
		p.rejectComprehension()
		if p.bail {
			break
		}
		if p.acceptOp(",") {
			if p.cur().Is(lex.Op, "]") {
				break
			}
			continue
		}
		break
	}
	p.expectOp("]")
	return &pyast.ListLiteral{Elts: elts, Span: p.spanFrom(elts[0])}
}

func (p *parser) dictOrSet() pyast.Expr {
	if p.cur().Is(lex.Op, "}") {
		p.advance()
		return &pyast.DictLiteral{Span: single(p.prev())}
	}
	first := p.expr()
	if p.cur().Is(lex.Op, ":") {
		p.advance()
		d := &pyast.DictLiteral{Keys: []pyast.Expr{first}, Values: []pyast.Expr{p.expr()}, Span: p.spanFrom(first)}
		for !p.bail {
			if !p.acceptOp(",") {
				break
			}
			if p.cur().Is(lex.Op, "}") {
				break
			}
			k := p.expr()
			p.expectOp(":")
			v := p.expr()
			p.rejectComprehension()
			d.Keys = append(d.Keys, k)
			d.Values = append(d.Values, v)
		}
		p.expectOp("}")
		return d
	}
	s := &pyast.SetLiteral{Elts: []pyast.Expr{first}, Span: p.spanFrom(first)}
	p.rejectComprehension()
	for !p.bail {
		if !p.acceptOp(",") {
			break
		}
		if p.cur().Is(lex.Op, "}") {
			break
		}
		s.Elts = append(s.Elts, p.expr())
	}
	p.expectOp("}")
	return s
}

// rejectComprehension reports the unsupported "for" of a comprehension or a
// generator, which is where it can appear in an expression.
func (p *parser) rejectComprehension() {
	if t := p.cur(); t.Kind == lex.Name && t.Text == "for" {
		p.errorf(t, "comprehensions are outside the supported subset")
	}
}

// describe renders a token for an error message, ASCII only.
func describe(t lex.Token) string {
	switch t.Kind {
	case lex.EOF:
		return "end of input"
	case lex.Newline:
		return "end of line"
	case lex.Indent:
		return "an indented block"
	case lex.Dedent:
		return "a dedent"
	case lex.String:
		return "a string literal"
	}
	if t.Text == "" {
		return "an unexpected token"
	}
	return fmt.Sprintf("%q", t.Text)
}
