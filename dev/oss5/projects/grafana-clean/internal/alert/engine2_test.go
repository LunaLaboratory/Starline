package alert

import (
	"context"
	"errors"
	"testing"

	"example.com/grafana-clean/internal/dataframe"
)

// recordingNotifier remembers what it was told and can fail on demand.
type recordingNotifier struct {
	events []Event
	calls  int
	err    error
}

func (n *recordingNotifier) Notify(_ context.Context, events []Event) error {
	n.calls++
	n.events = append(n.events, events...)
	return n.err
}

func TestEngineMultipleInstances(t *testing.T) {
	engine := highCPU(t, 0)
	events, err := engine.Evaluate(context.Background(),
		cpuFrame(t, point{host: "a", value: 0.9}, point{host: "b", value: 0.1}),
		at(t, "2026-10-11T10:00:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got := stateOf(t, engine, "host=a"); got != StateAlerting {
		t.Errorf("host a state = %s, want alerting", got)
	}
	if got := stateOf(t, engine, "host=b"); got != StateNormal {
		t.Errorf("host b state = %s, want normal", got)
	}
	if len(events) != 1 || events[0].Instance != "host=a" {
		t.Fatalf("events = %v, want one fired event for host=a", events)
	}
	if events[0].Labels["host"] != "a" {
		t.Errorf("event labels = %v", events[0].Labels)
	}
	instances := engine.Instances()
	if len(instances) != 2 {
		t.Fatalf("instances = %d, want 2", len(instances))
	}
	if instances[0].Key != "host=a" || instances[1].Key != "host=b" {
		t.Errorf("instances are not ordered by key: %v, %v", instances[0].Key, instances[1].Key)
	}
	if instances[0].Value != 0.9 || instances[1].Value != 0.1 {
		t.Errorf("values = %v, %v", instances[0].Value, instances[1].Value)
	}
	// A later evaluation keeps the instances apart and only resolves the one
	// that stopped matching.
	events, err = engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.1}), at(t, "2026-10-11T10:01:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if len(events) != 2 {
		t.Fatalf("events = %v, want a resolution for host=a and a no data alert for host=b", events)
	}
	if events[0].Type != EventResolved || events[0].Instance != "host=a" {
		t.Errorf("first event = %v, want resolved for host=a", events[0])
	}
	if events[1].Type != EventFired || events[1].Instance != "host=b" {
		t.Errorf("second event = %v, want fired for host=b", events[1])
	}
	if got := stateOf(t, engine, "host=b"); got != StateNoData {
		t.Errorf("host b went stale and should be nodata, got %s", got)
	}
}

