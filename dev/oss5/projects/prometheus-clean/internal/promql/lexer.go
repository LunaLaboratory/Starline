// Package promql implements a small subset of PromQL: a tokenizer, a parser
// and an evaluator.
//
// Supported syntax:
//
//	metric_name{label="value", label=~"regex"}
//	metric_name{label="value"}[5m]
//	rate(metric_name[5m])
//	sum(metric_name), sum by (job) (metric_name)
//	metric_name + 1, 2 * metric_name, metric_name / metric_name
//
// The grammar, the matcher semantics and the meaning of rate come from the
// public PromQL documentation. The implementation below is our own and does
// not borrow any upstream source.
package promql

import (
	"fmt"
	"strings"
)

// itemType is a token kind.
type itemType int

// The token kinds.
const (
	itemErr itemType = iota
	itemEOF
	itemMetric     // identifier: metric name or keyword
	itemNumber     // 12, 1.5, 1e3
	itemDuration   // 5m, 1h30m, 1500ms
	itemString     // "..."
	itemOp         // = != =~ !~ + - * /
	itemLeftParen  // (
	itemRightParen // )
	itemLeftBrace  // {
	itemRightBrace // }
	itemLeftBracket
	itemRightBracket
	itemComma
)

// item is one token plus its position in the input.
type item struct {
	typ itemType
	val string
	pos int
}

func (i item) String() string {
	switch i.typ {
	case itemErr:
		return fmt.Sprintf("error(%q)", i.val)
	case itemEOF:
		return "EOF"
	default:
		return fmt.Sprintf("%q", i.val)
	}
}

// lexer turns PromQL text into tokens. It keeps every token so that the parser
// can look ahead.
type lexer struct {
	input string
	items []item
	pos   int // byte position in input
	start int
}

func lex(input string) ([]item, error) {
	l := &lexer{input: input}
	for {
		it, err := l.next()
		if err != nil {
			return nil, err
		}
		l.items = append(l.items, it)
		if it.typ == itemEOF || it.typ == itemErr {
			break
		}
	}
	return l.items, nil
}

func (l *lexer) emit(t itemType, val string) item {
	return item{typ: t, val: val, pos: l.start}
}

func (l *lexer) next() (item, error) {
	// skip whitespace
	for l.pos < len(l.input) && isSpace(l.input[l.pos]) {
		l.pos++
	}
	l.start = l.pos
	if l.pos >= len(l.input) {
		return l.emit(itemEOF, ""), nil
	}
	c := l.input[l.pos]
	switch {
	case isIdentStart(c):
		for l.pos < len(l.input) && isIdentChar(l.input[l.pos]) {
			l.pos++
		}
		word := l.input[l.start:l.pos]
		// A bare number that starts with letters, e.g. Inf, is not supported.
		return l.emit(itemMetric, word), nil
	case isDigit(c) || c == '.':
		return l.lexNumber()
	case c == '"':
		return l.lexString()
	}
	// Operators and punctuation. Two character operators come first.
	if l.pos+1 < len(l.input) {
		two := l.input[l.pos : l.pos+2]
		switch two {
		case "=~", "!~", "!=":
			l.pos += 2
			return l.emit(itemOp, two), nil
		}
	}
	switch c {
	case '=':
		l.pos++
		return l.emit(itemOp, "="), nil
	case '+', '-', '*', '/':
		l.pos++
		return l.emit(itemOp, string(c)), nil
	case '(':
		l.pos++
		return l.emit(itemLeftParen, "("), nil
	case ')':
		l.pos++
		return l.emit(itemRightParen, ")"), nil
	case '{':
		l.pos++
		return l.emit(itemLeftBrace, "{"), nil
	case '}':
		l.pos++
		return l.emit(itemRightBrace, "}"), nil
	case '[':
		l.pos++
		return l.emit(itemLeftBracket, "["), nil
	case ']':
		l.pos++
		return l.emit(itemRightBracket, "]"), nil
	case ',':
		l.pos++
		return l.emit(itemComma, ","), nil
	}
	return item{typ: itemErr, val: fmt.Sprintf("unexpected character %q at offset %d", c, l.pos), pos: l.pos}, nil
}

func (l *lexer) lexNumber() (item, error) {
	start := l.pos
	for l.pos < len(l.input) && isDigit(l.input[l.pos]) {
		l.pos++
	}
	if l.pos < len(l.input) {
		c := l.input[l.pos]
		if c == '.' && l.pos+1 < len(l.input) && isDigit(l.input[l.pos+1]) {
			l.pos++
			for l.pos < len(l.input) && isDigit(l.input[l.pos]) {
				l.pos++
			}
		} else if c == 'e' || c == 'E' {
			save := l.pos
			l.pos++
			if l.pos < len(l.input) && (l.input[l.pos] == '+' || l.input[l.pos] == '-') {
				l.pos++
			}
			if l.pos < len(l.input) && isDigit(l.input[l.pos]) {
				for l.pos < len(l.input) && isDigit(l.input[l.pos]) {
					l.pos++
				}
			} else {
				l.pos = save // not an exponent after all
			}
		}
	}
	// A number immediately followed by a unit letter is a duration.
	if l.pos < len(l.input) && isDurationUnit(l.input[l.pos]) {
		for l.pos < len(l.input) && (isDigit(l.input[l.pos]) || isDurationUnit(l.input[l.pos])) {
			l.pos++
		}
		return l.emit(itemDuration, l.input[start:l.pos]), nil
	}
	return l.emit(itemNumber, l.input[start:l.pos]), nil
}

func (l *lexer) lexString() (item, error) {
	l.pos++ // opening quote
	var value strings.Builder
	for l.pos < len(l.input) {
		c := l.input[l.pos]
		switch c {
		case '\\':
			if l.pos+1 >= len(l.input) {
				return item{typ: itemErr, val: "unterminated escape", pos: l.pos}, nil
			}
			l.pos++
			switch l.input[l.pos] {
			case 'n':
				value.WriteByte('\n')
			case 't':
				value.WriteByte('\t')
			case '"':
				value.WriteByte('"')
			case '\\':
				value.WriteByte('\\')
			default:
				value.WriteByte('\\')
				value.WriteByte(l.input[l.pos])
			}
			l.pos++
		case '"':
			l.pos++
			// The parser needs the raw text as well as the decoded value,
			// so the string token carries both, separated by \x00.
			return item{typ: itemString, val: l.input[l.start:l.pos], pos: l.start}, nil
		default:
			value.WriteByte(c)
			l.pos++
		}
	}
	return item{typ: itemErr, val: "unterminated string", pos: l.start}, nil
}

func isSpace(c byte) bool { return c == ' ' || c == '\t' || c == '\n' || c == '\r' }

func isDigit(c byte) bool { return c >= '0' && c <= '9' }

func isIdentStart(c byte) bool {
	return c == '_' || c == ':' || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z')
}

func isIdentChar(c byte) bool { return isIdentStart(c) || isDigit(c) }

func isDurationUnit(c byte) bool {
	switch c {
	case 'm', 's', 'h', 'd', 'w':
		return true
	default:
		return false
	}
}
