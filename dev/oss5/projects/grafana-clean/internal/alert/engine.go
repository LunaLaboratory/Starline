package alert

import (
	"context"
	"fmt"
	"sort"
	"strings"
	"time"

	"example.com/grafana-clean/internal/dataframe"
)

// EventType names what happened to an instance.
type EventType string

// The event types.
const (
	// EventFired is recorded when an instance enters a firing state.
	EventFired EventType = "fired"
	// EventResolved is recorded when a firing instance leaves firing.
	EventResolved EventType = "resolved"
)

// Event is one state change that a notifier should hear about.
type Event struct {
	Type     EventType         `json:"type"`
	Rule     string            `json:"rule"`
	Instance string            `json:"instance"`
	Labels   map[string]string `json:"labels,omitempty"`
	State    State             `json:"state"`
	Previous State             `json:"previous"`
	Value    float64           `json:"value"`
	At       time.Time         `json:"at"`
	Reason   string            `json:"reason,omitempty"`
}

// String renders the event for a log line.
func (e Event) String() string {
	labels := e.Labels
	if len(labels) == 0 {
		labels = map[string]string{}
	}
	return fmt.Sprintf("%s %s instance=%q state=%s->%s value=%s at=%s",
		e.Type, e.Rule, e.Instance, e.Previous, e.State,
		dataframe.FormatFloat(e.Value), e.At.UTC().Format(time.RFC3339))
}

// Notifier delivers alert events. Implementations live outside this package:
// a webhook sender, a mail sender, a log sink. A nil notifier disables
// delivery, which is what the default engine uses.
type Notifier interface {
	Notify(ctx context.Context, events []Event) error
}

// Instance is the runtime state of one label set of one rule.
type Instance struct {
	Key      string            `json:"key"`
	Labels   map[string]string `json:"labels,omitempty"`
	State    State             `json:"state"`
	Value    float64           `json:"value"`
	Since    time.Time         `json:"since"`
	LastEval time.Time         `json:"lastEval"`
}

// String renders the instance for a log line.
func (i Instance) String() string {
	return fmt.Sprintf("instance=%q state=%s value=%s since=%s",
		i.Key, i.State, dataframe.FormatFloat(i.Value), i.Since.UTC().Format(time.RFC3339))
}

// clone returns a copy that shares nothing with the engine.
func (i Instance) clone() Instance {
	out := i
	if i.Labels != nil {
		out.Labels = make(map[string]string, len(i.Labels))
		for k, v := range i.Labels {
			out.Labels[k] = v
		}
	}
	return out
}

// Engine advances the state machine of one rule.
//
// It holds one instance per label set. Instances are never removed, so a
// series that stops reporting keeps its last state until the frame or the
// error path moves it again.
type Engine struct {
	rule      Rule
	notifier  Notifier
	instances map[string]*Instance
	order     []string
	history   []Event
}

// NewEngine builds an engine for a rule. A nil notifier disables delivery.
func NewEngine(rule Rule, notifier Notifier) (*Engine, error) {
	if err := rule.Validate(); err != nil {
		return nil, err
	}
	return &Engine{
		rule:      rule,
		notifier:  notifier,
		instances: make(map[string]*Instance),
	}, nil
}

// Rule returns the rule the engine evaluates.
func (e *Engine) Rule() Rule { return e.rule }

// Reset drops every instance and the recorded history.
func (e *Engine) Reset() {
	e.instances = make(map[string]*Instance)
	e.order = nil
	e.history = nil
}

// Events returns the recorded events in order.
func (e *Engine) Events() []Event {
	out := make([]Event, len(e.history))
	copy(out, e.history)
	return out
}

// Instance returns the current state of one instance.
func (e *Engine) Instance(key string) (Instance, bool) {
	inst, ok := e.instances[key]
	if !ok {
		return Instance{}, false
	}
	return inst.clone(), true
}

// Instances returns every instance ordered by key.
func (e *Engine) Instances() []Instance {
	out := make([]Instance, 0, len(e.instances))
	for _, key := range e.order {
		if inst, ok := e.instances[key]; ok {
			out = append(out, inst.clone())
		}
	}
	return out
}

// Evaluate advances the state machine with the frame produced for time now.
//
// Every row of the frame contributes to exactly one instance, keyed by the
// labels of the row merged over the labels of the rule. The values of the rows
// of an instance are reduced and compared against the threshold of the rule.
//
// The returned events are also recorded by the engine and handed to the
// notifier of the rule when it has one. Errors are reported when the rule is
// not usable, when the frame is not usable or when a value cannot be read as a
// number; the error policies of the rule are applied through EvaluateError.
func (e *Engine) Evaluate(ctx context.Context, df *dataframe.DataFrame, now time.Time) ([]Event, error) {
	if ctx == nil {
		ctx = context.Background()
	}
	if df != nil {
		if err := df.Validate(); err != nil {
			return nil, err
		}
	}
	results, fieldName, err := e.splitFrame(df)
	if err != nil {
		return nil, err
	}
	return e.step(ctx, results, fieldName, now)
}

