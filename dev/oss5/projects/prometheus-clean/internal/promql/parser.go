package promql

import (
	"fmt"
	"strconv"
	"strings"
	"time"

	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
)

// Parse turns PromQL text into an expression. It returns an error that names
// the byte offset when the text does not fit the supported grammar.
func Parse(input string) (Expr, error) {
	items, err := lex(input)
	if err != nil {
		return nil, err
	}
	p := &parser{items: items}
	for _, it := range items {
		if it.typ == itemErr {
			return nil, fmt.Errorf("promql: %s", it.val)
		}
	}
	expr, err := p.parseExpr(0)
	if err != nil {
		return nil, err
	}
	if p.peek().typ != itemEOF {
		return nil, fmt.Errorf("promql: unexpected %s at offset %d", p.peek(), p.peek().pos)
	}
	return expr, nil
}

type parser struct {
	items []item
	pos   int
}

func (p *parser) peek() item {
	if p.pos >= len(p.items) {
		return item{typ: itemEOF}
	}
	return p.items[p.pos]
}

func (p *parser) advance() item {
	it := p.peek()
	p.pos++
	return it
}

func (p *parser) expect(t itemType, what string) error {
	if p.peek().typ != t {
		return fmt.Errorf("promql: expected %s but found %s at offset %d", what, p.peek(), p.peek().pos)
	}
	p.advance()
	return nil
}

// Precedence: * and / bind tighter than + and -. Both are left associative.
const (
	precAdd = 1
	precMul = 2
)

func (p *parser) parseExpr(minPrec int) (Expr, error) {
	left, err := p.parseUnary()
	if err != nil {
		return nil, err
	}
	for {
		op, ok := binaryOp(p.peek())
		if !ok || precOf(op) < minPrec {
			return left, nil
		}
		p.advance()
		right, err := p.parseExpr(precOf(op) + 1)
		if err != nil {
			return nil, err
		}
		left = &Binary{Op: op, LHS: left, RHS: right}
	}
}

// parseUnary parses an atom, optionally preceded by a unary minus.
func (p *parser) parseUnary() (Expr, error) {
	if p.peek().typ == itemOp && p.peek().val == "-" {
		p.advance()
		inner, err := p.parseUnary()
		if err != nil {
			return nil, err
		}
		return &Binary{Op: "-", LHS: &NumberLiteral{Value: 0}, RHS: inner}, nil
	}
	return p.parsePrimary()
}

func (p *parser) parsePrimary() (Expr, error) {
	it := p.peek()
	switch it.typ {
	case itemNumber:
		p.advance()
		v, err := strconv.ParseFloat(it.val, 64)
		if err != nil {
			return nil, fmt.Errorf("promql: bad number %q at offset %d", it.val, it.pos)
		}
		return &NumberLiteral{Value: v}, nil
	case itemLeftParen:
		p.advance()
		inner, err := p.parseExpr(0)
		if err != nil {
			return nil, err
		}
		if err := p.expect(itemRightParen, ")"); err != nil {
			return nil, err
		}
		return inner, nil
	case itemLeftBrace:
		// A selector without a metric name: {label="value"}.
		return p.parseSelector("")
	case itemMetric:
		return p.parseMetric()
	}
	return nil, fmt.Errorf("promql: unexpected %s at offset %d", it, it.pos)
}

// parseMetric handles three shapes:
//
//	sum by (job) (up)              aggregation
//	rate(http_requests_total[5m])  function call
//	http_requests_total{job="x"}   selector
func (p *parser) parseMetric() (Expr, error) {
	name := p.advance().val
	switch name {
	case "sum", "avg", "min", "max", "count":
		if p.peek().typ == itemMetric && (p.peek().val == "by" || p.peek().val == "without") {
			by := p.advance().val == "by"
			grouping, err := p.parseLabelList()
			if err != nil {
				return nil, err
			}
			return p.parseAggregation(name, by, grouping)
		}
		return p.parseAggregation(name, true, nil)
	case "rate":
		return p.parseCall(name)
	}
	return p.parseSelector(name)
}

