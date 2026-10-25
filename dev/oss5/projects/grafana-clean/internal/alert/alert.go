// Package alert implements a small alerting engine: threshold conditions over
// DataFrame results, the ngalert style state machine and the delivery of fired
// and resolved events through a notifier interface.
//
// The state machine, the gap policies and the "for" grace period follow the
// publicly documented behaviour of Grafana unified alerting as summarised in
// projects/software/oss5/reports/GRA-A1-analysis.md. The code is an original implementation
// written for this project.
package alert

import (
	"encoding/json"
	"errors"
	"fmt"
	"strings"
	"time"

	"example.com/grafana-clean/internal/dataframe"
)

// State is the lifecycle state of one alert instance, that is of one label set
// of one rule.
type State string

// The states of the machine.
const (
	// StateNormal means the condition is false.
	StateNormal State = "normal"
	// StatePending means the condition is true but has been true for less
	// time than the "for" duration of the rule.
	StatePending State = "pending"
	// StateAlerting means the condition has been true for at least the "for"
	// duration of the rule.
	StateAlerting State = "alerting"
	// StateNoData means the frame held no usable value.
	StateNoData State = "nodata"
	// StateError means the condition could not be evaluated.
	StateError State = "error"
)

// States returns every state in a stable order.
func States() []State {
	return []State{StateNormal, StatePending, StateAlerting, StateNoData, StateError}
}

// Valid reports whether s is a known state.
func (s State) Valid() bool {
	switch s {
	case StateNormal, StatePending, StateAlerting, StateNoData, StateError:
		return true
	}
	return false
}

// IsFiring reports whether the state counts as an active alert for
// notifications. Alerting, NoData and Error fire; Normal and Pending do not.
func (s State) IsFiring() bool {
	return s == StateAlerting || s == StateNoData || s == StateError
}

// ParseState converts a serialized state name into a State.
func ParseState(s string) (State, error) {
	state := State(s)
	if !state.Valid() {
		return "", fmt.Errorf("alert: unknown state %q", s)
	}
	return state, nil
}

// Sentinel errors returned by this package.
var (
	// ErrNoValues is returned when a reducer is applied to no values.
	ErrNoValues = errors.New("alert: no values to reduce")
	// ErrInvalidRule is returned for a rule that cannot be used.
	ErrInvalidRule = errors.New("alert: invalid rule")
	// ErrFieldMissing is returned when the configured value field is not in
	// the frame.
	ErrFieldMissing = errors.New("alert: value field not in frame")
)

// Comparator is one of the threshold comparison operators.
type Comparator int

// The supported comparisons. CmpUnset is the zero value and is invalid, so a
// rule without an explicit comparison is rejected instead of silently using an
// operator.
const (
	CmpUnset Comparator = iota
	// CmpGT matches when the value is greater than the threshold.
	CmpGT
	// CmpGTE matches when the value is at least the threshold.
	CmpGTE
	// CmpLT matches when the value is less than the threshold.
	CmpLT
	// CmpLTE matches when the value is at most the threshold.
	CmpLTE
	// CmpEQ matches when the value equals the threshold.
	CmpEQ
	// CmpNE matches when the value differs from the threshold.
	CmpNE
)

var comparatorNames = map[Comparator]string{
	CmpGT:  "gt",
	CmpGTE: "gte",
	CmpLT:  "lt",
	CmpLTE: "lte",
	CmpEQ:  "eq",
	CmpNE:  "ne",
}

var comparatorSymbols = map[Comparator]string{
	CmpGT:  ">",
	CmpGTE: ">=",
	CmpLT:  "<",
	CmpLTE: "<=",
	CmpEQ:  "==",
	CmpNE:  "!=",
}

func (c Comparator) String() string {
	if name, ok := comparatorNames[c]; ok {
		return name
	}
	return fmt.Sprintf("Comparator(%d)", int(c))
}

// Symbol returns the infix symbol of the comparison.
func (c Comparator) Symbol() string {
	if symbol, ok := comparatorSymbols[c]; ok {
		return symbol
	}
	return "?"
}

// Valid reports whether the comparator is a usable comparison.
func (c Comparator) Valid() bool {
	return c >= CmpGT && c <= CmpNE
}