func TestEngineRuleLabels(t *testing.T) {
	rule := highCPU(t, 0).Rule()
	rule.Labels = map[string]string{"team": "infra", "host": "from-rule"}
	engine, err := NewEngine(rule, nil)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	if _, err := engine.Evaluate(context.Background(),
		cpuFrame(t, point{host: "a", value: 0.9}, point{host: "b", value: 0.9}),
		at(t, "2026-10-11T10:00:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	instances := engine.Instances()
	if len(instances) != 2 {
		t.Fatalf("instances = %d, want 2 (row labels win over the rule labels)", len(instances))
	}
	if instances[0].Key != "host=a,team=infra" || instances[1].Key != "host=b,team=infra" {
		t.Errorf("keys = %q, %q", instances[0].Key, instances[1].Key)
	}
	if instances[0].Labels["host"] != "a" {
		t.Errorf("row label lost: %v", instances[0].Labels)
	}
	if instances[0].Labels["team"] != "infra" {
		t.Errorf("rule label lost: %v", instances[0].Labels)
	}
	// Without any string column there is exactly one instance.
	bare, err := dataframe.NewField("value", dataframe.FieldTypeNumber, 0.9)
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	frame, err := dataframe.NewDataFrame("cpu", bare)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if _, err := engine.Evaluate(context.Background(), frame, at(t, "2026-10-11T10:01:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if _, ok := engine.Instance(instanceKey(rule.Labels)); !ok {
		t.Errorf("the single instance key is %q, want %q", instanceKey(rule.Labels), instanceKey(rule.Labels))
	}
}

func TestEngineValueFieldSelection(t *testing.T) {
	host, err := dataframe.NewField("host", dataframe.FieldTypeString, "a", "a")
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	load, err := dataframe.NewField("load", dataframe.FieldTypeNumber, 0.1, 0.9)
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	cpu, err := dataframe.NewField("cpu", dataframe.FieldTypeNumber, 0.2, 0.9)
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	frame, err := dataframe.NewDataFrame("m", host, load, cpu)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	// The first numeric column is the value when the rule names none.
	engine := highCPU(t, 0)
	engine.rule.Condition.Field = ""
	events, err := engine.Evaluate(context.Background(), frame, at(t, "2026-10-11T10:00:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if len(events) != 1 || events[0].Reason != "last(load) > 0.8=0.9" {
		t.Errorf("events = %v, want the last value of load (0.9) to fire", events)
	}
	// A named column overrides the default.
	rule := engine.Rule()
	rule.Condition.Field = "cpu"
	named, err := NewEngine(rule, nil)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	if _, err := named.Evaluate(context.Background(), frame, at(t, "2026-10-11T10:00:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got, _ := named.Instance("host=a"); got.Value != 0.9 {
		t.Errorf("value = %v, want the last value of cpu", got.Value)
	}
	// A numeric string column is used when there is no numeric column.
	textValue, err := dataframe.NewField("value", dataframe.FieldTypeString, "0.1", "0.95")
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	hostOne, err := dataframe.NewField("host", dataframe.FieldTypeString, "a", "a")
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	textFrame, err := dataframe.NewDataFrame("m", hostOne, textValue)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	textEngine, err := NewEngine(Rule{
		Name:      "text-cpu",
		Condition: Condition{Reducer: ReduceLast, Comparator: CmpGT, Threshold: 0.8},
	}, nil)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	events, err = textEngine.Evaluate(context.Background(), textFrame, at(t, "2026-10-11T10:00:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if len(events) != 1 {
		t.Fatalf("events = %v, want one fired event", events)
	}
	if events[0].Value != 0.95 {
		t.Errorf("value = %v, want 0.95 read from a string column", events[0].Value)
	}
	// A frame without any numeric column is no data, not an error.
	words, err := dataframe.NewField("word", dataframe.FieldTypeString, "a", "b")
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	wordFrame, err := dataframe.NewDataFrame("m", words)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if _, err := textEngine.Evaluate(context.Background(), wordFrame, at(t, "2026-10-11T10:01:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got, _ := textEngine.Instance("host=a"); got.State != StateNoData {
		t.Errorf("state = %s, want nodata", got.State)
	}
}

func TestEngineReducerOverRows(t *testing.T) {
	host, err := dataframe.NewField("host", dataframe.FieldTypeString, "a", "a", "a")
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	value, err := dataframe.NewField("value", dataframe.FieldTypeNumber, 0.1, 0.2, 0.3)
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	frame, err := dataframe.NewDataFrame("m", host, value)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	rule := Rule{
		Name:      "avg-cpu",
		Condition: Condition{Field: "value", Reducer: ReduceAvg, Comparator: CmpGT, Threshold: 0.15},
	}
	engine, err := NewEngine(rule, nil)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	events, err := engine.Evaluate(context.Background(), frame, at(t, "2026-10-11T10:00:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if len(events) != 1 || events[0].Value-0.2 > 1e-12 || 0.2-events[0].Value > 1e-12 {
		t.Fatalf("events = %v, want the average of the three rows", events)
	}
	// ReduceCount counts the rows of the instance.
	countRule := Rule{
		Name:      "many-rows",
		Condition: Condition{Field: "value", Reducer: ReduceCount, Comparator: CmpGTE, Threshold: 3},
	}
	counter, err := NewEngine(countRule, nil)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	if _, err := counter.Evaluate(context.Background(), frame, at(t, "2026-10-11T10:00:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got, _ := counter.Instance("host=a"); got.State != StateAlerting || got.Value != 3 {
		t.Errorf("instance = %s, want alerting with a count of 3", got)
	}
}

func TestEngineNotifier(t *testing.T) {
	notifier := &recordingNotifier{}
	engine, err := NewEngine(highCPU(t, 0).Rule(), notifier)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	events, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:00:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if notifier.calls != 1 || len(notifier.events) != len(events) {
		t.Fatalf("notifier saw %d calls and %d events, want 1 and %d", notifier.calls, len(notifier.events), len(events))
	}
	// A still firing instance is not notified again.
	if _, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.95}), at(t, "2026-10-11T10:01:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if notifier.calls != 1 {
		t.Errorf("notifier was called %d times, want 1", notifier.calls)
	}
	// A notifier failure is reported to the caller.
	notifier.err = errors.New("webhook is down")
	if _, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.1}), at(t, "2026-10-11T10:02:00Z")); err == nil {
		t.Error("a notifier failure was swallowed")
	}
	// A nil context is allowed.
	notifier.err = nil
	if _, err := engine.Evaluate(nil, cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:03:00Z")); err != nil {
		t.Fatalf("Evaluate with a nil context: %v", err)
	}
}

func TestEngineInstanceAccessAndValidation(t *testing.T) {
	engine := highCPU(t, 0)
	if _, ok := engine.Instance("host=a"); ok {
		t.Error("an unknown instance resolved")
	}
	if _, err := NewEngine(Rule{Name: "bad"}, nil); err == nil {
		t.Error("NewEngine with an invalid rule succeeded, want error")
	}
	if _, err := NewEngine(Rule{Name: "", Condition: Condition{Comparator: CmpGT}}, nil); err == nil {
		t.Error("NewEngine with a nameless rule succeeded, want error")
	}
	// Instances are copies, so a caller cannot corrupt the engine.
	if _, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:00:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	first, ok := engine.Instance("host=a")
	if !ok {
		t.Fatal("instance host=a is missing")
	}
	first.State = StateNormal
	first.Labels["host"] = "tampered"
	again, _ := engine.Instance("host=a")
	if again.State != StateAlerting {
		t.Error("mutating a returned instance changed the engine")
	}
	if again.Labels["host"] != "a" {
		t.Errorf("labels = %v", again.Labels)
	}
	if got := again.String(); got == "" {
		t.Error("Instance.String() is empty")
	}
}