// EvaluateError moves every instance according to the error policy of the
// rule. It is the entry point for a query that failed or a condition that
// could not be run.
func (e *Engine) EvaluateError(ctx context.Context, cause error, now time.Time) ([]Event, error) {
	if ctx == nil {
		ctx = context.Background()
	}
	events := make([]Event, 0, len(e.order))
	for _, key := range sortedKeys(e.instances) {
		inst := e.instances[key]
		target := e.rule.ErrorPolicy().errorPolicyTarget(inst)
		value := 0.0
		if inst != nil && target == StateError {
			value = inst.Value
		}
		reason := "condition could not be evaluated"
		if cause != nil {
			reason = cause.Error()
		}
		if event, ok := e.transition(inst, target, value, now, reason); ok {
			events = append(events, event)
		}
	}
	return e.record(ctx, events)
}

// targetOnGap maps a gap policy onto the state an instance should take. A nil
// instance only exists when the frame was empty from the start, so it is
// created on demand by the caller.
func (p GapPolicy) targetOnGap(inst *Instance) State {
	switch p {
	case GapNormal:
		return StateNormal
	case GapKeepLast:
		if inst == nil {
			return StateNormal
		}
		return inst.State
	default:
		return StateNoData
	}
}

// errorPolicyTarget maps the error policy onto a state. The policy that keeps
// the state is the same shape as the gap policy, so the mapping is shared.
func (p GapPolicy) errorPolicyTarget(inst *Instance) State {
	switch p {
	case GapNormal:
		return StateNormal
	case GapKeepLast:
		if inst == nil {
			return StateNormal
		}
		return inst.State
	default:
		return StateError
	}
}

// instanceValues is the collected numeric input of one instance.
type instanceValues struct {
	labels  map[string]string
	values  []float64
	present bool
}

// splitFrame groups the rows of a frame per instance and collects the numeric
// value of every row. It also returns the name of the column that holds the
// value, which the event reasons quote.
func (e *Engine) splitFrame(df *dataframe.DataFrame) (map[string]*instanceValues, string, error) {
	values := make(map[string]*instanceValues)
	if df == nil || df.Len() == 0 {
		return values, "", nil
	}
	valueField, err := e.resolveValueField(df)
	if err != nil {
		return nil, "", err
	}
	if valueField == nil {
		return values, "", nil
	}
	labelFields := e.labelFields(df, valueField)
	for row := 0; row < df.Len(); row++ {
		labels := e.rowLabels(row, labelFields, valueField.Name)
		key := instanceKey(labels)
		entry, ok := values[key]
		if !ok {
			entry = &instanceValues{labels: labels}
			values[key] = entry
		}
		entry.present = true
		if valueField.IsNull(row) {
			continue
		}
		number, err := valueField.Number(row)
		if err != nil {
			return nil, "", fmt.Errorf("alert: rule %q field %q row %d: %w", e.rule.Name, valueField.Name, row, err)
		}
		entry.values = append(entry.values, number)
	}
	return values, valueField.Name, nil
}

// resolveValueField picks the column that holds the value of the rule.
func (e *Engine) resolveValueField(df *dataframe.DataFrame) (*dataframe.Field, error) {
	if name := e.rule.Condition.Field; name != "" {
		field, err := df.Field(name)
		if err != nil {
			return nil, fmt.Errorf("%w: rule %q needs %q", ErrFieldMissing, e.rule.Name, name)
		}
		return field, nil
	}
	for _, field := range df.Fields {
		if field.Type == dataframe.FieldTypeNumber {
			return field, nil
		}
	}
	// Without a numeric column, the value may be a string column that holds
	// numbers, for example a CSV import or a label style export.
	for _, field := range df.Fields {
		if field.Type != dataframe.FieldTypeString {
			continue
		}
		if numericField(field) {
			return field, nil
		}
	}
	return nil, nil
}

// numericField reports whether every value of a string field reads as a number.
func numericField(field *dataframe.Field) bool {
	for i := 0; i < field.Len(); i++ {
		if field.IsNull(i) {
			continue
		}
		if _, err := field.Number(i); err != nil {
			return false
		}
	}
	return true
}

// labelFields are the string columns that are not the value column.
func (e *Engine) labelFields(df *dataframe.DataFrame, valueField *dataframe.Field) []*dataframe.Field {
	var out []*dataframe.Field
	for _, field := range df.Fields {
		if field.Type != dataframe.FieldTypeString {
			continue
		}
		if valueField != nil && field.Name == valueField.Name {
			continue
		}
		out = append(out, field)
	}
	return out
}

// rowLabels merges the labels of the rule with the string columns of a row. The
// row labels win, so a series can override a label of the rule.
func (e *Engine) rowLabels(row int, labelFields []*dataframe.Field, valueFieldName string) map[string]string {
	out := make(map[string]string, len(e.rule.Labels)+len(labelFields))
	for k, v := range e.rule.Labels {
		out[k] = v
	}
	for _, field := range labelFields {
		if field.Name == valueFieldName {
			continue
		}
		if field.IsNull(row) {
			continue
		}
		text, err := field.Text(row)
		if err != nil {
			continue
		}
		out[field.Name] = text
	}
	return out
}