// ParseComparator converts a serialized comparison name, such as "gt", into a
// Comparator. Names are matched case insensitively.
func ParseComparator(s string) (Comparator, error) {
	for code, name := range comparatorNames {
		if name == lower(s) {
			return code, nil
		}
	}
	return CmpUnset, fmt.Errorf("alert: unknown comparison %q", s)
}

func lower(s string) string {
	out := []byte(s)
	for i, b := range out {
		if b >= 'A' && b <= 'Z' {
			out[i] = b + ('a' - 'A')
		}
	}
	return string(out)
}

// Eval applies the comparison to a value and a threshold.
func (c Comparator) Eval(value, threshold float64) bool {
	switch c {
	case CmpGT:
		return value > threshold
	case CmpGTE:
		return value >= threshold
	case CmpLT:
		return value < threshold
	case CmpLTE:
		return value <= threshold
	case CmpEQ:
		return value == threshold
	case CmpNE:
		return value != threshold
	}
	return false
}

// MarshalJSON renders the comparison as its name.
func (c Comparator) MarshalJSON() ([]byte, error) {
	return json.Marshal(c.String())
}

// UnmarshalJSON parses the comparison name.
func (c *Comparator) UnmarshalJSON(data []byte) error {
	var name string
	if err := json.Unmarshal(data, &name); err != nil {
		return err
	}
	parsed, err := ParseComparator(name)
	if err != nil {
		return err
	}
	*c = parsed
	return nil
}

// Reducer collapses the values of one instance into a single number.
type Reducer int

// The supported reducers. ReduceLast is the zero value, so a rule without an
// explicit reducer keeps the newest value.
const (
	// ReduceLast keeps the newest value.
	ReduceLast Reducer = iota
	// ReduceAvg averages the values.
	ReduceAvg
	// ReduceMin keeps the smallest value.
	ReduceMin
	// ReduceMax keeps the largest value.
	ReduceMax
	// ReduceSum adds the values.
	ReduceSum
	// ReduceCount counts the values.
	ReduceCount
)

func (r Reducer) String() string {
	switch r {
	case ReduceLast:
		return "last"
	case ReduceAvg:
		return "avg"
	case ReduceMin:
		return "min"
	case ReduceMax:
		return "max"
	case ReduceSum:
		return "sum"
	case ReduceCount:
		return "count"
	}
	return fmt.Sprintf("Reducer(%d)", int(r))
}

// Valid reports whether the reducer is usable.
func (r Reducer) Valid() bool {
	return r >= ReduceLast && r <= ReduceCount
}

// ParseReducer converts a serialized reducer name into a Reducer.
func ParseReducer(s string) (Reducer, error) {
	for code := Reducer(ReduceLast); code <= ReduceCount; code++ {
		if code.String() == lower(s) {
			return code, nil
		}
	}
	return Reducer(-1), fmt.Errorf("alert: unknown reducer %q", s)
}

// Apply reduces the values. An empty slice reports ErrNoValues.
func (r Reducer) Apply(values []float64) (float64, error) {
	if len(values) == 0 {
		return 0, ErrNoValues
	}
	switch r {
	case ReduceLast:
		return values[len(values)-1], nil
	case ReduceCount:
		return float64(len(values)), nil
	}
	var total float64
	for _, v := range values {
		total += v
	}
	switch r {
	case ReduceSum:
		return total, nil
	case ReduceAvg:
		return total / float64(len(values)), nil
	case ReduceMin:
		min := values[0]
		for _, v := range values[1:] {
			if v < min {
				min = v
			}
		}
		return min, nil
	case ReduceMax:
		max := values[0]
		for _, v := range values[1:] {
			if v > max {
				max = v
			}
		}
		return max, nil
	}
	return 0, fmt.Errorf("alert: unknown reducer %d", int(r))
}

// MarshalJSON renders the reducer as its name.
func (r Reducer) MarshalJSON() ([]byte, error) {
	return json.Marshal(r.String())
}

// UnmarshalJSON parses the reducer name.
func (r *Reducer) UnmarshalJSON(data []byte) error {
	var name string
	if err := json.Unmarshal(data, &name); err != nil {
		return err
	}
	parsed, err := ParseReducer(name)
	if err != nil {
		return err
	}
	*r = parsed
	return nil
}

// GapPolicy decides what happens to the state of an instance when the frame
// holds no usable value or when the condition cannot be evaluated.
type GapPolicy string

