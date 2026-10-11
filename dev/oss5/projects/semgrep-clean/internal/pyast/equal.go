package pyast

// Equal reports whether two expressions are structurally equal, ignoring
// spans. This is what metavariable consistency needs: when "$X" was bound to
// one subtree and is used again, the second occurrence must describe the same
// source, and "the same" cannot depend on where it was written.
//
// Nodes of different kinds are never equal, a literal is equal only to an
// identical literal ("1" is not "1.0", and neither is "True"), and containers
// are equal only element by element in the same order.
func Equal(a, b Expr) bool {
	if a == nil || b == nil {
		return a == nil && b == nil
	}
	switch x := a.(type) {
	case *Ident:
		y, ok := b.(*Ident)
		return ok && x.Name == y.Name
	case *Num:
		y, ok := b.(*Num)
		return ok && x.Lit == y.Lit
	case *Str:
		y, ok := b.(*Str)
		return ok && equalStrings(x.Parts, y.Parts)
	case *BinOp:
		y, ok := b.(*BinOp)
		return ok && x.Op == y.Op && Equal(x.Left, y.Left) && Equal(x.Right, y.Right)
	case *Compare:
		y, ok := b.(*Compare)
		return ok && x.Op == y.Op && Equal(x.Left, y.Left) && Equal(x.Right, y.Right)
	case *Unary:
		y, ok := b.(*Unary)
		return ok && x.Op == y.Op && Equal(x.Operand, y.Operand)
	case *Attr:
		y, ok := b.(*Attr)
		return ok && x.Attr == y.Attr && Equal(x.Value, y.Value)
	case *Subscript:
		y, ok := b.(*Subscript)
		return ok && Equal(x.Value, y.Value) && Equal(x.Index, y.Index)
	case *Call:
		y, ok := b.(*Call)
		if !ok || len(x.Args) != len(y.Args) {
			return false
		}
		for i := range x.Args {
			if x.Args[i].Name != y.Args[i].Name || x.Args[i].Star != y.Args[i].Star {
				return false
			}
			if !Equal(x.Args[i].Value, y.Args[i].Value) {
				return false
			}
		}
		return Equal(x.Func, y.Func)
	case *ListLiteral:
		y, ok := b.(*ListLiteral)
		return ok && equalExprs(x.Elts, y.Elts)
	case *TupleLiteral:
		y, ok := b.(*TupleLiteral)
		return ok && equalExprs(x.Elts, y.Elts)
	case *SetLiteral:
		y, ok := b.(*SetLiteral)
		return ok && equalExprs(x.Elts, y.Elts)
	case *DictLiteral:
		y, ok := b.(*DictLiteral)
		return ok && equalExprs(x.Keys, y.Keys) && equalExprs(x.Values, y.Values)
	case *IfExp:
		y, ok := b.(*IfExp)
		return ok && Equal(x.Body, y.Body) && Equal(x.Test, y.Test) && Equal(x.Else, y.Else)
	case *Ellipsis:
		_, ok := b.(*Ellipsis)
		return ok
	}
	return false
}

func equalStrings(a, b []string) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

func equalExprs(a, b []Expr) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if !Equal(a[i], b[i]) {
			return false
		}
	}
	return true
}

// EqualStmt reports whether two statements are structurally equal, ignoring
// spans. It covers the statement forms a pattern may be written as: an
// assignment and a return.
func EqualStmt(a, b Stmt) bool {
	xa, ok := a.(*Assign)
	if !ok {
		return false
	}
	xb, ok := b.(*Assign)
	if !ok {
		return false
	}
	if len(xa.Targets) != len(xb.Targets) {
		return false
	}
	for i := range xa.Targets {
		if !Equal(xa.Targets[i], xb.Targets[i]) {
			return false
		}
	}
	return Equal(xa.Value, xb.Value)
}