// parseLabelList parses `(a, b, c)` and leaves the parser on the token after
// the closing paren.
func (p *parser) parseLabelList() ([]string, error) {
	if err := p.expect(itemLeftParen, "("); err != nil {
		return nil, err
	}
	var out []string
	for p.peek().typ != itemRightParen {
		if p.peek().typ != itemMetric {
			return nil, fmt.Errorf("promql: bad grouping label %s at offset %d", p.peek(), p.peek().pos)
		}
		out = append(out, p.advance().val)
		if p.peek().typ == itemComma {
			p.advance()
		}
	}
	p.advance() // )
	return out, nil
}

func (p *parser) parseAggregation(funcName string, by bool, grouping []string) (Expr, error) {
	if err := p.expect(itemLeftParen, "("); err != nil {
		return nil, err
	}
	// sum(by (job) up) is accepted as well as sum by (job) (up).
	if p.peek().typ == itemMetric && (p.peek().val == "by" || p.peek().val == "without") {
		by = p.advance().val == "by"
		inner, err := p.parseLabelList()
		if err != nil {
			return nil, err
		}
		grouping = inner
	}
	agg := &Aggregation{Func: funcName, By: by, Grouping: grouping}
	expr, err := p.parseExpr(precAdd)
	if err != nil {
		return nil, err
	}
	agg.Expr = expr
	if err := p.expect(itemRightParen, ")"); err != nil {
		return nil, err
	}
	return agg, nil
}

func (p *parser) parseCall(funcName string) (Expr, error) {
	if err := p.expect(itemLeftParen, "("); err != nil {
		return nil, err
	}
	call := &Call{Func: funcName}
	for p.peek().typ != itemRightParen {
		arg, err := p.parseExpr(0)
		if err != nil {
			return nil, err
		}
		call.Args = append(call.Args, arg)
		if p.peek().typ == itemComma {
			p.advance()
		}
	}
	if err := p.expect(itemRightParen, ")"); err != nil {
		return nil, err
	}
	// rate() takes exactly one range selector.
	if len(call.Args) != 1 {
		return nil, fmt.Errorf("promql: %s() takes one argument, got %d", funcName, len(call.Args))
	}
	vs, ok := call.Args[0].(*VectorSelector)
	if !ok || vs.Window <= 0 {
		return nil, fmt.Errorf("promql: %s() needs a range selector such as metric[5m]", funcName)
	}
	return call, nil
}

// parseSelector parses `name{...}` with an optional `[window]`.
func (p *parser) parseSelector(name string) (Expr, error) {
	vs := &VectorSelector{Name: name}
	if name != "" && !validMetricName(name) {
		return nil, fmt.Errorf("promql: bad metric name %q", name)
	}
	if p.peek().typ == itemLeftBrace {
		matchers, err := p.parseMatchers()
		if err != nil {
			return nil, err
		}
		vs.Matchers = matchers
	}
	if p.peek().typ == itemLeftBracket {
		p.advance()
		if p.peek().typ != itemDuration {
			return nil, fmt.Errorf("promql: expected a duration like 5m after [ at offset %d", p.peek().pos)
		}
		d, err := parseDuration(p.advance().val)
		if err != nil {
			return nil, err
		}
		vs.Window = d
		if err := p.expect(itemRightBracket, "]"); err != nil {
			return nil, err
		}
	}
	// A matcher on __name__ from the braces and a metric name in front of the
	// braces are two ways of naming the same thing: Prometheus rejects both.
	for _, m := range vs.Matchers {
		if m.Name == "__name__" && name != "" {
			return nil, fmt.Errorf("promql: metric name must not be set twice: %q", name)
		}
	}
	if name != "" {
		m, err := labels.NewMatcher(labels.MatchEqual, "__name__", name)
		if err != nil {
			return nil, err
		}
		vs.Matchers = append([]*labels.Matcher{m}, vs.Matchers...)
	}
	return vs, nil
}