// The supported gap policies. The empty policy behaves like GapAlerting, which
// is the default of the upstream engine.
const (
	// GapAlerting moves the state to NoData or Error, which notifies.
	GapAlerting GapPolicy = "alerting"
	// GapNormal moves the state to Normal.
	GapNormal GapPolicy = "normal"
	// GapKeepLast leaves the state untouched.
	GapKeepLast GapPolicy = "keep_last"
)

// GapPolicies lists every gap policy in a stable order.
func GapPolicies() []GapPolicy {
	return []GapPolicy{GapAlerting, GapNormal, GapKeepLast}
}

// Valid reports whether p is a supported gap policy.
func (p GapPolicy) Valid() bool {
	switch p {
	case GapAlerting, GapNormal, GapKeepLast:
		return true
	}
	return false
}

// ParseGapPolicy converts a serialized policy name into a GapPolicy.
func ParseGapPolicy(s string) (GapPolicy, error) {
	policy := GapPolicy(lower(s))
	if !policy.Valid() {
		return "", fmt.Errorf("alert: unknown gap policy %q", s)
	}
	return policy, nil
}

// withDefault resolves an empty or unusable policy to the default.
func (p GapPolicy) withDefault() GapPolicy {
	if !p.Valid() {
		return GapAlerting
	}
	return p
}

// Condition is a threshold test over the values of one instance.
//
// Field names the column that holds the value. When it is empty the engine
// picks the first numeric field of the frame, or the first string field when
// there is none. Reducer collapses the values of the instance into one number,
// defaulting to the newest value, and Comparator and Threshold decide whether
// that number trips the rule.
type Condition struct {
	Field      string     `json:"field,omitempty"`
	Reducer    Reducer    `json:"reducer,omitempty"`
	Comparator Comparator `json:"comparison"`
	Threshold  float64    `json:"threshold"`
}

// Validate reports whether the condition can be evaluated.
func (c Condition) Validate() error {
	if !c.Comparator.Valid() {
		return fmt.Errorf("%w: condition needs a comparison such as \"gt\"", ErrInvalidRule)
	}
	if !c.Reducer.Valid() {
		return fmt.Errorf("%w: condition reducer is unknown", ErrInvalidRule)
	}
	return nil
}

// Evaluate reduces the values and reports whether the condition holds.
func (c Condition) Evaluate(values []float64) (float64, bool, error) {
	value, err := c.Reducer.Apply(values)
	if err != nil {
		return 0, false, err
	}
	return value, c.Comparator.Eval(value, c.Threshold), nil
}

// Describe renders the condition for logs and event reasons, for example
// "avg(cpu) > 3". The field name is used when the condition does not name a
// field itself.
func (c Condition) Describe(fieldName string) string {
	name := c.Field
	if name == "" {
		name = fieldName
	}
	if name == "" {
		name = "value"
	}
	return fmt.Sprintf("%s(%s) %s %s", c.Reducer, name, c.Comparator.Symbol(), dataframe.FormatFloat(c.Threshold))
}

// DescribeValue renders the condition together with the value that was tested,
// for example "last(value)=0.9 > 0.8".
func (c Condition) DescribeValue(fieldName string, value float64) string {
	return fmt.Sprintf("%s=%s", c.Describe(fieldName), dataframe.FormatFloat(value))
}

// Rule is one alert definition together with the query selection and the
// labelling it applies to every instance it produces.
//
// Match holds label equality tests the data source applies to the query.
// Labels are attached to every instance of the rule and win over the labels
// that come with the series.
type Rule struct {
	Name       string            `json:"name"`
	Datasource string            `json:"datasource,omitempty"`
	Match      map[string]string `json:"match,omitempty"`
	Labels     map[string]string `json:"labels,omitempty"`
	Condition  Condition         `json:"condition"`
	For        time.Duration     `json:"for,omitempty"`
	OnNoData   GapPolicy         `json:"noData,omitempty"`
	OnError    GapPolicy         `json:"error,omitempty"`
}

// Validate reports whether the rule can be evaluated by an Engine.
func (r Rule) Validate() error {
	if strings.TrimSpace(r.Name) == "" {
		return fmt.Errorf("%w: name is empty", ErrInvalidRule)
	}
	if err := r.Condition.Validate(); err != nil {
		return err
	}
	if r.OnNoData != "" && !r.OnNoData.Valid() {
		return fmt.Errorf("%w: no data policy %q is unknown", ErrInvalidRule, r.OnNoData)
	}
	if r.OnError != "" && !r.OnError.Valid() {
		return fmt.Errorf("%w: error policy %q is unknown", ErrInvalidRule, r.OnError)
	}
	if err := validateLabels("match", r.Match); err != nil {
		return err
	}
	return validateLabels("labels", r.Labels)
}

