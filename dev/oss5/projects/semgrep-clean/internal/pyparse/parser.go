// Package pyparse turns the Python-like source of the supported subset into a
// pyast tree. It is a hand written recursive descent parser: one error per run
// (the parser stops at the first error, because guessing what a broken file
// meant produces misleading findings), with the position of the offending
// token.
//
// The same parser reads a pattern: identifiers that start with '$' and the
// "..." literal survive into the tree, and the pattern layer interprets them.
package pyparse

import (
	"fmt"

	"lunalabs.projects/software/oss5/semgrepclean/internal/lex"
	"lunalabs.projects/software/oss5/semgrepclean/internal/pyast"
)

// Error is a parse error with the position of the token that caused it.
type Error struct {
	Line int
	Col  int
	Msg  string
}

// Error implements error. Output is ASCII only.
func (e *Error) Error() string {
	return fmt.Sprintf("line %d, col %d: %s", e.Line, e.Col, e.Msg)
}

// Result is one parse of one source file. File is nil when there are errors.
type Result struct {
	File   *pyast.File
	Errors []*Error
}

// Failed reports whether the source did not parse.
func (r *Result) Failed() bool { return len(r.Errors) > 0 }

// lastLine is the line of the last real token, so the span of an empty file
// with a trailing newline still reports the line before it.
func lastLine(toks []lex.Token) int {
	for i := len(toks) - 1; i >= 0; i-- {
		if toks[i].Kind != lex.EOF {
			return toks[i].Line
		}
	}
	return 1
}

// Parse tokenizes and parses src. A lexical error is reported as a parse
// error and no tree is produced.
func Parse(path, src string) *Result {
	lr := lex.Lex(src)
	if lr.Failed() {
		out := &Result{}
		for _, e := range lr.Errors {
			out.Errors = append(out.Errors, &Error{Line: e.Line, Col: e.Col, Msg: e.Msg})
		}
		return out
	}
	p := &parser{toks: lr.Tokens, lastLine: 1}
	f := &pyast.File{Path: path, Span: pyast.Span{Line: 1, Col: 1, EndLine: lastLine(lr.Tokens)}}
	f.Body = p.parseBody()
	if p.failed() {
		return &Result{Errors: p.errs}
	}
	return &Result{File: f}
}

type parser struct {
	toks     []lex.Token
	pos      int
	lastLine int
	errs     []*Error
	bail     bool
	noCmpIn  bool
	decor    []pyast.Expr
}

func (p *parser) failed() bool { return p.bail }

// --- token helpers -----------------------------------------------------

func (p *parser) cur() lex.Token { return p.toks[p.pos] }

func (p *parser) peek(n int) lex.Token {
	if i := p.pos + n; i < len(p.toks) {
		return p.toks[i]
	}
	return p.toks[len(p.toks)-1]
}

// advance consumes and returns the current token. The EOF token is never
// consumed, so cur() is always valid.
func (p *parser) advance() lex.Token {
	t := p.toks[p.pos]
	if t.Kind != lex.EOF {
		p.pos++
	}
	p.lastLine = t.Line
	return t
}

func (p *parser) prev() lex.Token {
	if p.pos > 0 {
		return p.toks[p.pos-1]
	}
	return p.toks[0]
}

func (p *parser) errorf(t lex.Token, format string, args ...any) {
	p.errs = append(p.errs, &Error{Line: t.Line, Col: t.Col, Msg: fmt.Sprintf(format, args...)})
	p.bail = true
}

func (p *parser) acceptOp(text string) bool {
	if t := p.cur(); t.Kind == lex.Op && t.Text == text {
		p.advance()
		return true
	}
	return false
}

func (p *parser) acceptName(text string) bool {
	if t := p.cur(); t.Kind == lex.Name && t.Text == text {
		p.advance()
		return true
	}
	return false
}

func (p *parser) acceptOps(list []string) (string, bool) {
	t := p.cur()
	if t.Kind != lex.Op && t.Kind != lex.Name {
		return "", false
	}
	for _, op := range list {
		if t.Text == op {
			p.advance()
			return op, true
		}
	}
	return "", false
}

func (p *parser) expectOp(text string) {
	if p.acceptOp(text) {
		return
	}
	p.errorf(p.cur(), "expected %q, found %s", text, describe(p.cur()))
}

func (p *parser) expectName(text string) {
	if p.acceptName(text) {
		return
	}
	p.errorf(p.cur(), "expected %q, found %s", text, describe(p.cur()))
}

// atStmtEnd reports whether the current token terminates a simple statement.
func (p *parser) atStmtEnd() bool {
	t := p.cur()
	if t.Kind == lex.Newline || t.Kind == lex.EOF || t.Kind == lex.Dedent {
		return true
	}
	return t.Kind == lex.Op && t.Text == ";"
}

