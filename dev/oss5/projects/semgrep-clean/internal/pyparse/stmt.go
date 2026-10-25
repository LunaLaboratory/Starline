package pyparse

import (
	"lunalabs.projects/software/oss5/semgrepclean/internal/lex"
	"lunalabs.projects/software/oss5/semgrepclean/internal/pyast"
)

// simpleLine parses one logical line of simple statements, including the
// semicolon separated ones, and the newline that ends it.
func (p *parser) simpleLine() []pyast.Stmt {
	var out []pyast.Stmt
	for !p.failed() {
		s := p.smallStmt()
		if s != nil {
			out = append(out, s)
		}
		if p.failed() {
			return out
		}
		if p.acceptOp(";") {
			if p.atStmtEnd() {
				break
			}
			continue
		}
		break
	}
	p.endLine()
	return out
}

// smallStmt parses one simple statement without its terminator.
func (p *parser) smallStmt() pyast.Stmt {
	t := p.cur()
	if t.Kind == lex.Name {
		switch t.Text {
		case "return":
			p.advance()
			var v pyast.Expr
			if !p.atStmtEnd() {
				v = p.exprList()
			}
			return &pyast.Return{Value: v, Span: pyast.Span{Line: t.Line, Col: t.Col, EndLine: p.lastLine}}
		case "pass", "break", "continue":
			p.advance()
			return &pyast.Simple{Kind: t.Text, Span: single(t)}
		case "raise":
			return p.raiseStmt()
		case "assert":
			return p.assertStmt()
		case "del":
			return p.delStmt()
		case "import":
			return p.importStmt()
		case "from":
			return p.importFromStmt()
		case "global", "nonlocal":
			return p.globalStmt()
		}
	}
	return p.exprStmt()
}

// exprStmt parses a bare expression, an assignment chain, an augmented
// assignment or an annotated assignment.
func (p *parser) exprStmt() pyast.Stmt {
	first := p.exprList()
	if p.failed() {
		return &pyast.ExprStmt{Value: first, Span: p.spanFrom(first)}
	}
	targets := []pyast.Expr{first}
	for p.acceptOp("=") {
		v := p.exprList()
		if p.failed() {
			return &pyast.ExprStmt{Value: first, Span: p.spanFrom(first)}
		}
		if !p.cur().Is(lex.Op, "=") {
			return &pyast.Assign{Targets: targets, Value: v, Span: p.spanFrom(first)}
		}
		targets = append(targets, v)
	}
	if t := p.cur(); t.Kind == lex.Op && augOp(t.Text) {
		p.advance()
		v := p.exprList()
		return &pyast.AugAssign{Op: t.Text, Target: first, Value: v, Span: p.spanFrom(first)}
	}
	if p.acceptOp(":") {
		p.expr() // the annotation is dropped: it is a type, not code we match
		var v pyast.Expr
		if p.acceptOp("=") {
			v = p.exprList()
		}
		return &pyast.Assign{Targets: targets, Value: v, Span: p.spanFrom(first)}
	}
	return &pyast.ExprStmt{Value: first, Span: p.spanFrom(first)}
}

