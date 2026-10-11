package lex

import (
	"strconv"
	"strings"
)

type lexer struct {
	src       string
	pos       int
	line      int
	lineStart int
	toks      []Token
	errs      []*Error
	indents   []int
	depth     int // open bracket count
	atStart   bool
	written   int // real tokens emitted on the current logical line
}

// Lex tokenizes src. The result always carries a trailing EOF token; use
// Failed() to decide whether the source is usable.
func Lex(src string) *Result {
	l := &lexer{src: src, line: 1, lineStart: 0, indents: []int{0}, atStart: true}
	l.run()
	return &Result{Tokens: l.toks, Errors: l.errs}
}

func (l *lexer) run() {
	src := l.src
	for l.pos < len(src) {
		if l.atStart && l.depth == 0 {
			if l.skipBlankLine() {
				continue
			}
			if !l.handleIndent() {
				break
			}
			l.atStart = false
		}
		c := int(src[l.pos])
		switch {
		case c == ' ' || c == '\t' || c == '\f':
			l.pos++
		case c == '\\' && (l.at(1) == '\n' || l.at(1) == '\r'):
			l.pos++
			l.eatNewline()
		case c == '#':
			for l.pos < len(src) && src[l.pos] != '\n' {
				l.pos++
			}
		case c == '\n' || c == '\r':
			if l.depth > 0 {
				l.eatNewline()
				continue
			}
			l.emitNewline()
			l.eatNewline()
			l.atStart = true
		case isDigit(c) || (c == '.' && isDigit(l.at(1))):
			l.lexNumber()
		case c == '"' || c == '\'':
			l.lexString("")
		case isIdentStart(c) || c == '$':
			l.lexNameOrString()
		default:
			if !l.lexOp() {
				l.addErr(l.line, l.colOf(l.pos), "unexpected character "+strconv.QuoteRune(rune(c)))
				l.finish()
				return
			}
		}
	}
	l.finish()
}

// --- low level helpers -------------------------------------------------

func (l *lexer) cur() int {
	if l.pos < len(l.src) {
		return int(l.src[l.pos])
	}
	return -1
}

// at returns the byte at pos+off, or -1.
func (l *lexer) at(off int) int {
	if p := l.pos + off; p < len(l.src) && p >= 0 {
		return int(l.src[p])
	}
	return -1
}

func (l *lexer) colOf(pos int) int {
	c := pos - l.lineStart + 1
	if c < 1 {
		c = 1
	}
	return c
}

func (l *lexer) addErr(line, col int, msg string) {
	l.errs = append(l.errs, &Error{Line: line, Col: col, Msg: msg})
}

// eatNewline consumes a newline (\n, \r\n or a lone \r) and updates the line
// counters.
func (l *lexer) eatNewline() {
	if l.pos >= len(l.src) {
		return
	}
	if l.src[l.pos] == '\r' {
		l.pos++
		if l.pos < len(l.src) && l.src[l.pos] == '\n' {
			l.pos++
		}
	} else if l.src[l.pos] == '\n' {
		l.pos++
	} else {
		return
	}
	l.line++
	l.lineStart = l.pos
}

func (l *lexer) emit(kind Kind, text string, start int) {
	l.toks = append(l.toks, Token{
		Kind: kind,
		Text: text,
		Raw:  l.src[start:l.pos],
		Pos:  Pos{Line: l.line, Col: l.colOf(start), End: l.pos},
	})
	if kind == Name || kind == Number || kind == String || kind == Op {
		l.written++
	}
}

// emitNewline closes the logical line if it carries any token.
func (l *lexer) emitNewline() {
	if l.written == 0 {
		return
	}
	l.toks = append(l.toks, Token{
		Kind: Newline,
		Text: "\n",
		Pos:  Pos{Line: l.line, Col: l.colOf(l.pos), End: l.pos},
	})
	l.written = 0
}

func (l *lexer) finish() {
	if l.depth > 0 {
		l.addErr(l.line, l.colOf(l.pos), "unexpected end of input: unclosed bracket")
	}
	l.emitNewline()
	for range l.indents[1:] {
		l.toks = append(l.toks, Token{Kind: Dedent, Text: "", Pos: Pos{Line: l.line, Col: 1, End: l.pos}})
	}
	l.toks = append(l.toks, Token{Kind: EOF, Text: "", Pos: Pos{Line: l.line, Col: 1, End: l.pos}})
}

// --- indentation -------------------------------------------------------

// skipBlankLine consumes a line that holds no code (blank or comment only).
// It reports whether it did. It is only called at a logical line start.
func (l *lexer) skipBlankLine() bool {
	p := l.pos
	for p < len(l.src) && (l.src[p] == ' ' || l.src[p] == '\t' || l.src[p] == '\f' || l.src[p] == '\r') {
		p++
	}
	if p >= len(l.src) || l.src[p] == '\n' || l.src[p] == '#' {
		l.pos = p
		for l.pos < len(l.src) && l.src[l.pos] != '\n' {
			l.pos++
		}
		l.eatNewline()
		return true
	}
	return false
}

