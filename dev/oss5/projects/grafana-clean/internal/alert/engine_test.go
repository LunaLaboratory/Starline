package alert

import (
	"context"
	"errors"
	"testing"
	"time"

	"example.com/grafana-clean/internal/dataframe"
)

const timeLayout = "2006-01-02T15:04:05Z"

func at(t *testing.T, s string) time.Time {
	t.Helper()
	parsed, err := time.Parse(timeLayout, s)
	if err != nil {
		t.Fatalf("time.Parse(%q): %v", s, err)
	}
	return parsed
}

// point is one row of a synthetic frame: a label value and a numeric value.
type point struct {
	host  string
	value any
}

func cpuFrame(t *testing.T, points ...point) *dataframe.DataFrame {
	t.Helper()
	hosts := make([]any, len(points))
	values := make([]any, len(points))
	for i, p := range points {
		hosts[i] = p.host
		values[i] = p.value
	}
	hostField, err := dataframe.NewField("host", dataframe.FieldTypeString, hosts...)
	if err != nil {
		t.Fatalf("host field: %v", err)
	}
	valueField, err := dataframe.NewField("value", dataframe.FieldTypeNumber, values...)
	if err != nil {
		t.Fatalf("value field: %v", err)
	}
	df, err := dataframe.NewDataFrame("cpu", hostField, valueField)
	if err != nil {
		t.Fatalf("frame: %v", err)
	}
	return df
}

func highCPU(t *testing.T, forDuration time.Duration) *Engine {
	t.Helper()
	rule := Rule{
		Name: "high-cpu",
		Condition: Condition{
			Field:      "value",
			Reducer:    ReduceLast,
			Comparator: CmpGT,
			Threshold:  0.8,
		},
		For: forDuration,
	}
	engine, err := NewEngine(rule, nil)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	return engine
}

func stateOf(t *testing.T, engine *Engine, key string) State {
	t.Helper()
	inst, ok := engine.Instance(key)
	if !ok {
		return StateNormal
	}
	return inst.State
}

func TestEngineTransitions(t *testing.T) {
	engine := highCPU(t, 2*time.Minute)
	steps := []struct {
		at    string
		value any
		want  State
		fired int
		gone  int
	}{
		{at: "2026-10-11T10:00:00Z", value: 0.1, want: StateNormal},
		{at: "2026-10-11T10:01:00Z", value: 0.9, want: StatePending},
		{at: "2026-10-11T10:02:00Z", value: 0.95, want: StatePending},
		{at: "2026-10-11T10:03:00Z", value: 0.99, want: StateAlerting, fired: 1},
		{at: "2026-10-11T10:04:00Z", value: 0.99, want: StateAlerting},
		{at: "2026-10-11T10:05:00Z", value: 0.2, want: StateNormal, gone: 1},
		{at: "2026-10-11T10:06:00Z", value: 0.9, want: StatePending},
		{at: "2026-10-11T10:07:00Z", value: 0.9, want: StatePending},
		{at: "2026-10-11T10:08:00Z", value: 0.9, want: StateAlerting, fired: 1},
	}
	for i, step := range steps {
		events, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: step.value}), at(t, step.at))
		if err != nil {
			t.Fatalf("step %d: Evaluate: %v", i, err)
		}
		if got := stateOf(t, engine, "host=a"); got != step.want {
			t.Fatalf("step %d (%s): state = %s, want %s", i, step.at, got, step.want)
		}
		fired, resolved := 0, 0
		for _, event := range events {
			switch event.Type {
			case EventFired:
				fired++
			case EventResolved:
				resolved++
			}
		}
		if fired != step.fired {
			t.Errorf("step %d (%s): fired events = %d, want %d", i, step.at, fired, step.fired)
		}
		if resolved != step.gone {
			t.Errorf("step %d (%s): resolved events = %d, want %d", i, step.at, resolved, step.gone)
		}
	}
	// The engine remembers every event in order and the instance state.
	history := engine.Events()
	if len(history) != 3 {
		t.Fatalf("history = %d events, want 3 (fired, resolved, fired)", len(history))
	}
	wantOrder := []EventType{EventFired, EventResolved, EventFired}
	for i, want := range wantOrder {
		if history[i].Type != want {
			t.Fatalf("history[%d] = %s, want %s", i, history[i].Type, want)
		}
	}
	if history[2].At != at(t, "2026-10-11T10:08:00Z") {
		t.Errorf("second fired event at %v", history[2].At)
	}
	instances := engine.Instances()
	if len(instances) != 1 {
		t.Fatalf("instances = %d, want 1", len(instances))
	}
	if instances[0].State != StateAlerting {
		t.Errorf("final state = %s, want alerting", instances[0].State)
	}
	if instances[0].Since != at(t, "2026-10-11T10:08:00Z") {
		t.Errorf("Since = %v, want 10:08", instances[0].Since)
	}
	engine.Reset()
	if len(engine.Events()) != 0 || len(engine.Instances()) != 0 {
		t.Error("Reset did not clear the engine")
	}
}

