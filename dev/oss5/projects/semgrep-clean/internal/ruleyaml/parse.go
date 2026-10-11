package ruleyaml

import (
	"fmt"
	"strings"
)

// Error is a parse error with the line it was found on.
type Error struct {
	Line int
	Msg  string
}

// Error implements error. Output is ASCII only.
func (e *Error) Error() string {
	return fmt.Sprintf("line %d: %s", e.Line, e.Msg)
}

// Parse reads the YAML subset and returns its root node, which is a mapping
// for a rule file. An empty source yields an empty mapping.
func Parse(src string) (*Node, error) {
	lines, err := splitLines(src)
	if err != nil {
		return nil, err
	}
	p := &parser{lines: lines}
	root, err := p.parseMapping(0)
	if err != nil {
		return nil, err
	}
	p.skipBlanks()
	if p.pos < len(p.lines) {
		ln := p.lines[p.pos]
		return nil, &Error{Line: ln.num, Msg: "unexpected indentation"}
	}
	if root.Kind != KindMapping {
		return nil, &Error{Line: 1, Msg: "the document must be a mapping"}
	}
	return root, nil
}

// line is one source line. A blank line, and a line that holds nothing but a
// comment, are kept in the stream because a literal block scalar may need
// them, and are skipped everywhere else.
type line struct {
	indent int
	text   string
	num    int
	blank  bool
}

func splitLines(src string) ([]line, error) {
	var out []line
	for i, raw := range strings.Split(src, "\n") {
		num := i + 1
		body := strings.TrimRight(raw, "\r")
		indent, text := measureIndent(body)
		if strings.HasPrefix(text, "\t") {
			return nil, &Error{Line: num, Msg: "a tab in the indentation is not supported; use spaces"}
		}
		if strings.TrimSpace(text) == "" {
			out = append(out, line{num: num, blank: true})
			continue
		}
		text = strings.TrimRight(stripComment(text), " \t")
		if text == "" {
			out = append(out, line{num: num, blank: true})
			continue
		}
		out = append(out, line{indent: indent, text: text, num: num})
	}
	return out, nil
}

// measureIndent returns the leading spaces and the rest of the line. A tab in
// the indentation is reported as an error, because a tab measures differently
// in every editor.
func measureIndent(s string) (int, string) {
	n := 0
	for n < len(s) && s[n] == ' ' {
		n++
	}
	return n, s[n:]
}

// stripComment removes a trailing comment. A '#' only starts a comment at the
// start of the content or after a space, and never inside a quoted scalar.
func stripComment(s string) string {
	quote := byte(0)
	for i := 0; i < len(s); i++ {
		c := s[i]
		switch {
		case quote != 0:
			if c == quote {
				quote = 0
			}
		case c == '\'' || c == '"':
			quote = c
		case c == '#':
			if i == 0 || s[i-1] == ' ' || s[i-1] == '\t' {
				return s[:i]
			}
		}
	}
	return s
}

type parser struct {
	lines []line
	pos   int
}

func (p *parser) peek() (line, bool) {
	for p.pos < len(p.lines) && p.lines[p.pos].blank {
		p.pos++
	}
	if p.pos < len(p.lines) {
		return p.lines[p.pos], true
	}
	return line{}, false
}

func (p *parser) skipBlanks() {
	for p.pos < len(p.lines) && p.lines[p.pos].blank {
		p.pos++
	}
}