// handleIndent measures the indentation of the line that starts at l.pos and
// emits INDENT or DEDENT tokens. It reports false on an inconsistent level,
// which ends the scan.
func (l *lexer) handleIndent() bool {
	start := l.pos
	width := 0
	for l.pos < len(l.src) {
		switch l.src[l.pos] {
		case ' ':
			width++
			l.pos++
		case '\t':
			width += 8 - width%8
			l.pos++
		case '\f':
			l.pos++
		default:
			goto done
		}
	}
done:
	top := l.indents[len(l.indents)-1]
	if width > top {
		l.indents = append(l.indents, width)
		l.toks = append(l.toks, Token{Kind: Indent, Text: "", Pos: Pos{Line: l.line, Col: l.colOf(start), End: l.pos}})
		return true
	}
	for width < top {
		l.indents = l.indents[:len(l.indents)-1]
		top = l.indents[len(l.indents)-1]
		l.toks = append(l.toks, Token{Kind: Dedent, Text: "", Pos: Pos{Line: l.line, Col: l.colOf(start), End: l.pos}})
	}
	if width != top {
		l.addErr(l.line, width+1, "indentation does not match any outer level")
		l.finish()
		return false
	}
	return true
}

// --- numbers -----------------------------------------------------------

func (l *lexer) lexNumber() {
	start := l.pos
	src := l.src
	if src[l.pos] == '0' && l.pos+1 < len(src) {
		switch src[l.pos+1] {
		case 'x', 'X':
			l.pos += 2
			for isHex(l.cur()) || l.cur() == '_' {
				l.pos++
			}
			l.emit(Number, src[start:l.pos], start)
			return
		case 'o', 'O', 'b', 'B':
			l.pos += 2
			for isDigit(l.cur()) || l.cur() == '_' {
				l.pos++
			}
			l.emit(Number, src[start:l.pos], start)
			return
		}
	}
	for isDigit(l.cur()) || l.cur() == '_' {
		l.pos++
	}
	if l.cur() == '.' {
		l.pos++
		for isDigit(l.cur()) || l.cur() == '_' {
			l.pos++
		}
	}
	if l.cur() == 'e' || l.cur() == 'E' {
		save := l.pos
		l.pos++
		if l.cur() == '+' || l.cur() == '-' {
			l.pos++
		}
		if isDigit(l.cur()) {
			for isDigit(l.cur()) || l.cur() == '_' {
				l.pos++
			}
		} else {
			l.pos = save
		}
	}
	l.emit(Number, src[start:l.pos], start)
}

// --- names, metavariables and strings ----------------------------------

func (l *lexer) lexNameOrString() {
	start := l.pos
	if l.src[l.pos] == '$' {
		l.pos++
		if !isIdentStart(l.cur()) {
			l.addErr(l.line, l.colOf(start), "expected a name after '$'")
			l.finish()
			return
		}
		for isIdentPart(l.cur()) {
			l.pos++
		}
		l.emit(Name, l.src[start:l.pos], start)
		return
	}
	p := l.pos
	for p < len(l.src) && isIdentPart(int(l.src[p])) {
		p++
	}
	if p < len(l.src) && (l.src[p] == '"' || l.src[p] == '\'') && isStringPrefix(l.src[l.pos:p]) {
		l.pos = p
		l.lexString(strings.ToLower(l.src[start:p]))
		return
	}
	l.pos = p
	l.emit(Name, l.src[start:l.pos], start)
}

func (l *lexer) lexString(prefix string) {
	start := l.pos
	src := l.src
	raw := strings.Contains(prefix, "r")
	q := src[l.pos]
	triple := l.pos+2 < len(src) && src[l.pos+1] == q && src[l.pos+2] == q
	if triple {
		l.pos += 3
	} else {
		l.pos++
	}
	var sb strings.Builder
	for {
		if l.pos >= len(src) {
			l.addErr(l.line, l.colOf(start), "unterminated string literal")
			l.pos = len(src)
			break
		}
		c := src[l.pos]
		if triple && c == q && l.at(1) == int(q) && l.at(2) == int(q) {
			l.pos += 3
			break
		}
		if !triple && c == q {
			l.pos++
			break
		}
		if c == '\r' && l.at(1) == '\n' {
			sb.WriteByte('\n')
			l.pos += 2
			l.line++
			l.lineStart = l.pos
			continue
		}
		if c == '\n' {
			if !triple {
				l.addErr(l.line, l.colOf(l.pos), "unterminated string literal")
				l.pos++
				l.line++
				l.lineStart = l.pos
				break
			}
			sb.WriteByte(c)
			l.pos++
			l.line++
			l.lineStart = l.pos
			continue
		}
		if c == '\\' {
			if raw {
				sb.WriteByte(c)
				l.pos++
				if l.pos < len(src) {
					sb.WriteByte(src[l.pos])
					if src[l.pos] == '\n' {
						l.line++
						l.lineStart = l.pos + 1
					}
					l.pos++
				}
				continue
			}
			l.pos++
			l.readEscape(&sb)
			continue
		}
		sb.WriteByte(c)
		l.pos++
	}
	l.emit(String, sb.String(), start)
}

