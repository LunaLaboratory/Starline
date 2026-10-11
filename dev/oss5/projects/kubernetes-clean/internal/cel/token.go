// Package cel implements a tiny expression evaluator for a subset of CEL
// (Common Expression Language).
//
// Supported grammar (deliberately small):
//
//	expr    = or
//	or      = and ("||" and)*
//	and     = cmp ("&&" cmp)*
//	cmp     = add (("=="|"!="|"<"|"<="|">"|">=") add)?   // non-associative
//	add     = mul (("+"|"-") mul)*
//	mul     = unary (("*"|"/"|"%") unary)*
//	unary   = ("!"|"-") unary | postfix
//	postfix = primary ("." IDENT | "[" expr "]")*
//	primary = NUMBER | STRING | "true" | "false" | "nil"
//	        | IDENT | "(" expr ")" | IDENT "(" args ")"
//
// Built-in functions: len(x), has(x.y), startsWith(a, b). Field access and
// has() work on JSON-like values (map[string]any / []any / scalars).
//
// This package is a clean-room implementation for learning. It is not
// cel-go, imports nothing, and implements only the subset above.
package cel

import (
	"fmt"
	"strings"
	"unicode"
	"unicode/utf8"
)

// tokenType classifies lexer tokens.
type tokenType int

const (
	tokEOF tokenType = iota
	tokNumber
	tokString
	tokIdent
	tokOp
)

// token is one lexeme.
type token struct {
	typ tokenType
	// text is the literal text: the number/ident body, the decoded string
	// value, or the operator.
	text string
	pos  int // byte offset in the source
}

func (t token) String() string {
	switch t.typ {
	case tokEOF:
		return "end of input"
	case tokString:
		return fmt.Sprintf("string %q", t.text)
	default:
		return fmt.Sprintf("%q", t.text)
	}
}

// isIdentStart reports whether r can start an identifier.
func isIdentStart(r rune) bool {
	return r == '_' || unicode.IsLetter(r)
}

// isIdentPart reports whether r can continue an identifier.
func isIdentPart(r rune) bool {
	return r == '_' || unicode.IsLetter(r) || unicode.IsDigit(r)
}

// tokenize splits src into tokens. String literals support \" \\ \n \t
// escapes; unknown escapes are errors.
func tokenize(src string) ([]token, error) {
	var out []token
	i := 0
	for i < len(src) {
		r, size := utf8.DecodeRuneInString(src[i:])
		switch {
		case r == ' ' || r == '\t' || r == '\n' || r == '\r':
			i += size
		case r == '"' || r == '\'':
			s, n, err := scanString(src[i:])
			if err != nil {
				return nil, err
			}
			out = append(out, token{typ: tokString, text: s, pos: i})
			i += n
		case unicode.IsDigit(r):
			j := i
			for j < len(src) {
				rj, sj := utf8.DecodeRuneInString(src[j:])
				if !unicode.IsDigit(rj) && rj != '.' && rj != 'e' && rj != 'E' &&
					rj != '+' && rj != '-' {
					break
				}
				// A sign is only part of the number in exponent form.
				if (rj == '+' || rj == '-') && j > i && src[j-1] != 'e' && src[j-1] != 'E' {
					break
				}
				j += sj
			}
			out = append(out, token{typ: tokNumber, text: src[i:j], pos: i})
			i = j
		case isIdentStart(r):
			j := i
			for j < len(src) {
				rj, sj := utf8.DecodeRuneInString(src[j:])
				if !isIdentPart(rj) {
					break
				}
				j += sj
			}
			out = append(out, token{typ: tokIdent, text: src[i:j], pos: i})
			i = j
		default:
			op, n := scanOperator(src[i:])
			if n == 0 {
				return nil, fmt.Errorf("cel: unexpected character %q at offset %d", r, i)
			}
			out = append(out, token{typ: tokOp, text: op, pos: i})
			i += n
		}
	}
	out = append(out, token{typ: tokEOF, pos: i})
	return out, nil
}

// scanOperator matches the longest known operator at the start of src.
func scanOperator(src string) (string, int) {
	// Two-character operators first so they win over their prefixes.
	for _, op := range []string{"==", "!=", "<=", ">=", "&&", "||"} {
		if strings.HasPrefix(src, op) {
			return op, len(op)
		}
	}
	for _, op := range []string{"+", "-", "*", "/", "%", "<", ">", "!", "(", ")", "[", "]", ".", ","} {
		if strings.HasPrefix(src, op) {
			return op, len(op)
		}
	}
	return "", 0
}

// scanString decodes the string literal at the start of src and returns
// its value plus the number of bytes consumed (including quotes).
func scanString(src string) (string, int, error) {
	quote := src[0]
	var b strings.Builder
	for i := 1; i < len(src); i++ {
		switch src[i] {
		case '\\':
			if i+1 >= len(src) {
				return "", 0, fmt.Errorf("cel: unterminated escape")
			}
			i++
			switch src[i] {
			case 'n':
				b.WriteByte('\n')
			case 't':
				b.WriteByte('\t')
			case 'r':
				b.WriteByte('\r')
			case '"', '\'', '\\', '/':
				b.WriteByte(src[i])
			default:
				return "", 0, fmt.Errorf("cel: unknown escape \\%c", src[i])
			}
		case quote:
			return b.String(), i + 1, nil
		default:
			b.WriteByte(src[i])
		}
	}
	return "", 0, fmt.Errorf("cel: unterminated string literal")
}