// parseMapping reads the mapping that starts at the current line. A line that
// is indented less belongs to an outer block and ends this one.
func (p *parser) parseMapping(indent int) (*Node, error) {
	out := &Node{Kind: KindMapping, Fields: map[string]*Node{}}
	for {
		ln, ok := p.peek()
		if !ok {
			return out, nil
		}
		if ln.indent < indent {
			return out, nil
		}
		if ln.indent > indent {
			return nil, &Error{Line: ln.num, Msg: "unexpected indentation"}
		}
		if isSequenceEntry(ln.text) {
			return nil, &Error{Line: ln.num, Msg: "expected 'key: value', found a sequence entry"}
		}
		if strings.HasPrefix(ln.text, "{") {
			return nil, &Error{Line: ln.num, Msg: "a flow mapping is outside the supported subset"}
		}
		key, rest, err := splitKey(ln)
		if err != nil {
			return nil, err
		}
		if _, dup := out.Fields[key]; dup {
			return nil, &Error{Line: ln.num, Msg: fmt.Sprintf("duplicate key %q", key)}
		}
		p.pos++
		if rest == "" {
			child, err := p.parseChild(indent, ln.num)
			if err != nil {
				return nil, err
			}
			out.set(key, child, ln.num)
			continue
		}
		if h, ok := blockScalar(rest); ok {
			sc, err := p.parseBlockScalar(indent, ln.num, h)
			if err != nil {
				return nil, err
			}
			out.set(key, sc, ln.num)
			continue
		}
		if isFoldedHeader(rest) {
			return nil, &Error{Line: ln.num, Msg: "a folded block scalar is outside the supported subset"}
		}
		v, err := parseFlow(rest, ln.num)
		if err != nil {
			return nil, err
		}
		out.set(key, v, ln.num)
	}
}

// isFoldedHeader reports whether text opens a ">" block scalar, which folds the
// newlines and is therefore refused rather than read as a literal.
func isFoldedHeader(text string) bool {
	switch text {
	case ">", ">-", ">+":
		return true
	}
	return false
}

// parseChild reads the value of a key that had nothing after its colon: an
// indented block, a sequence at the same level, or nothing at all.
func (p *parser) parseChild(indent, keyLine int) (*Node, error) {
	ln, ok := p.peek()
	if !ok {
		return &Node{Kind: KindScalar, Line: keyLine}, nil
	}
	if ln.indent > indent {
		return p.parseBlock(ln.indent)
	}
	if ln.indent == indent && isSequenceEntry(ln.text) {
		return p.parseSequence(indent)
	}
	return &Node{Kind: KindScalar, Line: keyLine}, nil
}

// parseBlock reads either a mapping or a sequence at exactly indent.
func (p *parser) parseBlock(indent int) (*Node, error) {
	ln, ok := p.peek()
	if !ok {
		return &Node{Kind: KindScalar, Line: 1}, nil
	}
	if isSequenceEntry(ln.text) {
		return p.parseSequence(indent)
	}
	return p.parseMapping(indent)
}

// parseSequence reads the sequence entries at exactly indent.
func (p *parser) parseSequence(indent int) (*Node, error) {
	out := &Node{Kind: KindSequence}
	for {
		ln, ok := p.peek()
		if !ok {
			return out, nil
		}
		if ln.indent < indent {
			return out, nil
		}
		if ln.indent > indent {
			return nil, &Error{Line: ln.num, Msg: "unexpected indentation"}
		}
		if !isSequenceEntry(ln.text) {
			return out, nil
		}
		rest := strings.TrimSpace(ln.text[1:])
		p.pos++
		switch {
		case rest == "":
			next, ok := p.peek()
			if !ok || next.indent <= indent {
				out.Items = append(out.Items, &Node{Kind: KindScalar, Line: ln.num})
				continue
			}
			child, err := p.parseBlock(next.indent)
			if err != nil {
				return nil, err
			}
			out.Items = append(out.Items, child)
		case isSequenceEntry(rest):
			return nil, &Error{Line: ln.num, Msg: "a nested sequence inside a sequence is outside the supported subset"}
		case hasKeyColon(rest):
			// "- key: value" starts a mapping whose first line is the text
			// after the dash, indented at the column that text sits in. The
			// line is rewritten and the cursor put back on it, so that the
			// mapping reads it as its first entry.
			itemIndent := ln.indent + (len(ln.text) - len(rest))
			p.lines[p.pos-1] = line{indent: itemIndent, text: rest, num: ln.num}
			p.pos--
			child, err := p.parseMapping(itemIndent)
			if err != nil {
				return nil, err
			}
			if child.Line == 0 {
				child.Line = ln.num
			}
			out.Items = append(out.Items, child)
		default:
			v, err := parseFlow(rest, ln.num)
			if err != nil {
				return nil, err
			}
			out.Items = append(out.Items, v)
		}
	}
}

