package pattern

import (
	"sort"

	"lunalabs.projects/software/oss5/semgrepclean/internal/pyast"
)

// Bindings holds the metavariable bindings of one match. It is immutable from
// the outside: extending it produces a copy, so a failed branch of the search
// cannot leave a half-built binding behind.
type Bindings struct {
	names []string
	vals  map[string]pyast.Expr
}

// Get returns the expression bound to name.
func (b *Bindings) Get(name string) (pyast.Expr, bool) {
	if b == nil || b.vals == nil {
		return nil, false
	}
	e, ok := b.vals[name]
	return e, ok
}

// Names lists the bound metavariable names in the order they were bound.
func (b *Bindings) Names() []string {
	if b == nil {
		return nil
	}
	return b.names
}

// Text is the canonical text of the expression bound to name, or "" when the
// name is unbound. It is what a report shows for a metavariable.
func (b *Bindings) Text(name string) string {
	if e, ok := b.Get(name); ok {
		return pyast.Print(e)
	}
	return ""
}

// Line is the first line of the expression bound to name, or 0.
func (b *Bindings) Line(name string) int {
	if e, ok := b.Get(name); ok {
		return e.SpanOf().Line
	}
	return 0
}

func (b *Bindings) set(name string, e pyast.Expr) {
	if b.vals == nil {
		b.vals = make(map[string]pyast.Expr)
	}
	if _, dup := b.vals[name]; !dup {
		b.names = append(b.names, name)
	}
	b.vals[name] = e
}

func (b *Bindings) clone() *Bindings {
	if b == nil {
		return &Bindings{}
	}
	out := &Bindings{names: append([]string(nil), b.names...)}
	if len(b.vals) > 0 {
		out.vals = make(map[string]pyast.Expr, len(b.vals))
		for k, v := range b.vals {
			out.vals[k] = v
		}
	}
	return out
}