func validateLabels(kind string, labels map[string]string) error {
	for k, v := range labels {
		if strings.TrimSpace(k) == "" {
			return fmt.Errorf("%w: %s has an empty key", ErrInvalidRule, kind)
		}
		if v == "" {
			return fmt.Errorf("%w: %s[%q] has an empty value", ErrInvalidRule, kind, k)
		}
	}
	return nil
}

// NoDataPolicy returns the policy that applies when a frame holds no value,
// with the default applied.
func (r Rule) NoDataPolicy() GapPolicy {
	return r.OnNoData.withDefault()
}

// ErrorPolicy returns the policy that applies when the condition cannot be
// evaluated, with the default applied.
func (r Rule) ErrorPolicy() GapPolicy {
	return r.OnError.withDefault()
}

// ruleJSON is Rule with the "for" duration rendered as a string.
type ruleJSON struct {
	Name       string            `json:"name"`
	Datasource string            `json:"datasource,omitempty"`
	Match      map[string]string `json:"match,omitempty"`
	Labels     map[string]string `json:"labels,omitempty"`
	Condition  Condition         `json:"condition"`
	For        durationString    `json:"for,omitempty"`
	OnNoData   GapPolicy         `json:"noData,omitempty"`
	OnError    GapPolicy         `json:"error,omitempty"`
}

// durationString is a time.Duration that encodes as a Go duration string such
// as "2m" and also accepts a plain number of nanoseconds.
type durationString time.Duration

// UnmarshalJSON accepts "2m", "500ms", "0" or a number of nanoseconds.
func (d *durationString) UnmarshalJSON(data []byte) error {
	var text string
	if err := json.Unmarshal(data, &text); err == nil {
		text = strings.TrimSpace(text)
		if text == "" {
			*d = 0
			return nil
		}
		parsed, err := time.ParseDuration(text)
		if err != nil {
			return fmt.Errorf("alert: invalid duration %q: %w", text, err)
		}
		*d = durationString(parsed)
		return nil
	}
	var nanos int64
	if err := json.Unmarshal(data, &nanos); err != nil {
		return fmt.Errorf("alert: \"for\" must be a duration string or nanoseconds")
	}
	*d = durationString(nanos)
	return nil
}

// MarshalJSON renders the duration as a Go duration string.
func (d durationString) MarshalJSON() ([]byte, error) {
	return json.Marshal(time.Duration(d).String())
}

// UnmarshalJSON decodes a rule, allowing the "for" duration to be a string.
func (r *Rule) UnmarshalJSON(data []byte) error {
	var raw ruleJSON
	if err := json.Unmarshal(data, &raw); err != nil {
		return err
	}
	*r = Rule{
		Name:       raw.Name,
		Datasource: raw.Datasource,
		Match:      raw.Match,
		Labels:     raw.Labels,
		Condition:  raw.Condition,
		For:        time.Duration(raw.For),
		OnNoData:   raw.OnNoData,
		OnError:    raw.OnError,
	}
	return nil
}

// MarshalJSON encodes a rule, rendering the "for" duration as a string.
func (r Rule) MarshalJSON() ([]byte, error) {
	return json.Marshal(ruleJSON{
		Name:       r.Name,
		Datasource: r.Datasource,
		Match:      r.Match,
		Labels:     r.Labels,
		Condition:  r.Condition,
		For:        durationString(r.For),
		OnNoData:   r.OnNoData,
		OnError:    r.OnError,
	})
}

// DecodeRule decodes a rule from JSON.
func DecodeRule(data []byte) (Rule, error) {
	var rule Rule
	if err := json.Unmarshal(data, &rule); err != nil {
		return Rule{}, err
	}
	return rule, nil
}

// DecodeRules decodes a JSON array of rules and validates each one.
func DecodeRules(data []byte) ([]Rule, error) {
	var rules []Rule
	if err := json.Unmarshal(data, &rules); err != nil {
		return nil, err
	}
	for i, rule := range rules {
		if err := rule.Validate(); err != nil {
			return nil, fmt.Errorf("alert: rule %d (%s): %w", i, rule.Name, err)
		}
	}
	return rules, nil
}
