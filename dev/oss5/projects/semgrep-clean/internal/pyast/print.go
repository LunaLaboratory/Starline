package pyast

import (
	"fmt"
	"strconv"
	"strings"
)

// Print renders an expression as canonical ASCII text. It is used for
// metavariable values in a report and as the identity of an expression in the
// taint layer, so it must be deterministic and must not depend on spans.
// String literals are quoted with a variant of strconv.Quote that escapes
// everything outside printable ASCII, because the output of this tool is
// always ASCII.
func Print(e Expr) string {
	var sb strings.Builder
	printExpr(&sb, e)
	return sb.String()
}

func printExpr(sb *strings.Builder, e Expr) {
	switch t := e.(type) {
	case nil:
		sb.WriteString("<nil>")
	case *Ident:
		sb.WriteString(t.Name)
	case *Num:
		sb.WriteString(t.Lit)
	case *Str:
		sb.WriteString(quoteASCII(t.Value()))
	case *BinOp:
		r := binRank(t)
		printOperand(sb, t.Left, binRank(t.Left) < r || (r == powRank && binRank(t.Left) == r))
		sb.WriteByte(' ')
		sb.WriteString(t.Op)
		sb.WriteByte(' ')
		printOperand(sb, t.Right, binRank(t.Right) < r || (r != powRank && binRank(t.Right) == r))
	case *Compare:
		printOperand(sb, t.Left, binRank(t.Left) < cmpRank)
		sb.WriteByte(' ')
		sb.WriteString(t.Op)
		sb.WriteByte(' ')
		printOperand(sb, t.Right, binRank(t.Right) < cmpRank)
	case *Unary:
		sb.WriteString(t.Op)
		// "not x" needs a space, "-x" must not have one.
		if isWordOp(t.Op) {
			sb.WriteByte(' ')
		}
		printOperand(sb, t.Operand, binRank(t.Operand) <= binRank(t))
	case *Attr:
		printOperand(sb, t.Value, t.Value != nil && binRank(t.Value) < attrRank)
		sb.WriteByte('.')
		sb.WriteString(t.Attr)
	case *Subscript:
		printOperand(sb, t.Value, t.Value != nil && binRank(t.Value) < attrRank)
		sb.WriteByte('[')
		printExpr(sb, t.Index)
		sb.WriteByte(']')
	case *Call:
		printExpr(sb, t.Func)
		sb.WriteByte('(')
		for i, a := range t.Args {
			if i > 0 {
				sb.WriteString(", ")
			}
			switch a.Star {
			case StarOne:
				sb.WriteByte('*')
			case StarTwo:
				sb.WriteString("**")
			}
			if a.Name != "" {
				sb.WriteString(a.Name)
				sb.WriteString("=")
			}
			printExpr(sb, a.Value)
		}
		sb.WriteByte(')')
	case *ListLiteral:
		printElts(sb, "[", "]", t.Elts)
	case *TupleLiteral:
		if len(t.Elts) == 1 {
			sb.WriteByte('(')
			printExpr(sb, t.Elts[0])
			sb.WriteString(",)")
			return
		}
		printElts(sb, "(", ")", t.Elts)
	case *SetLiteral:
		printElts(sb, "{", "}", t.Elts)
	case *DictLiteral:
		sb.WriteByte('{')
		for i := range t.Keys {
			if i > 0 {
				sb.WriteString(", ")
			}
			printExpr(sb, t.Keys[i])
			sb.WriteString(": ")
			printExpr(sb, t.Values[i])
		}
		sb.WriteByte('}')
	case *IfExp:
		printExpr(sb, t.Body)
		sb.WriteString(" if ")
		printExpr(sb, t.Test)
		sb.WriteString(" else ")
		printExpr(sb, t.Else)
	case *Ellipsis:
		sb.WriteString("...")
	default:
		sb.WriteString("<expr>")
	}
}

func printElts(sb *strings.Builder, open, close string, elts []Expr) {
	sb.WriteString(open)
	for i, e := range elts {
		if i > 0 {
			sb.WriteString(", ")
		}
		printExpr(sb, e)
	}
	sb.WriteString(close)
}

func printOperand(sb *strings.Builder, e Expr, paren bool) {
	if paren {
		sb.WriteByte('(')
		printExpr(sb, e)
		sb.WriteByte(')')
		return
	}
	printExpr(sb, e)
}

