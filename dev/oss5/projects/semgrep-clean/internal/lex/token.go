// Package lex implements the tokenizer for the Python-like language subset
// that semgrepclean scans, and for the pattern language that is layered on
// top of it. Both share the same lexical rules; only the grammar above the
// tokens differs.
//
// The lexer is line oriented, because the language is indentation based:
// it produces NEWLINE, INDENT and DEDENT tokens the way a block structured
// language needs. Positions are 1-based line and byte column.
package lex

import "strconv"

// Kind classifies a token.
type Kind int

// Token kinds. Keywords are reported as Name; the grammar decides.
const (
	EOF Kind = iota
	Newline
	Indent
	Dedent
	Name
	Number
	String
	Op
)

// String renders a Kind for diagnostics.
func (k Kind) String() string {
	switch k {
	case EOF:
		return "end of input"
	case Newline:
		return "newline"
	case Indent:
		return "indent"
	case Dedent:
		return "dedent"
	case Name:
		return "name"
	case Number:
		return "number"
	case String:
		return "string"
	case Op:
		return "operator"
	}
	return "kind(" + strconv.Itoa(int(k)) + ")"
}

// Pos is a source position. Line and Col are 1-based; Col counts bytes from
// the start of the line. End is the byte offset just past the token.
type Pos struct {
	Line int
	Col  int
	End  int
}

// Token is one lexed token.
//
// For String, Text is the decoded value (escape sequences resolved unless the
// literal is raw) and Raw is the literal source text including quotes and any
// prefix. For every other kind Raw equals Text.
type Token struct {
	Kind Kind
	Text string
	Raw  string
	Pos
}

// Is reports whether the token has the given kind and text.
func (t Token) Is(kind Kind, text string) bool {
	return t.Kind == kind && t.Text == text
}

// Error is a lexical error with the position it was found at.
type Error struct {
	Line int
	Col  int
	Msg  string
}

// Error implements error. Output is ASCII only.
func (e *Error) Error() string {
	return "line " + strconv.Itoa(e.Line) + ", col " + strconv.Itoa(e.Col) + ": " + e.Msg
}

// Result holds the tokens of one source file and the errors found on the way.
// Tokens is never empty: it always ends with an EOF token. When Errors is not
// empty the token stream is still usable for recovery, but callers that need
// soundness must stop at the first error.
type Result struct {
	Tokens []Token
	Errors []*Error
}

// Failed reports whether the source did not lex.
func (r *Result) Failed() bool { return len(r.Errors) > 0 }