// --- span helpers ------------------------------------------------------

func single(t lex.Token) pyast.Span {
	return pyast.Span{Line: t.Line, Col: t.Col, EndLine: t.Line}
}

// spanFrom starts at the given expression and ends at the last consumed
// token, which is how every left-recursive node gets its span.
func (p *parser) spanFrom(e pyast.Expr) pyast.Span {
	s := e.SpanOf()
	return pyast.Span{Line: s.Line, Col: s.Col, EndLine: p.lastLine}
}

// spanBetween starts at the given expression and ends at the given token.
func spanBetween(e pyast.Expr, t lex.Token) pyast.Span {
	s := e.SpanOf()
	return pyast.Span{Line: s.Line, Col: s.Col, EndLine: t.Line}
}

func augOp(text string) bool {
	switch text {
	case "+=", "-=", "*=", "/=", "//=", "%=", "**=", ">>=", "<<=", "&=", "|=", "^=", "@=":
		return true
	}
	return false
}

// --- file and statements ----------------------------------------------

func (p *parser) parseBody() []pyast.Stmt {
	var out []pyast.Stmt
	for !p.failed() {
		t := p.cur()
		switch {
		case t.Kind == lex.EOF, t.Kind == lex.Dedent:
			return out
		case t.Kind == lex.Newline:
			p.advance()
			continue
		case t.Kind == lex.Op && t.Text == "@":
			p.decor = append(p.decor, p.decorator())
			continue
		}
		out = append(out, p.parseStmtLine()...)
	}
	return out
}

// decorator parses "@expr" and the newline that ends it.
func (p *parser) decorator() pyast.Expr {
	p.advance()
	e := p.expr()
	if p.cur().Kind == lex.Newline {
		p.advance()
	}
	return e
}

func (p *parser) parseStmtLine() []pyast.Stmt {
	t := p.cur()
	if t.Kind == lex.Name {
		switch t.Text {
		case "def", "class", "if", "elif", "for", "while", "try", "with", "async":
			if s := p.compound(); s != nil {
				return []pyast.Stmt{s}
			}
			return nil
		case "else", "except", "finally":
			p.errorf(t, "unexpected %q", t.Text)
			return nil
		}
	}
	return p.simpleLine()
}

// compound parses a statement that owns a block.
func (p *parser) compound() pyast.Stmt {
	t := p.cur()
	switch t.Text {
	case "def":
		return p.funcDef()
	case "class":
		return p.classDef()
	case "if", "elif":
		return p.ifStmt()
	case "for":
		return p.forStmt()
	case "while":
		return p.whileStmt()
	case "try":
		return p.tryStmt()
	case "with":
		return p.withStmt()
	case "async":
		p.advance()
		return p.parseStmtLine2()
	}
	p.errorf(t, "unexpected %q", t.Text)
	return nil
}

// parseStmtLine2 is the tail of compound(): the keyword after "async". It is
// separate so that the recursion stays obvious.
func (p *parser) parseStmtLine2() pyast.Stmt {
	if t := p.cur(); t.Kind != lex.Name {
		p.errorf(t, "expected def, for or with after 'async', found %s", describe(t))
		return nil
	}
	switch p.cur().Text {
	case "def", "for", "with":
		return p.compound()
	}
	p.errorf(p.cur(), "expected def, for or with after 'async', found %q", p.cur().Text)
	return nil
}

func (p *parser) parseSuite() []pyast.Stmt {
	// A block starts on the next line, so the newline that ends the header
	// has to be consumed before the INDENT can be seen.
	sawNewline := false
	if p.cur().Kind == lex.Newline {
		p.advance()
		sawNewline = true
	}
	if p.cur().Kind != lex.Indent {
		if sawNewline {
			p.errorf(p.cur(), "expected an indented block, found %s", describe(p.cur()))
			return nil
		}
		// One-line body: "if x: return y".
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
	p.advance()
	body := p.parseBody()
	if p.cur().Kind == lex.Dedent {
		// The dedent is not part of the block it closes, so it must not
		// stretch the span of the statement that owns the block.
		last := p.lastLine
		p.advance()
		p.lastLine = last
	}
	return body
}

// endLine consumes the newline that closes a simple statement.
func (p *parser) endLine() {
	switch t := p.cur(); {
	case t.Kind == lex.Newline:
		p.advance()
	case t.Kind == lex.EOF, t.Kind == lex.Dedent:
	default:
		p.errorf(t, "expected the end of the statement, found %s", describe(t))
	}
}