// Match reports whether pat matches node. On success it returns the bindings,
// extended with everything pat binds; on failure the input bindings are
// returned unchanged.
//
// The rules, in order of importance:
//
//   - a wildcard is not an expression pattern. Outside an argument list it
//     matches nothing, because "..." means "some arguments", not "anything".
//   - a metavariable matches exactly one expression, and the same name must
//     describe structurally equal expressions wherever it appears in one
//     pattern. Equality ignores spans but not literals: "$X == 1" does not
//     match "1 == 2", and neither does "$X + $X" match "1 + 2".
//   - a literal matches only an identical literal of the same kind, so a
//     string pattern matches 'x' and "x" but not "1", and "1" does not match
//     1.0.
func Match(pat Node, node pyast.Expr, b *Bindings) (*Bindings, bool) {
	if pat == nil || node == nil {
		return nil, false
	}
	switch p := pat.(type) {
	case *Wildcard:
		// Handled by matchArgs; on its own it is not a match.
		return nil, false
	case *MetaVar:
		if prev, ok := b.Get(p.Name); ok {
			if pyast.Equal(prev, node) {
				return b, true
			}
			return nil, false
		}
		nb := b.clone()
		nb.set(p.Name, node)
		return nb, true
	case *Ident:
		n, ok := node.(*pyast.Ident)
		return b, ok && n.Name == p.Name
	case *Lit:
		switch n := node.(type) {
		case *pyast.Num:
			if p.IsString || n.Lit != p.Text {
				return nil, false
			}
			return b, true
		case *pyast.Str:
			if !p.IsString || n.Value() != p.Text {
				return nil, false
			}
			return b, true
		}
		return nil, false
	case *Attr:
		n, ok := node.(*pyast.Attr)
		if !ok {
			return nil, false
		}
		// The receiver is matched before the name, so that the bindings come
		// out in the order the pattern spells them: "$X.$Y" binds $X first.
		nb, ok := Match(p.Value, n.Value, b)
		if !ok {
			return nil, false
		}
		return matchAttrName(p.Attr, n.Attr, nb)
	case *Call:
		n, ok := node.(*pyast.Call)
		if !ok {
			return nil, false
		}
		nb, ok := Match(p.Func, n.Func, b)
		if !ok {
			return nil, false
		}
		return matchArgs(p.Args, n.Args, nb)
	case *BinOp:
		n, ok := node.(*pyast.BinOp)
		if !ok || n.Op != p.Op {
			return nil, false
		}
		nb, ok := Match(p.Left, n.Left, b)
		if !ok {
			return nil, false
		}
		return Match(p.Right, n.Right, nb)
	case *Compare:
		n, ok := node.(*pyast.Compare)
		if !ok || n.Op != p.Op {
			return nil, false
		}
		nb, ok := Match(p.Left, n.Left, b)
		if !ok {
			return nil, false
		}
		return Match(p.Right, n.Right, nb)
	case *Unary:
		n, ok := node.(*pyast.Unary)
		if !ok || n.Op != p.Op {
			return nil, false
		}
		return Match(p.Operand, n.Operand, b)
	case *Subscript:
		n, ok := node.(*pyast.Subscript)
		if !ok {
			return nil, false
		}
		nb, ok := Match(p.Value, n.Value, b)
		if !ok {
			return nil, false
		}
		return Match(p.Index, n.Index, nb)
	case *TupleLit:
		n, ok := node.(*pyast.TupleLiteral)
		if !ok || len(n.Elts) != len(p.Elts) {
			return nil, false
		}
		return matchList(p.Elts, n.Elts, b)
	case *ListLit:
		n, ok := node.(*pyast.ListLiteral)
		if !ok || len(n.Elts) != len(p.Elts) {
			return nil, false
		}
		return matchList(p.Elts, n.Elts, b)
	case *SetLit:
		n, ok := node.(*pyast.SetLiteral)
		if !ok || len(n.Elts) != len(p.Elts) {
			return nil, false
		}
		return matchList(p.Elts, n.Elts, b)
	case *DictLit:
		n, ok := node.(*pyast.DictLiteral)
		if !ok || len(n.Keys) != len(p.Keys) {
			return nil, false
		}
		nb, ok := matchList(p.Keys, n.Keys, b)
		if !ok {
			return nil, false
		}
		return matchList(p.Values, n.Values, nb)
	case *IfExp:
		n, ok := node.(*pyast.IfExp)
		if !ok {
			return nil, false
		}
		nb, ok := Match(p.Body, n.Body, b)
		if !ok {
			return nil, false
		}
		nb, ok = Match(p.Test, n.Test, nb)
		if !ok {
			return nil, false
		}
		return Match(p.Else, n.Else, nb)
	}
	return nil, false
}

// matchAttrName matches the name after the dot. In the pattern it is an Ident
// that must be spelled the same way, or a metavariable that binds the name.
func matchAttrName(pat Node, name string, b *Bindings) (*Bindings, bool) {
	switch p := pat.(type) {
	case *Ident:
		return b, p.Name == name
	case *MetaVar:
		// The bound value has to be an expression, because a metavariable
		// always names one expression; the attribute name is bound as a
		// synthetic identifier, which is also how it is reported.
		id := &pyast.Ident{Name: name, Span: pyast.Span{Line: pat.Span().Line}}
		nb := b.clone()
		if prev, ok := nb.Get(p.Name); ok {
			return nb, pyast.Equal(prev, id)
		}
		nb.set(p.Name, id)
		return nb, true
	}
	return nil, false
}

func matchList(pat []Node, code []pyast.Expr, b *Bindings) (*Bindings, bool) {
	if len(pat) != len(code) {
		return nil, false
	}
	nb := b
	for i := range pat {
		var ok bool
		nb, ok = Match(pat[i], code[i], nb)
		if !ok {
			return nil, false
		}
	}
	return nb, true
}