func (p *parser) raiseStmt() pyast.Stmt {
	t := p.advance()
	st := &pyast.Raise{Span: single(t)}
	if !p.atStmtEnd() {
		st.Exc = p.expr()
		if p.acceptName("from") {
			st.From = p.expr()
		}
	}
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) assertStmt() pyast.Stmt {
	t := p.advance()
	st := &pyast.Assert{Span: single(t)}
	st.Test = p.expr()
	if p.acceptOp(",") {
		st.Msg = p.expr()
	}
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) delStmt() pyast.Stmt {
	t := p.advance()
	st := &pyast.Del{Span: single(t)}
	for !p.failed() {
		st.Targets = append(st.Targets, p.expr())
		if !p.acceptOp(",") {
			break
		}
	}
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) importStmt() pyast.Stmt {
	t := p.advance()
	st := &pyast.Import{Span: single(t)}
	for !p.failed() {
		name := p.dottedName()
		if name == "" {
			p.errorf(p.cur(), "expected a module name after 'import', found %s", describe(p.cur()))
			return st
		}
		if p.acceptName("as") {
			alias := p.cur()
			if alias.Kind != lex.Name {
				p.errorf(alias, "expected a name after 'as', found %s", describe(alias))
				return st
			}
			p.advance()
			// The local binding is what a later statement refers to.
			st.Names = append(st.Names, alias.Text)
		} else {
			st.Names = append(st.Names, name)
		}
		if !p.acceptOp(",") {
			break
		}
	}
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) importFromStmt() pyast.Stmt {
	t := p.advance()
	st := &pyast.ImportFrom{Span: single(t)}
	for !p.failed() {
		if t := p.cur(); t.Kind == lex.Op && t.Text == "." {
			st.Module += "."
			p.advance()
			continue
		}
		if t := p.cur(); t.Kind == lex.Name && t.Text != "import" {
			st.Module += t.Text
			p.advance()
			continue
		}
		break
	}
	p.expectName("import")
	if p.acceptOp("*") {
		st.Names = []string{"*"}
		st.Span.EndLine = p.lastLine
		return st
	}
	if p.acceptOp("(") {
		defer p.expectOp(")")
	}
	for !p.failed() {
		n := p.cur()
		if n.Kind != lex.Name {
			p.errorf(n, "expected an imported name, found %s", describe(n))
			return st
		}
		p.advance()
		if p.acceptName("as") {
			alias := p.cur()
			if alias.Kind != lex.Name {
				p.errorf(alias, "expected a name after 'as', found %s", describe(alias))
				return st
			}
			p.advance()
			st.Names = append(st.Names, alias.Text)
		} else {
			st.Names = append(st.Names, n.Text)
		}
		if !p.acceptOp(",") {
			break
		}
	}
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) globalStmt() pyast.Stmt {
	t := p.advance()
	st := &pyast.Global{Span: single(t)}
	for !p.failed() {
		n := p.cur()
		if n.Kind != lex.Name {
			p.errorf(n, "expected a name, found %s", describe(n))
			return st
		}
		p.advance()
		st.Names = append(st.Names, n.Text)
		if !p.acceptOp(",") {
			break
		}
	}
	st.Span.EndLine = p.lastLine
	return st
}

// dottedName reads "a.b.c" and returns it, or "" when there is no name.
func (p *parser) dottedName() string {
	if p.cur().Kind != lex.Name {
		return ""
	}
	name := p.advance().Text
	for p.acceptOp(".") {
		n := p.cur()
		if n.Kind != lex.Name {
			return name
		}
		p.advance()
		name += "." + n.Text
	}
	return name
}

// --- compound statements -----------------------------------------------

func (p *parser) funcDef() pyast.Stmt {
	kw := p.advance()
	name := p.cur()
	if name.Kind != lex.Name {
		p.errorf(name, "expected a function name, found %s", describe(name))
		return nil
	}
	p.advance()
	p.expectOp("(")
	params := p.params()
	p.expectOp(")")
	if p.acceptOp("->") {
		p.expr() // the return annotation is dropped
	}
	p.expectOp(":")
	body := p.parseSuite()
	fd := &pyast.FuncDef{
		Name:   name.Text,
		Params: params,
		Body:   body,
		Span:   pyast.Span{Line: kw.Line, Col: kw.Col, EndLine: p.lastLine},
	}
	if len(p.decor) > 0 {
		fd.Decorators = p.decor
		p.decor = nil
	}
	return fd
}

func (p *parser) classDef() pyast.Stmt {
	kw := p.advance()
	name := p.cur()
	if name.Kind != lex.Name {
		p.errorf(name, "expected a class name, found %s", describe(name))
		return nil
	}
	p.advance()
	var bases []pyast.Expr
	if p.acceptOp("(") {
		for !p.failed() {
			bases = append(bases, p.expr())
			if p.acceptOp(",") {
				if p.cur().Is(lex.Op, ")") {
					break
				}
				continue
			}
			break
		}
		p.expectOp(")")
	}
	p.expectOp(":")
	body := p.parseSuite()
	cd := &pyast.ClassDef{
		Name:  name.Text,
		Bases: bases,
		Body:  body,
		Span:  pyast.Span{Line: kw.Line, Col: kw.Col, EndLine: p.lastLine},
	}
	if len(p.decor) > 0 {
		// A decorated class keeps its position only; the decorators are not
		// part of the tree.
		p.decor = nil
	}
	return cd
}