func TestEngineForBoundary(t *testing.T) {
	// A "for" of zero fires on the first matching evaluation.
	immediate := highCPU(t, 0)
	events, err := immediate.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:00:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got := stateOf(t, immediate, "host=a"); got != StateAlerting {
		t.Errorf("state = %s, want alerting with a zero grace period", got)
	}
	if len(events) != 1 || events[0].Type != EventFired {
		t.Errorf("events = %v, want one fired event", events)
	}
	// Exactly the grace period fires, one second before that it does not.
	grace := highCPU(t, time.Minute)
	_, err = grace.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:00:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got := stateOf(t, grace, "host=a"); got != StatePending {
		t.Fatalf("state = %s, want pending", got)
	}
	events, err = grace.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:00:59Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got := stateOf(t, grace, "host=a"); got != StatePending {
		t.Errorf("state = %s, want pending one second before the grace period ends", got)
	}
	if len(events) != 0 {
		t.Errorf("events = %v, want none", events)
	}
	events, err = grace.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:01:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got := stateOf(t, grace, "host=a"); got != StateAlerting {
		t.Errorf("state = %s, want alerting at the end of the grace period", got)
	}
	if len(events) != 1 {
		t.Errorf("events = %v, want exactly one fired event", events)
	}
}

func TestEngineNoDataPolicies(t *testing.T) {
	tests := []struct {
		name   string
		policy GapPolicy
		start  any
		want   State
	}{
		{name: "alerting moves a null value to nodata", policy: GapAlerting, start: 0.1, want: StateNoData},
		{name: "normal moves a null value to normal", policy: GapNormal, start: 0.1, want: StateNormal},
		{name: "keep_last keeps a null value at normal", policy: GapKeepLast, start: 0.1, want: StateNormal},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			rule := highCPU(t, 0).Rule()
			rule.OnNoData = tc.policy
			rule.Name = "policy"
			engine, err := NewEngine(rule, nil)
			if err != nil {
				t.Fatalf("NewEngine: %v", err)
			}
			if _, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: tc.start}), at(t, "2026-10-11T10:00:00Z")); err != nil {
				t.Fatalf("Evaluate: %v", err)
			}
			events, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: nil}), at(t, "2026-10-11T10:01:00Z"))
			if err != nil {
				t.Fatalf("Evaluate: %v", err)
			}
			if got := stateOf(t, engine, "host=a"); got != tc.want {
				t.Errorf("state = %s, want %s", got, tc.want)
			}
			switch {
			case tc.policy == GapAlerting && len(events) != 1:
				t.Errorf("events = %v, want one fired event", events)
			case tc.policy != GapAlerting && len(events) != 0:
				t.Errorf("events = %v, want none", events)
			}
		})
	}
}

func TestEngineNoDataWhenSeriesStops(t *testing.T) {
	engine := highCPU(t, 0)
	if _, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:00:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got := stateOf(t, engine, "host=a"); got != StateAlerting {
		t.Fatalf("state = %s, want alerting", got)
	}
	// An empty frame is no data, not a resolution.
	events, err := engine.Evaluate(context.Background(), nil, at(t, "2026-10-11T10:01:00Z"))
	if err != nil {
		t.Fatalf("Evaluate on a nil frame: %v", err)
	}
	if got := stateOf(t, engine, "host=a"); got != StateNoData {
		t.Errorf("state = %s, want nodata", got)
	}
	if len(events) != 0 {
		t.Errorf("events = %v, want none: alerting and nodata both fire", events)
	}
	// A frame without any row of the same series is also no data.
	if _, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "b", value: 0.1}), at(t, "2026-10-11T10:02:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got := stateOf(t, engine, "host=a"); got != StateNoData {
		t.Errorf("stale instance state = %s, want nodata", got)
	}
	// keep_last leaves the stale instance alone.
	rule := engine.Rule()
	rule.OnNoData = GapKeepLast
	keeper, err := NewEngine(rule, nil)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	if _, err := keeper.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:00:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if _, err := keeper.Evaluate(context.Background(), cpuFrame(t, point{host: "b", value: 0.1}), at(t, "2026-10-11T10:01:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if got := stateOf(t, keeper, "host=a"); got != StateAlerting {
		t.Errorf("keep_last state = %s, want alerting", got)
	}
}