// instanceKey renders a label set as a stable key.
func instanceKey(labels map[string]string) string {
	if len(labels) == 0 {
		return ""
	}
	names := make([]string, 0, len(labels))
	for name := range labels {
		names = append(names, name)
	}
	sort.Strings(names)
	parts := make([]string, 0, len(names))
	for _, name := range names {
		parts = append(parts, name+"="+labels[name])
	}
	return strings.Join(parts, ",")
}

// sortedKeys returns the instance keys of a map in a stable order.
func sortedKeys(instances map[string]*Instance) []string {
	keys := make([]string, 0, len(instances))
	for key := range instances {
		keys = append(keys, key)
	}
	sort.Strings(keys)
	return keys
}

// step applies one evaluation pass over the instances of a frame.
func (e *Engine) step(ctx context.Context, results map[string]*instanceValues, fieldName string, now time.Time) ([]Event, error) {
	events := make([]Event, 0, len(results))
	keys := make([]string, 0, len(results))
	for key := range results {
		keys = append(keys, key)
	}
	sort.Strings(keys)
	for _, key := range keys {
		result := results[key]
		inst := e.instance(key, result.labels)
		target, value, reason, err := e.decide(inst, result, fieldName, now)
		if err != nil {
			return nil, err
		}
		if event, ok := e.transition(inst, target, value, now, reason); ok {
			events = append(events, event)
		}
	}
	// Instances that the frame no longer mentions are stale.
	for _, key := range sortedKeys(e.instances) {
		if _, ok := results[key]; ok {
			continue
		}
		inst := e.instances[key]
		target := e.rule.NoDataPolicy().targetOnGap(inst)
		value := 0.0
		if target == StateNoData && inst != nil {
			value = inst.Value
		}
		if event, ok := e.transition(inst, target, value, now, "no data"); ok {
			events = append(events, event)
		}
	}
	return e.record(ctx, events)
}

// decide returns the state an instance should take for one evaluation, the
// value that goes with it and the reason a log line should quote.
func (e *Engine) decide(inst *Instance, result *instanceValues, fieldName string, now time.Time) (State, float64, string, error) {
	if !result.present || len(result.values) == 0 {
		return e.rule.NoDataPolicy().targetOnGap(inst), lastValue(inst), "no data", nil
	}
	value, match, err := e.rule.Condition.Evaluate(result.values)
	if err != nil {
		return StateError, value, e.rule.Condition.Describe(fieldName), err
	}
	reason := e.rule.Condition.DescribeValue(fieldName, value)
	if match {
		switch {
		case inst == nil, inst.State == StateNormal, inst.State == StateNoData, inst.State == StateError:
			// The condition became true, so the pending period starts now.
			if e.rule.For <= 0 {
				return StateAlerting, value, reason, nil
			}
			return StatePending, value, reason, nil
		case inst.State == StatePending:
			if now.Sub(inst.Since) >= e.rule.For {
				return StateAlerting, value, reason, nil
			}
			return StatePending, value, reason, nil
		default:
			return StateAlerting, value, reason, nil
		}
	}
	return StateNormal, value, reason, nil
}

func lastValue(inst *Instance) float64 {
	if inst == nil {
		return 0
	}
	return inst.Value
}

// transition moves one instance to a target state and returns the event that
// the move produced, if any. A move only produces an event when the instance
// starts or stops firing.
func (e *Engine) transition(inst *Instance, target State, value float64, now time.Time, reason string) (Event, bool) {
	if inst == nil {
		return Event{}, false
	}
	previous := inst.State
	inst.LastEval = now
	inst.Value = value
	if previous == target {
		return Event{}, false
	}
	inst.State = target
	inst.Since = now
	if previous.IsFiring() == target.IsFiring() {
		return Event{}, false
	}
	eventType := EventResolved
	if target.IsFiring() {
		eventType = EventFired
	}
	return Event{
		Type:     eventType,
		Rule:     e.rule.Name,
		Instance: inst.Key,
		Labels:   inst.Labels,
		State:    target,
		Previous: previous,
		Value:    value,
		At:       now,
		Reason:   reason,
	}, true
}

// record keeps events in the history and hands them to the notifier.
func (e *Engine) record(ctx context.Context, events []Event) ([]Event, error) {
	if len(events) == 0 {
		return nil, nil
	}
	e.history = append(e.history, events...)
	if e.notifier != nil {
		if err := e.notifier.Notify(ctx, events); err != nil {
			return events, fmt.Errorf("alert: rule %q notifier: %w", e.rule.Name, err)
		}
	}
	return events, nil
}

// instance returns the instance of a label set, creating it in the Normal
// state when it is seen for the first time.
func (e *Engine) instance(key string, labels map[string]string) *Instance {
	if inst, ok := e.instances[key]; ok {
		return inst
	}
	inst := &Instance{Key: key, Labels: labels, State: StateNormal}
	e.instances[key] = inst
	e.order = append(e.order, key)
	return inst
}

// <!--CONTINUE-->