// decodeHexRun consumes exactly n hexadecimal digits at *pos and returns the
// rune they spell, or an empty string when there are not n of them.
func decodeHexRun(src string, pos *int, n int) string {
	hex := ""
	for i := 0; i < n && *pos < len(src); i++ {
		if !isHex(int(src[*pos])) {
			return hex
		}
		hex += string(src[*pos])
		*pos++
	}
	if len(hex) != n {
		return hex
	}
	v, err := strconv.ParseUint(hex, 16, 32)
	if err != nil {
		return hex
	}
	r := rune(v)
	if r > 0x10ffff || (r >= 0xd800 && r <= 0xdfff) {
		return hex
	}
	return string(r)
}

// readEscape decodes one escape sequence; l.pos is just past the backslash.
func (l *lexer) readEscape(sb *strings.Builder) {
	src := l.src
	if l.pos >= len(src) {
		return
	}
	c := src[l.pos]
	switch c {
	case '\n':
		l.pos++
		l.line++
		l.lineStart = l.pos
		return
	case '\r':
		l.eatNewline()
		return
	case 'n':
		sb.WriteByte('\n')
		l.pos++
	case 't':
		sb.WriteByte('\t')
		l.pos++
	case 'r':
		sb.WriteByte('\r')
		l.pos++
	case 'a':
		sb.WriteByte(7)
		l.pos++
	case 'b':
		sb.WriteByte(8)
		l.pos++
	case 'f':
		sb.WriteByte(12)
		l.pos++
	case 'v':
		sb.WriteByte(11)
		l.pos++
	case '0', '1', '2', '3', '4', '5', '6', '7':
		for i := 0; i < 3 && l.cur() >= '0' && l.cur() <= '7'; i++ {
			sb.WriteByte(byte(l.cur()))
			l.pos++
		}
	case 'x':
		l.pos++
		hex := ""
		for i := 0; i < 2 && isHex(l.cur()); i++ {
			hex += string(src[l.pos])
			l.pos++
		}
		if len(hex) == 2 {
			if v, err := strconv.ParseUint(hex, 16, 8); err == nil {
				sb.WriteByte(byte(v))
				return
			}
		}
		sb.WriteString(hex)
	case 'u':
		l.pos++
		sb.WriteString(decodeHexRun(src, &l.pos, 4))
	case 'U':
		l.pos++
		sb.WriteString(decodeHexRun(src, &l.pos, 8))
	default:
		sb.WriteByte(c)
		l.pos++
	}
}

// --- operators ---------------------------------------------------------

var operators = []string{
	"**=", "//=", ">>=", "<<=", "...",
	"==", "!=", "<=", ">=", "->", ":=", "+=", "-=", "*=", "/=", "%=",
	"&=", "|=", "^=", "@=", "**", "//", "<<", ">>",
	"+", "-", "*", "/", "%", "@", "&", "|", "^", "~", "<", ">",
	"(", ")", "[", "]", "{", "}", ",", ":", ".", "=", ";", "!",
}

func (l *lexer) lexOp() bool {
	rest := l.src[l.pos:]
	for _, op := range operators {
		if strings.HasPrefix(rest, op) {
			start := l.pos
			// Brackets drive the newline handling.
			switch op {
			case "(", "[", "{":
				l.depth++
			case ")", "]", "}":
				if l.depth > 0 {
					l.depth--
				}
			}
			l.pos += len(op)
			if op == "..." {
				l.emit(Op, "...", start)
			} else {
				l.emit(Op, op, start)
			}
			return true
		}
	}
	return false
}

// --- character classes -------------------------------------------------

func isDigit(c int) bool { return c >= '0' && c <= '9' }

func isHex(c int) bool {
	return isDigit(c) || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F')
}

func isIdentStart(c int) bool {
	return c == '_' || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c >= 0x80
}

func isIdentPart(c int) bool { return isIdentStart(c) || isDigit(c) }

func isStringPrefix(s string) bool {
	switch s {
	case "r", "u", "b", "f", "rb", "br", "fr", "rf":
		return true
	}
	return false
}
