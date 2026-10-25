// Package expfmt parses the Prometheus text exposition format, the format a
// scrape target serves on /metrics.
//
// Supported: HELP and TYPE metadata lines, blank lines, a metric name with an
// optional brace-delimited label list, a float value and an optional timestamp
// in milliseconds since the epoch. Escapes inside quoted label values follow
// the Prometheus rules. Comments start with # and are ignored apart from the
// metadata that this package reports back.
package expfmt

import (
	"bufio"
	"fmt"
	"io"
	"strconv"
	"strings"

	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
)

// Sample is one line of the exposition format.
type Sample struct {
	// Metric is the label set, including __name__.
	Metric labels.Labels
	// Value is the parsed float.
	Value float64
	// Timestamp is the sample time in milliseconds since the epoch, 0 when
	// the line did not carry one.
	Timestamp int64
}

// Metadata carries the HELP and TYPE lines.
type Metadata struct {
	Help map[string]string
	Type map[string]string
}

// Result is the outcome of parsing a whole exposition body.
type Result struct {
	Samples  []Sample
	Metadata Metadata
}

// Parse parses the body. Lines it cannot understand produce an error that
// names the line number.
func Parse(r io.Reader) (*Result, error) {
	out := &Result{Metadata: Metadata{Help: map[string]string{}, Type: map[string]string{}}}
	sc := bufio.NewScanner(r)
	sc.Buffer(make([]byte, 0, 64*1024), 16*1024*1024)
	line := 0
	for sc.Scan() {
		line++
		text := strings.TrimRight(sc.Text(), " \t\r")
		if text == "" || text[0] == '#' {
			if err := parseMetadata(text, out.Metadata); err != nil {
				return nil, fmt.Errorf("expfmt: line %d: %w", line, err)
			}
			continue
		}
		s, err := parseLine(text)
		if err != nil {
			return nil, fmt.Errorf("expfmt: line %d: %w", line, err)
		}
		out.Samples = append(out.Samples, s)
	}
	if err := sc.Err(); err != nil {
		return nil, fmt.Errorf("expfmt: read: %w", err)
	}
	return out, nil
}

func parseMetadata(text string, md Metadata) error {
	if !strings.HasPrefix(text, "# HELP ") && !strings.HasPrefix(text, "# TYPE ") {
		return nil
	}
	fields := strings.Fields(text)
	if len(fields) < 3 {
		return fmt.Errorf("short metadata line %q", text)
	}
	switch fields[1] {
	case "HELP":
		md.Help[fields[2]] = strings.TrimSpace(strings.TrimPrefix(text, "# HELP "+fields[2]))
	case "TYPE":
		if len(fields) < 4 {
			return fmt.Errorf("short TYPE line %q", text)
		}
		md.Type[fields[2]] = fields[3]
	}
	return nil
}

// parseLine parses `name{labels} value [timestamp]`.
func parseLine(text string) (Sample, error) {
	var s Sample
	rest := text
	name := rest
	var ls labels.Labels
	if i := strings.IndexByte(rest, '{'); i >= 0 {
		name = rest[:i]
		rest = rest[i+1:]
		end, err := closingBrace(rest)
		if err != nil {
			return s, err
		}
		parsed, err := parseLabels(rest[:end])
		if err != nil {
			return s, err
		}
		ls = parsed
		rest = rest[end+1:]
	} else {
		// A bare metric name is followed by whitespace and the value.
		i := strings.IndexAny(rest, " \t")
		if i <= 0 {
			return s, fmt.Errorf("missing value in %q", text)
		}
		name = rest[:i]
		rest = rest[i:]
	}
	all := append(ls, labels.Label{Name: "__name__", Value: name})
	metric, err := labels.New(all...)
	if err != nil {
		return s, err
	}
	s.Metric = metric
	if err := parseValueTimestamp(&s, strings.TrimLeft(rest, " \t")); err != nil {
		return s, err
	}
	return s, nil
}

// closingBrace returns the index of the brace that closes a label list,
// skipping quoted values.
func closingBrace(s string) (int, error) {
	depth, inQuote := 0, false
	for i := 0; i < len(s); i++ {
		c := s[i]
		if inQuote {
			switch c {
			case '\\':
				i++
			case '"':
				inQuote = false
			}
			continue
		}
		switch c {
		case '"':
			inQuote = true
		case '{':
			depth++
		case '}':
			if depth == 0 {
				return i, nil
			}
			depth--
		}
	}
	return 0, fmt.Errorf("unterminated label list")
}

func parseValueTimestamp(s *Sample, rest string) error {
	fields := strings.Fields(rest)
	if len(fields) == 0 {
		return fmt.Errorf("missing value")
	}
	v, err := strconv.ParseFloat(fields[0], 64)
	if err != nil {
		return fmt.Errorf("bad value %q", fields[0])
	}
	s.Value = v
	if len(fields) > 1 {
		ts, err := strconv.ParseInt(fields[1], 10, 64)
		if err != nil {
			return fmt.Errorf("bad timestamp %q", fields[1])
		}
		s.Timestamp = ts
	}
	return nil
}

// parseLabels parses `name="value", name="value"`.
func parseLabels(s string) (labels.Labels, error) {
	var ls labels.Labels
	rest := s
	for {
		rest = strings.TrimLeft(rest, " \t")
		if rest == "" {
			return nil, fmt.Errorf("bad label list %q: trailing comma", s)
		}
		eq := strings.IndexByte(rest, '=')
		if eq < 0 {
			return nil, fmt.Errorf("bad label list %q: missing =", s)
		}
		name := rest[:eq]
		if name == "" {
			return nil, fmt.Errorf("bad label list %q: empty name", s)
		}
		rest = strings.TrimLeft(rest[eq+1:], " \t")
		if rest == "" || rest[0] != '"' {
			return nil, fmt.Errorf("bad label list %q: expected quoted value", s)
		}
		rest = rest[1:]
		var value strings.Builder
		closed := false
		for i := 0; i < len(rest); i++ {
			c := rest[i]
			if c == '\\' && i+1 < len(rest) {
				i++
				switch rest[i] {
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
					value.WriteByte(rest[i])
				}
				continue
			}
			if c == '"' {
				rest = rest[i+1:]
				closed = true
				break
			}
			value.WriteByte(c)
		}
		if !closed {
			return nil, fmt.Errorf("bad label list %q: unterminated value", s)
		}
		ls = append(ls, labels.Label{Name: name, Value: value.String()})
		rest = strings.TrimLeft(rest, " \t")
		if rest == "" {
			break
		}
		if rest[0] != ',' {
			return nil, fmt.Errorf("bad label list %q: expected comma", s)
		}
		rest = rest[1:]
	}
	return labels.New(ls...)
}