func (p *parser) parseMatchers() ([]*labels.Matcher, error) {
	p.advance() // {
	var out []*labels.Matcher
	for p.peek().typ != itemRightBrace {
		if p.peek().typ != itemMetric {
			return nil, fmt.Errorf("promql: expected a label name but found %s at offset %d", p.peek(), p.peek().pos)
		}
		name := p.advance().val
		if p.peek().typ != itemOp {
			return nil, fmt.Errorf("promql: expected a matcher operator after %q at offset %d", name, p.peek().pos)
		}
		op := p.advance().val
		if p.peek().typ != itemString {
			return nil, fmt.Errorf("promql: expected a quoted value after %s at offset %d", op, p.peek().pos)
		}
		raw := p.advance().val
		value, err := unquote(raw)
		if err != nil {
			return nil, err
		}
		var mt labels.MatchType
		switch op {
		case "=":
			mt = labels.MatchEqual
		case "!=":
			mt = labels.MatchNotEqual
		case "=~":
			mt = labels.MatchRegexp
		case "!~":
			mt = labels.MatchNotRegexp
		default:
			return nil, fmt.Errorf("promql: %q is not a matcher operator at offset %d", op, p.peek().pos)
		}
		m, err := labels.NewMatcher(mt, name, value)
		if err != nil {
			return nil, err
		}
		out = append(out, m)
		if p.peek().typ == itemComma {
			p.advance()
		}
	}
	p.advance() // }
	if len(out) == 0 {
		return nil, fmt.Errorf("promql: empty label matcher list")
	}
	return out, nil
}

func binaryOp(it item) (string, bool) {
	if it.typ != itemOp {
		return "", false
	}
	switch it.val {
	case "+", "-", "*", "/":
		return it.val, true
	}
	return "", false
}

func precOf(op string) int {
	switch op {
	case "+", "-":
		return precAdd
	case "*", "/":
		return precMul
	}
	return 0
}

func validMetricName(s string) bool {
	if s == "" || !isIdentStart(s[0]) {
		return false
	}
	for i := 0; i < len(s); i++ {
		if !isIdentChar(s[i]) {
			return false
		}
	}
	return true
}

// unquote removes the surrounding quotes and decodes the escapes.
func unquote(s string) (string, error) {
	if len(s) < 2 || s[0] != '"' || s[len(s)-1] != '"' {
		return "", fmt.Errorf("promql: not a quoted string: %s", s)
	}
	body := s[1 : len(s)-1]
	if !strings.ContainsRune(body, '\\') {
		return body, nil
	}
	var out strings.Builder
	for i := 0; i < len(body); i++ {
		c := body[i]
		if c != '\\' || i+1 >= len(body) {
			out.WriteByte(c)
			continue
		}
		i++
		switch body[i] {
		case 'n':
			out.WriteByte('\n')
		case 't':
			out.WriteByte('\t')
		case '"':
			out.WriteByte('"')
		case '\\':
			out.WriteByte('\\')
		default:
			out.WriteByte('\\')
			out.WriteByte(body[i])
		}
	}
	return out.String(), nil
}

// parseDuration parses 5m, 1h30m, 1500ms, 2d, 1w.
func parseDuration(s string) (time.Duration, error) {
	if s == "" {
		return 0, fmt.Errorf("promql: empty duration")
	}
	var total time.Duration
	rest := s
	for rest != "" {
		i := 0
		for i < len(rest) && isDigit(rest[i]) {
			i++
		}
		if i == 0 {
			return 0, fmt.Errorf("promql: bad duration %q", s)
		}
		n, err := strconv.ParseInt(rest[:i], 10, 64)
		if err != nil {
			return 0, fmt.Errorf("promql: bad duration %q", s)
		}
		unitStart := i
		for i < len(rest) && isDurationUnit(rest[i]) {
			i++
		}
		unit := rest[unitStart:i]
		var d time.Duration
		switch unit {
		case "ms":
			d = time.Millisecond
		case "s":
			d = time.Second
		case "m":
			d = time.Minute
		case "h":
			d = time.Hour
		case "d":
			d = 24 * time.Hour
		case "w":
			d = 7 * 24 * time.Hour
		default:
			return 0, fmt.Errorf("promql: bad duration unit %q in %q", unit, s)
		}
		total += time.Duration(n) * d
		rest = rest[i:]
	}
	return total, nil
}