// parseBlockScalar reads the lines of a literal block scalar. The indentation
// of the first non blank line sets the indentation of the whole block. Blank
// lines are part of the block; what the chomping does with the trailing ones
// is what "|", "|-" and "|+" differ on.
func (p *parser) parseBlockScalar(keyIndent, keyLine int, h blockHeader) (*Node, error) {
	var body []string
	blockIndent := -1
	for p.pos < len(p.lines) {
		ln := p.lines[p.pos]
		if ln.blank {
			if blockIndent < 0 {
				// A blank line before the block has started sets no
				// indentation, so it is not part of the value either.
				p.pos++
				continue
			}
			body = append(body, "")
			p.pos++
			continue
		}
		if ln.indent <= keyIndent {
			break
		}
		if blockIndent < 0 {
			blockIndent = ln.indent
		}
		pad := ln.indent - blockIndent
		if pad < 0 {
			return nil, &Error{Line: ln.num, Msg: "a block scalar line is indented less than the first line of its block"}
		}
		if pad > 0 {
			body = append(body, strings.Repeat(" ", pad)+ln.text)
		} else {
			body = append(body, ln.text)
		}
		p.pos++
	}
	return &Node{Kind: KindScalar, Scalar: h.chomp(strings.Join(body, "\n") + "\n"), Line: keyLine}, nil
}

// blockHeader is the chomping of a literal block scalar: "|" clips, "|-"
// strips and "|+" keeps every trailing newline.
type blockHeader struct {
	mode byte // 0 clip, '-' strip, '+' keep
}

// blockScalar reports whether text opens a literal block scalar, and returns
// its chomping.
func blockScalar(text string) (blockHeader, bool) {
	switch text {
	case "|":
		return blockHeader{}, true
	case "|-":
		return blockHeader{mode: '-'}, true
	case "|+":
		return blockHeader{mode: '+'}, true
	}
	return blockHeader{}, false
}

func (h blockHeader) chomp(s string) string {
	if s == "" {
		return ""
	}
	switch h.mode {
	case '-':
		return strings.TrimRight(s, "\n")
	case '+':
		return s
	default:
		// "|" clips: one trailing newline is kept, the rest is dropped.
		return strings.TrimRight(s, "\n") + "\n"
	}
}

func (n *Node) set(key string, v *Node, ln int) {
	if n.Fields == nil {
		n.Fields = map[string]*Node{}
	}
	n.Fields[key] = v
	n.Keys = append(n.Keys, key)
	if v.Line == 0 {
		v.Line = ln
	}
}

// isSequenceEntry reports whether text is "- item" or a bare "-".
func isSequenceEntry(text string) bool {
	return text == "-" || strings.HasPrefix(text, "- ")
}

// hasKeyColon reports whether text starts with "key:", i.e. a colon that is
// not inside a quoted scalar and is followed by a space or the end of text.
func hasKeyColon(text string) bool {
	quote := byte(0)
	for i := 0; i < len(text); i++ {
		c := text[i]
		switch {
		case quote != 0:
			if c == quote {
				quote = 0
			}
		case c == '\'' || c == '"':
			quote = c
		case c == ':':
			return i+1 == len(text) || text[i+1] == ' ' || text[i+1] == '\t'
		}
	}
	return false
}