// Operator ranks, following Python's precedence table. A node that binds
// looser than its parent needs parentheses when printed as an operand.
const (
	ternaryRank = 1
	orRank      = 2
	andRank     = 3
	notRank     = 4
	cmpRank     = 5
	borRank     = 6
	bxorRank    = 7
	bandRank    = 8
	shiftRank   = 9
	addRank     = 10
	mulRank     = 11
	unaryRank   = 12
	powRank     = 13
	attrRank    = 14
)

func binRank(e Expr) int {
	switch t := e.(type) {
	case *BinOp:
		switch t.Op {
		case "or":
			return orRank
		case "and":
			return andRank
		case "|":
			return borRank
		case "^":
			return bxorRank
		case "&":
			return bandRank
		case "<<", ">>":
			return shiftRank
		case "+", "-":
			return addRank
		case "*", "/", "//", "%", "@":
			return mulRank
		case "**":
			return powRank
		}
	case *Compare:
		return cmpRank
	case *IfExp:
		return ternaryRank
	case *Unary:
		if t.Op == "not" {
			return notRank
		}
		return unaryRank
	}
	// Anything that is not one of the compound forms (an atom, a call, an
	// attribute) binds tighter than every operator.
	return attrRank
}

func isWordOp(op string) bool { return op == "not" }

// quoteASCII quotes s and escapes every rune outside printable ASCII.
func quoteASCII(s string) string {
	var sb strings.Builder
	sb.WriteByte('"')
	for _, r := range s {
		switch {
		case r == '"':
			sb.WriteString("\\\"")
		case r == '\\':
			sb.WriteString("\\\\")
		case r >= 0x20 && r <= 0x7e:
			sb.WriteRune(r)
		case r <= 0xffff:
			fmt.Fprintf(&sb, "\\u%04x", r)
		default:
			fmt.Fprintf(&sb, "\\U%08x", r)
		}
	}
	sb.WriteByte('"')
	return sb.String()
}

// PrintStmt renders a statement as one line of canonical ASCII text. It is a
// debugging aid; the reporters print real source lines instead.
func PrintStmt(s Stmt) string {
	var sb strings.Builder
	switch t := s.(type) {
	case *Assign:
		for i, tg := range t.Targets {
			if i > 0 {
				sb.WriteString(" = ")
			}
			printExpr(&sb, tg)
		}
		sb.WriteString(" = ")
		printExpr(&sb, t.Value)
	case *AugAssign:
		printExpr(&sb, t.Target)
		sb.WriteByte(' ')
		sb.WriteString(t.Op)
		sb.WriteByte(' ')
		printExpr(&sb, t.Value)
	case *ExprStmt:
		printExpr(&sb, t.Value)
	case *Return:
		sb.WriteString("return")
		if t.Value != nil {
			sb.WriteByte(' ')
			printExpr(&sb, t.Value)
		}
	case *FuncDef:
		sb.WriteString("def ")
		sb.WriteString(t.Name)
		sb.WriteByte('(')
		for i, p := range t.Params {
			if i > 0 {
				sb.WriteString(", ")
			}
			sb.WriteString(p.Name)
		}
		sb.WriteString("):")
	case *If:
		sb.WriteString("if ")
		printExpr(&sb, t.Test)
		sb.WriteByte(':')
	case *For:
		sb.WriteString("for ")
		printExpr(&sb, t.Target)
		sb.WriteString(" in ")
		printExpr(&sb, t.Iter)
		sb.WriteByte(':')
	case *While:
		sb.WriteString("while ")
		printExpr(&sb, t.Test)
		sb.WriteByte(':')
	case *ClassDef:
		sb.WriteString("class ")
		sb.WriteString(t.Name)
		sb.WriteByte(':')
	case *Simple:
		sb.WriteString(t.Kind)
	case *Import:
		sb.WriteString("import ")
		sb.WriteString(strings.Join(t.Names, ", "))
	case *ImportFrom:
		sb.WriteString("from ")
		sb.WriteString(t.Module)
		sb.WriteString(" import ")
		sb.WriteString(strings.Join(t.Names, ", "))
	default:
		sb.WriteString("<stmt ")
		sb.WriteString(strconv.Quote(fmt.Sprintf("%T", s)))
		sb.WriteByte('>')
	}
	return sb.String()
}