// matchArgs matches a pattern argument list against the arguments of a call.
//
// A wildcard stands for zero or more whole arguments. The search is
// deterministic: each wildcard takes the shortest run of arguments that lets
// the rest of the pattern match, and the first overall success wins. So
// "f(..., x)" against f(a, b, x) binds the wildcard to (a, b), and
// "f($A, ..., $B)" binds $A and $B to the first and last arguments.
func matchArgs(pat []Node, args []pyast.Arg, b *Bindings) (*Bindings, bool) {
	if len(pat) == 0 {
		if len(args) == 0 {
			return b, true
		}
		return nil, false
	}
	if _, ok := pat[0].(*Wildcard); ok {
		for k := 0; k <= len(args); k++ {
			if nb, ok := matchArgs(pat[1:], args[k:], b); ok {
				return nb, true
			}
		}
		return nil, false
	}
	if len(args) == 0 {
		return nil, false
	}
	nb, ok := matchArg(pat[0], args[0], b)
	if !ok {
		return nil, false
	}
	return matchArgs(pat[1:], args[1:], nb)
}

// matchArg matches one pattern argument against one code argument.
func matchArg(pat Node, arg pyast.Arg, b *Bindings) (*Bindings, bool) {
	if kw, ok := pat.(*KwArg); ok {
		if arg.Name != kw.Name {
			return nil, false
		}
		return Match(kw.Value, arg.Value, b)
	}
	if _, ok := pat.(*Wildcard); ok {
		return b, true
	}
	// A pattern that is not a keyword argument matches a positional one. A
	// metavariable is one expression, so it does not stand for "name=value".
	if arg.Name != "" {
		return nil, false
	}
	return Match(pat, arg.Value, b)
}

// Site is one place in a file where a pattern matched.
type Site struct {
	StartLine int
	EndLine   int
	Bindings  *Bindings
}

// Find walks the file and returns every node the pattern matches at. An
// expression pattern is tried against every expression, a statement pattern
// against every statement, which is what makes "a.b(...)" report the call
// inside "x = a.b(...)".
//
// A match that sits inside another match is not reported on its own: the
// enclosing match already covers that code, and reporting both would count one
// piece of code twice. "Inside" is decided on the tree and not on the line
// numbers, so two calls written on one line stay two findings, while a call
// nested in another match is not.
func Find(f *pyast.File, p *Pattern) []Site {
	var out []Site
	var open pyast.SpanNode // the node of the match being walked over
	pyast.Visit(f, func(n pyast.SpanNode) {
		if open != nil {
			return
		}
		switch t := n.(type) {
		case pyast.Expr:
			if p.Kind != KindExpr {
				return
			}
			if nb, ok := Match(p.Expr, t, fresh()); ok {
				open = n
				out = append(out, site(t, nb))
			}
		case pyast.Stmt:
			if nb, ok := matchStmt(p, t, fresh()); ok {
				open = n
				out = append(out, site(t, nb))
			}
		}
	}, func(n pyast.SpanNode) {
		if n == open {
			open = nil
		}
	})
	sortSites(out)
	return out
}

func site(n pyast.SpanNode, b *Bindings) Site {
	sp := n.SpanOf()
	return Site{StartLine: sp.Line, EndLine: sp.EndLine, Bindings: b}
}

// fresh returns an empty binding set, so that a site that binds nothing still
// carries a usable value instead of nil.
func fresh() *Bindings { return &Bindings{} }

// sortSites puts the sites in walk order: by the first line, then by the last,
// and stably, so that two sites on one line keep the order they were found in.
func sortSites(sites []Site) {
	sort.SliceStable(sites, func(i, j int) bool {
		if sites[i].StartLine != sites[j].StartLine {
			return sites[i].StartLine < sites[j].StartLine
		}
		return sites[i].EndLine < sites[j].EndLine
	})
}

func matchStmt(p *Pattern, s pyast.Stmt, b *Bindings) (*Bindings, bool) {
	switch p.Kind {
	case KindAssign:
		a, ok := s.(*pyast.Assign)
		if !ok || a.Value == nil || len(a.Targets) != len(p.Targets) {
			return nil, false
		}
		nb := b
		for i := range p.Targets {
			var ok bool
			nb, ok = Match(p.Targets[i], a.Targets[i], nb)
			if !ok {
				return nil, false
			}
		}
		return Match(p.Value, a.Value, nb)
	case KindReturn:
		r, ok := s.(*pyast.Return)
		if !ok || r.Value == nil {
			return nil, false
		}
		return Match(p.Value, r.Value, b)
	}
	return nil, false
}
