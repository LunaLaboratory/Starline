package pyast

// Walk calls fn for n and then, pre-order, for every node in its subtree.
// Statements and expressions are both visited. A nil node is skipped, so
// optional children can be walked unconditionally.
func Walk(n SpanNode, fn func(SpanNode)) {
	Visit(n, fn, nil)
}

// Visit is Walk with a second callback that runs after the subtree of a node
// has been traversed. The pair of callbacks is what lets a caller keep a stack
// of the nodes it is currently inside of, which Walk alone cannot express:
// "is this node a descendant of that one" is a question about the path, not
// about the flat pre-order sequence.
//
// enter may be nil. leave may be nil.
func Visit(n SpanNode, enter, leave func(SpanNode)) {
	if n == nil {
		return
	}
	if enter != nil {
		enter(n)
	}
	visitChildren(n, enter, leave)
	if leave != nil {
		leave(n)
	}
}

func visitChildren(n SpanNode, enter, leave func(SpanNode)) {
	switch t := n.(type) {
	case *File:
		visitList(t.Body, enter, leave)
	case *BinOp:
		Visit(t.Left, enter, leave)
		Visit(t.Right, enter, leave)
	case *Compare:
		Visit(t.Left, enter, leave)
		Visit(t.Right, enter, leave)
	case *Unary:
		Visit(t.Operand, enter, leave)
	case *Attr:
		Visit(t.Value, enter, leave)
	case *Subscript:
		Visit(t.Value, enter, leave)
		Visit(t.Index, enter, leave)
	case *Call:
		Visit(t.Func, enter, leave)
		for _, a := range t.Args {
			Visit(a.Value, enter, leave)
		}
	case *ListLiteral:
		visitExprList(t.Elts, enter, leave)
	case *TupleLiteral:
		visitExprList(t.Elts, enter, leave)
	case *SetLiteral:
		visitExprList(t.Elts, enter, leave)
	case *DictLiteral:
		for _, k := range t.Keys {
			Visit(k, enter, leave)
		}
		for _, v := range t.Values {
			Visit(v, enter, leave)
		}
	case *IfExp:
		Visit(t.Body, enter, leave)
		Visit(t.Test, enter, leave)
		Visit(t.Else, enter, leave)
	case *FuncDef:
		for _, d := range t.Decorators {
			Visit(d, enter, leave)
		}
		visitList(t.Body, enter, leave)
	case *Return:
		Visit(t.Value, enter, leave)
	case *ExprStmt:
		Visit(t.Value, enter, leave)
	case *AugAssign:
		Visit(t.Target, enter, leave)
		Visit(t.Value, enter, leave)
	case *Assign:
		for _, tg := range t.Targets {
			Visit(tg, enter, leave)
		}
		Visit(t.Value, enter, leave)
	case *If:
		Visit(t.Test, enter, leave)
		visitList(t.Body, enter, leave)
		visitList(t.Else, enter, leave)
	case *For:
		Visit(t.Target, enter, leave)
		Visit(t.Iter, enter, leave)
		visitList(t.Body, enter, leave)
		visitList(t.Else, enter, leave)
	case *While:
		Visit(t.Test, enter, leave)
		visitList(t.Body, enter, leave)
		visitList(t.Else, enter, leave)
	case *With:
		for _, it := range t.Items {
			Visit(it.Value, enter, leave)
			Visit(it.Target, enter, leave)
		}
		visitList(t.Body, enter, leave)
	case *Try:
		visitList(t.Body, enter, leave)
		for _, h := range t.Handlers {
			Visit(h.Type, enter, leave)
			visitList(h.Body, enter, leave)
		}
		visitList(t.Else, enter, leave)
		visitList(t.Finally, enter, leave)
	case *Raise:
		Visit(t.Exc, enter, leave)
		Visit(t.From, enter, leave)
	case *Assert:
		Visit(t.Test, enter, leave)
		Visit(t.Msg, enter, leave)
	case *Del:
		visitExprList(t.Targets, enter, leave)
	case *ClassDef:
		for _, b := range t.Bases {
			Visit(b, enter, leave)
		}
		visitList(t.Body, enter, leave)
	}
}

func visitList(list []Stmt, enter, leave func(SpanNode)) {
	for _, s := range list {
		Visit(s, enter, leave)
	}
}

func visitExprList(list []Expr, enter, leave func(SpanNode)) {
	for _, e := range list {
		Visit(e, enter, leave)
	}
}

// SubExprs returns every expression in the subtree rooted at n, n itself
// included when it is an expression. The order is pre-order, so an enclosing
// expression comes before the expressions inside it.
func SubExprs(n SpanNode) []Expr {
	var out []Expr
	Walk(n, func(s SpanNode) {
		if e, ok := s.(Expr); ok {
			out = append(out, e)
		}
	})
	return out
}

// Stmts returns every statement in the subtree rooted at n, n included when it
// is a statement.
func Stmts(n SpanNode) []Stmt {
	var out []Stmt
	Walk(n, func(s SpanNode) {
		if st, ok := s.(Stmt); ok {
			out = append(out, st)
		}
	})
	return out
}