func TestEngineErrorPolicies(t *testing.T) {
	for _, tc := range []struct {
		policy GapPolicy
		want   State
		fired  int
	}{
		{policy: GapAlerting, want: StateError, fired: 1},
		{policy: GapNormal, want: StateNormal, fired: 0},
		{policy: GapKeepLast, want: StateNormal, fired: 0},
	} {
		rule := highCPU(t, 0).Rule()
		rule.OnError = tc.policy
		engine, err := NewEngine(rule, nil)
		if err != nil {
			t.Fatalf("NewEngine: %v", err)
		}
		if _, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.1}), at(t, "2026-10-11T10:00:00Z")); err != nil {
			t.Fatalf("Evaluate: %v", err)
		}
		events, err := engine.EvaluateError(context.Background(), errors.New("query timed out"), at(t, "2026-10-11T10:01:00Z"))
		if err != nil {
			t.Fatalf("EvaluateError: %v", err)
		}
		if got := stateOf(t, engine, "host=a"); got != tc.want {
			t.Errorf("policy %q: state = %s, want %s", tc.policy, got, tc.want)
		}
		if len(events) != tc.fired {
			t.Errorf("policy %q: events = %v, want %d", tc.policy, events, tc.fired)
		}
		if tc.fired == 1 && events[0].Reason != "query timed out" {
			t.Errorf("event reason = %q", events[0].Reason)
		}
	}
	// An instance that already fires keeps firing through an error, so no new
	// event is recorded, and it resolves when the condition becomes false again.
	engine := highCPU(t, 0)
	if _, err := engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.9}), at(t, "2026-10-11T10:00:00Z")); err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	events, err := engine.EvaluateError(context.Background(), nil, at(t, "2026-10-11T10:01:00Z"))
	if err != nil {
		t.Fatalf("EvaluateError: %v", err)
	}
	if len(events) != 0 {
		t.Errorf("events = %v, want none while the instance stays firing", events)
	}
	if got := stateOf(t, engine, "host=a"); got != StateError {
		t.Errorf("state = %s, want error", got)
	}
	events, err = engine.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 0.1}), at(t, "2026-10-11T10:02:00Z"))
	if err != nil {
		t.Fatalf("Evaluate: %v", err)
	}
	if len(events) != 1 || events[0].Type != EventResolved {
		t.Errorf("events = %v, want one resolved event", events)
	}
	if got := stateOf(t, engine, "host=a"); got != StateNormal {
		t.Errorf("state = %s, want normal", got)
	}
}

func TestEngineValueFieldErrors(t *testing.T) {
	engine := highCPU(t, 0)
	rule := engine.Rule()
	missing, err := NewEngine(Rule{
		Name: "missing",
		Condition: Condition{
			Field:      "nope",
			Comparator: CmpGT,
			Threshold:  1,
		},
	}, nil)
	if err != nil {
		t.Fatalf("NewEngine: %v", err)
	}
	if _, err := missing.Evaluate(context.Background(), cpuFrame(t, point{host: "a", value: 1}), at(t, "2026-10-11T10:00:00Z")); !errors.Is(err, ErrFieldMissing) {
		t.Errorf("Evaluate error = %v, want ErrFieldMissing", err)
	}
	// A value column that cannot be read as a number fails the evaluation.
	badField, err := dataframe.NewField("value", dataframe.FieldTypeString, "not-a-number")
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	hostField, err := dataframe.NewField("host", dataframe.FieldTypeString, "a")
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	badFrame, err := dataframe.NewDataFrame("cpu", hostField, badField)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if _, err := engine.Evaluate(context.Background(), badFrame, at(t, "2026-10-11T10:00:00Z")); err == nil {
		t.Error("a frame with an unusable value column evaluated, want error")
	}
	if _, err := engine.Evaluate(context.Background(), &dataframe.DataFrame{Name: "empty"}, at(t, "2026-10-11T10:00:00Z")); err == nil {
		t.Error("an invalid frame evaluated, want error")
	}
	_ = rule
}