// ifStmt parses "if" or "elif" plus the optional "else" branch. The keyword
// itself is consumed before the span is taken.
func (p *parser) ifStmt() pyast.Stmt {
	kw := p.advance()
	test := p.expr()
	p.expectOp(":")
	body := p.parseSuite()
	st := &pyast.If{Test: test, Body: body, Span: pyast.Span{Line: kw.Line, Col: kw.Col, EndLine: p.lastLine}}
	switch q := p.cur(); {
	case q.Kind == lex.Name && q.Text == "elif":
		st.Else = []pyast.Stmt{p.ifStmt()}
	case q.Kind == lex.Name && q.Text == "else":
		p.advance()
		p.expectOp(":")
		st.Else = p.parseSuite()
	}
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) forStmt() pyast.Stmt {
	kw := p.advance()
	target := p.targetList()
	p.expectName("in")
	it := p.exprList()
	p.expectOp(":")
	body := p.parseSuite()
	st := &pyast.For{Target: target, Iter: it, Body: body, Span: pyast.Span{Line: kw.Line, Col: kw.Col, EndLine: p.lastLine}}
	if p.acceptName("else") {
		p.expectOp(":")
		st.Else = p.parseSuite()
	}
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) whileStmt() pyast.Stmt {
	kw := p.advance()
	test := p.expr()
	p.expectOp(":")
	body := p.parseSuite()
	st := &pyast.While{Test: test, Body: body, Span: pyast.Span{Line: kw.Line, Col: kw.Col, EndLine: p.lastLine}}
	if p.acceptName("else") {
		p.expectOp(":")
		st.Else = p.parseSuite()
	}
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) withStmt() pyast.Stmt {
	kw := p.advance()
	st := &pyast.With{Span: pyast.Span{Line: kw.Line, Col: kw.Col, EndLine: p.lastLine}}
	for !p.failed() {
		item := pyast.WithItem{Value: p.expr()}
		if p.acceptName("as") {
			item.Target = p.expr()
		}
		st.Items = append(st.Items, item)
		if !p.acceptOp(",") {
			break
		}
	}
	p.expectOp(":")
	st.Body = p.parseSuite()
	st.Span.EndLine = p.lastLine
	return st
}

func (p *parser) tryStmt() pyast.Stmt {
	kw := p.advance()
	st := &pyast.Try{Span: pyast.Span{Line: kw.Line, Col: kw.Col, EndLine: p.lastLine}}
	p.expectOp(":")
	st.Body = p.parseSuite()
	for !p.failed() {
		if !p.acceptName("except") {
			break
		}
		var h pyast.Except
		if !p.cur().Is(lex.Op, ":") {
			h.Type = p.expr()
			if p.acceptName("as") {
				n := p.cur()
				if n.Kind == lex.Name {
					p.advance()
					h.Name = n.Text
				}
			}
		}
		p.expectOp(":")
		h.Body = p.parseSuite()
		st.Handlers = append(st.Handlers, h)
	}
	if p.acceptName("else") {
		p.expectOp(":")
		st.Else = p.parseSuite()
	}
	if p.acceptName("finally") {
		p.expectOp(":")
		st.Finally = p.parseSuite()
	}
	if len(st.Handlers) == 0 && len(st.Finally) == 0 {
		p.errorf(p.prev(), "a 'try' statement needs 'except' or 'finally'")
		return nil
	}
	st.Span.EndLine = p.lastLine
	return st
}

// --- shared lists -----------------------------------------------------

// exprList parses a comma separated list of expressions: one expression, or a
// tuple when a comma is present.
func (p *parser) exprList() pyast.Expr {
	first := p.expr()
	if p.failed() || !p.cur().Is(lex.Op, ",") {
		return first
	}
	elts := []pyast.Expr{first}
	for p.acceptOp(",") {
		if p.atStmtEnd() {
			break
		}
		elts = append(elts, p.expr())
		if p.failed() {
			break
		}
	}
	return &pyast.TupleLiteral{Elts: elts, Span: p.spanFrom(first)}
}

// targetList parses the target of a for statement. "in" is a comparison
// operator, so it has to be suppressed while reading the target, otherwise
// "for x in y" would parse the "x in y" as one comparison.
func (p *parser) targetList() pyast.Expr {
	saved := p.noCmpIn
	p.noCmpIn = true
	e := p.exprList()
	p.noCmpIn = saved
	return e
}

// params parses a parameter list. l.pos is just past the opening "(".
func (p *parser) params() []pyast.Param {
	var out []pyast.Param
	for !p.failed() {
		if p.cur().Is(lex.Op, ")") {
			return out
		}
		if p.cur().Is(lex.Op, "/") {
			p.advance() // positional-only marker
			if p.acceptOp(",") {
				continue
			}
			return out
		}
		pr := pyast.Param{}
		switch {
		case p.acceptOp("**"):
			pr.Star = pyast.StarTwo
		case p.acceptOp("*"):
			pr.Star = pyast.StarOne
		}
		n := p.cur()
		if n.Kind != lex.Name {
			p.errorf(n, "expected a parameter name, found %s", describe(n))
			return out
		}
		p.advance()
		pr.Name = n.Text
		if p.acceptOp(":") {
			p.expr() // the annotation is dropped
		}
		if p.acceptOp("=") {
			pr.Default = p.expr()
		}
		out = append(out, pr)
		if !p.acceptOp(",") {
			return out
		}
	}
	return out
}