// splitKey splits "key: rest" into its key and the rest of the line. The key
// may be quoted.
func splitKey(ln line) (string, string, error) {
	text := ln.text
	if !hasKeyColon(text) {
		return "", "", &Error{Line: ln.num, Msg: "expected 'key: value'"}
	}
	quote := byte(0)
	idx := -1
	for i := 0; i < len(text) && idx < 0; i++ {
		c := text[i]
		switch {
		case quote != 0:
			if c == quote {
				quote = 0
			}
		case c == '\'' || c == '"':
			quote = c
		case c == ':':
			idx = i
		}
	}
	rawKey := strings.TrimSpace(text[:idx])
	key, err := unquote(rawKey, ln.num)
	if err != nil {
		return "", "", err
	}
	if key == "" {
		return "", "", &Error{Line: ln.num, Msg: "a key must not be empty"}
	}
	return key, strings.TrimSpace(text[idx+1:]), nil
}

// parseFlow reads a value written after "key: ": a flow sequence or a scalar.
func parseFlow(text string, ln int) (*Node, error) {
	switch {
	case text == "":
		return &Node{Kind: KindScalar, Line: ln}, nil
	case text[0] == '[':
		items, err := parseFlowSeq(text, ln)
		if err != nil {
			return nil, err
		}
		return &Node{Kind: KindSequence, Items: items, Line: ln}, nil
	case text[0] == '{':
		return nil, &Error{Line: ln, Msg: "a flow mapping is outside the supported subset"}
	case text[0] == '*' || text[0] == '&':
		return nil, &Error{Line: ln, Msg: "anchors and aliases are outside the supported subset"}
	case text[0] == '!':
		return nil, &Error{Line: ln, Msg: "tags are outside the supported subset"}
	}
	s, err := unquote(text, ln)
	if err != nil {
		return nil, err
	}
	return &Node{Kind: KindScalar, Scalar: s, Line: ln}, nil
}

// parseFlowSeq reads "[a, b, ...]".
func parseFlowSeq(text string, ln int) ([]*Node, error) {
	if len(text) < 2 || text[len(text)-1] != ']' {
		return nil, &Error{Line: ln, Msg: "an unterminated flow sequence"}
	}
	inner := text[1 : len(text)-1]
	if strings.TrimSpace(inner) == "" {
		return nil, nil
	}
	var out []*Node
	for _, part := range splitFlow(inner) {
		v, err := parseFlow(strings.TrimSpace(part), ln)
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
	return out, nil
}

// splitFlow cuts a flow sequence body on the commas that are not inside a
// quoted scalar.
func splitFlow(s string) []string {
	var out []string
	quote := byte(0)
	depth := 0
	start := 0
	for i := 0; i < len(s); i++ {
		c := s[i]
		switch {
		case quote != 0:
			if c == quote {
				quote = 0
			}
		case c == '\'' || c == '"':
			quote = c
		case c == '[':
			depth++
		case c == ']':
			depth--
		case c == ',' && depth == 0:
			out = append(out, s[start:i])
			start = i + 1
		}
	}
	return append(out, s[start:])
}

// unquote resolves a quoted scalar, and leaves a plain one as it is.
func unquote(s string, ln int) (string, error) {
	if len(s) < 2 {
		return s, nil
	}
	switch s[0] {
	case '\'':
		if s[len(s)-1] != '\'' {
			return "", &Error{Line: ln, Msg: "an unterminated single quoted scalar"}
		}
		return strings.ReplaceAll(s[1:len(s)-1], "''", "'"), nil
	case '"':
		if s[len(s)-1] != '"' {
			return "", &Error{Line: ln, Msg: "an unterminated double quoted scalar"}
		}
		return unescapeDouble(s[1 : len(s)-1]), nil
	}
	return s, nil
}

func unescapeDouble(s string) string {
	var sb strings.Builder
	for i := 0; i < len(s); i++ {
		if s[i] != '\\' || i+1 >= len(s) {
			sb.WriteByte(s[i])
			continue
		}
		i++
		switch s[i] {
		case 'n':
			sb.WriteByte('\n')
		case 't':
			sb.WriteByte('\t')
		case 'r':
			sb.WriteByte('\r')
		default:
			sb.WriteByte(s[i])
		}
	}
	return sb.String()
}
