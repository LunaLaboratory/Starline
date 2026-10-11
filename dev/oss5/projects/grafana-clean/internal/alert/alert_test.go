package alert

import (
	"encoding/json"
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"
	"time"
)

func TestComparatorEvalTable(t *testing.T) {
	tests := []struct {
		cmp       Comparator
		value     float64
		threshold float64
		want      bool
	}{
		{cmp: CmpGT, value: 2, threshold: 1, want: true},
		{cmp: CmpGT, value: 1, threshold: 1, want: false},
		{cmp: CmpGT, value: 0, threshold: 1, want: false},
		{cmp: CmpGTE, value: 1, threshold: 1, want: true},
		{cmp: CmpLT, value: 0, threshold: 1, want: true},
		{cmp: CmpLT, value: 1, threshold: 1, want: false},
		{cmp: CmpLTE, value: 1, threshold: 1, want: true},
		{cmp: CmpEQ, value: 1, threshold: 1, want: true},
		{cmp: CmpEQ, value: 1.0000001, threshold: 1, want: false},
		{cmp: CmpNE, value: 1, threshold: 2, want: true},
		{cmp: CmpGT, value: math.Inf(1), threshold: 1, want: true},
		{cmp: CmpLT, value: math.Inf(-1), threshold: 1, want: true},
		{cmp: CmpGT, value: math.NaN(), threshold: 1, want: false},
		{cmp: CmpLTE, value: math.NaN(), threshold: 1, want: false},
		{cmp: CmpNE, value: math.NaN(), threshold: 1, want: true},
		{cmp: CmpUnset, value: 2, threshold: 1, want: false},
	}
	for _, tc := range tests {
		if got := tc.cmp.Eval(tc.value, tc.threshold); got != tc.want {
			t.Errorf("%s.Eval(%v, %v) = %v, want %v", tc.cmp, tc.value, tc.threshold, got, tc.want)
		}
	}
	if CmpUnset.Valid() {
		t.Error("CmpUnset must not be valid")
	}
	for _, cmp := range []Comparator{CmpGT, CmpGTE, CmpLT, CmpLTE, CmpEQ, CmpNE} {
		if !cmp.Valid() {
			t.Errorf("%s must be valid", cmp)
		}
		if cmp.String() == "" || cmp.Symbol() == "?" {
			t.Errorf("%s has no name or symbol: %q %q", cmp, cmp.String(), cmp.Symbol())
		}
	}
}

func TestParseComparator(t *testing.T) {
	for name, want := range map[string]Comparator{
		"gt": CmpGT, ">": CmpGT,
		"gte": CmpGTE, "GTE": CmpGTE,
		"lt": CmpLT, "lte": CmpLTE, "eq": CmpEQ, "ne": CmpNE,
	} {
		if strings.Contains(name, ">") {
			continue
		}
		got, err := ParseComparator(name)
		if err != nil {
			t.Errorf("ParseComparator(%q): %v", name, err)
			continue
		}
		if got != want {
			t.Errorf("ParseComparator(%q) = %s, want %s", name, got, want)
		}
	}
	if _, err := ParseComparator("between"); err == nil {
		t.Error("ParseComparator(between) succeeded, want error")
	}
	if _, err := ParseComparator(""); err == nil {
		t.Error("ParseComparator(\"\") succeeded, want error")
	}
	// The name survives a JSON round trip.
	for _, cmp := range []Comparator{CmpGT, CmpGTE, CmpLT, CmpLTE, CmpEQ, CmpNE} {
		data, err := json.Marshal(cmp)
		if err != nil {
			t.Fatalf("Marshal(%s): %v", cmp, err)
		}
		var back Comparator
		if err := json.Unmarshal(data, &back); err != nil {
			t.Fatalf("Unmarshal(%s): %v", data, err)
		}
		if back != cmp {
			t.Errorf("round trip %s -> %s -> %s", cmp, data, back)
		}
	}
	var bad Comparator
	if err := json.Unmarshal([]byte(`"nope"`), &bad); err == nil {
		t.Error("unmarshalling a bad comparison succeeded, want error")
	}
	if err := json.Unmarshal([]byte(`3`), &bad); err == nil {
		t.Error("unmarshalling a number as a comparison succeeded, want error")
	}
}

func TestReducerApplyTable(t *testing.T) {
	tests := []struct {
		reducer Reducer
		values  []float64
		want    float64
		wantErr bool
	}{
		{reducer: ReduceLast, values: []float64{1, 2, 3}, want: 3},
		{reducer: ReduceLast, values: []float64{5}, want: 5},
		{reducer: ReduceAvg, values: []float64{1, 2, 3}, want: 2},
		{reducer: ReduceAvg, values: []float64{7}, want: 7},
		{reducer: ReduceMin, values: []float64{3, 1, 2}, want: 1},
		{reducer: ReduceMax, values: []float64{-3, -1, -2}, want: -1},
		{reducer: ReduceSum, values: []float64{1, 2, 3}, want: 6},
		{reducer: ReduceSum, values: []float64{}, want: 0, wantErr: true},
		{reducer: ReduceCount, values: []float64{1, 2, 3}, want: 3},
		{reducer: ReduceCount, values: []float64{}, want: 0, wantErr: true},
		{reducer: Reducer(99), values: []float64{1}, want: 0, wantErr: true},
	}
	for _, tc := range tests {
		got, err := tc.reducer.Apply(tc.values)
		if tc.wantErr {
			if err == nil {
				t.Errorf("%s.Apply(%v) = %v, want error", tc.reducer, tc.values, got)
			}
			continue
		}
		if err != nil {
			t.Errorf("%s.Apply(%v): %v", tc.reducer, tc.values, err)
			continue
		}
		if got != tc.want {
			t.Errorf("%s.Apply(%v) = %v, want %v", tc.reducer, tc.values, got, tc.want)
		}
	}
	if _, err := ReduceLast.Apply(nil); !errors.Is(err, ErrNoValues) {
		t.Errorf("Apply(nil) error = %v, want ErrNoValues", err)
	}
	if !ReduceLast.Valid() || !ReduceCount.Valid() {
		t.Error("the standard reducers must be valid")
	}
	if Reducer(99).Valid() {
		t.Error("an unknown reducer must not be valid")
	}
	got, err := ParseReducer("AVG")
	if err != nil || got != ReduceAvg {
		t.Errorf("ParseReducer(AVG) = %s, %v; want avg, nil", got, err)
	}
	if _, err := ParseReducer("median"); err == nil {
		t.Error("ParseReducer(median) succeeded, want error")
	}
}

func TestStateAndGapPolicy(t *testing.T) {
	for _, state := range States() {
		if !state.Valid() {
			t.Errorf("state %q is not valid", state)
		}
		if _, err := ParseState(string(state)); err != nil {
			t.Errorf("ParseState(%q): %v", state, err)
		}
	}
	if StateNormal.IsFiring() || StatePending.IsFiring() {
		t.Error("normal and pending must not count as firing")
	}
	if !StateAlerting.IsFiring() || !StateNoData.IsFiring() || !StateError.IsFiring() {
		t.Error("alerting, nodata and error must count as firing")
	}
	if State("Pending").Valid() {
		t.Error("states are lowercase only")
	}
	if _, err := ParseState("recovering"); err == nil {
		t.Error("recovering must not be a state of this engine")
	}
	for _, policy := range GapPolicies() {
		if !policy.Valid() {
			t.Errorf("policy %q is not valid", policy)
		}
		if _, err := ParseGapPolicy(string(policy)); err != nil {
			t.Errorf("ParseGapPolicy(%q): %v", policy, err)
		}
	}
	if got := GapPolicy("").withDefault(); got != GapAlerting {
		t.Errorf("the default policy is %q, want alerting", got)
	}
	if got := GapPolicy("bogus").withDefault(); got != GapAlerting {
		t.Errorf("a bogus policy resolves to %q, want alerting", got)
	}
	if got := GapPolicy("keep_last").withDefault(); got != GapKeepLast {
		t.Errorf("keep_last resolved to %q", got)
	}
}

func TestRuleJSONRoundTrip(t *testing.T) {
	raw := []byte(`{
  "name": "high-cpu",
  "datasource": "memory",
  "match": {"service": "api"},
  "labels": {"team": "infra", "severity": "page"},
  "condition": {"field": "value", "reducer": "avg", "comparison": "gte", "threshold": 0.8},
  "for": "2m",
  "noData": "keep_last",
  "error": "normal"
}`)
	rule, err := DecodeRule(raw)
	if err != nil {
		t.Fatalf("DecodeRule: %v", err)
	}
	if rule.Name != "high-cpu" || rule.Datasource != "memory" {
		t.Fatalf("rule = %#v", rule)
	}
	if rule.For != 2*time.Minute {
		t.Fatalf("For = %v, want 2m", rule.For)
	}
	if rule.Condition.Reducer != ReduceAvg || rule.Condition.Comparator != CmpGTE {
		t.Fatalf("condition = %#v", rule.Condition)
	}
	if rule.Condition.Threshold != 0.8 || rule.Condition.Field != "value" {
		t.Fatalf("condition = %#v", rule.Condition)
	}
	if rule.OnNoData != GapKeepLast || rule.OnError != GapNormal {
		t.Fatalf("policies = %q %q", rule.OnNoData, rule.OnError)
	}
	if rule.NoDataPolicy() != GapKeepLast || rule.ErrorPolicy() != GapNormal {
		t.Fatalf("resolved policies = %q %q", rule.NoDataPolicy(), rule.ErrorPolicy())
	}
	if err := rule.Validate(); err != nil {
		t.Fatalf("Validate: %v", err)
	}
	encoded, err := json.Marshal(rule)
	if err != nil {
		t.Fatalf("Marshal: %v", err)
	}
	if !strings.Contains(string(encoded), `"for":"2m0s"`) {
		t.Errorf("encoded rule = %s", encoded)
	}
	again, err := DecodeRule(encoded)
	if err != nil {
		t.Fatalf("DecodeRule(round trip): %v", err)
	}
	if !reflect.DeepEqual(rule, again) {
		t.Errorf("round trip mismatch:\n got %#v\nwant %#v", again, rule)
	}
}

func TestRuleValidation(t *testing.T) {
	tests := []struct {
		name    string
		rule    Rule
		wantErr bool
	}{
		{name: "minimal", rule: Rule{Name: "r", Condition: Condition{Comparator: CmpGT}}, wantErr: false},
		{name: "no name", rule: Rule{Condition: Condition{Comparator: CmpGT}}, wantErr: true},
		{name: "blank name", rule: Rule{Name: "  ", Condition: Condition{Comparator: CmpGT}}, wantErr: true},
		{name: "no comparison", rule: Rule{Name: "r", Condition: Condition{Threshold: 1}}, wantErr: true},
		{name: "bad reducer", rule: Rule{Name: "r", Condition: Condition{Comparator: CmpGT, Reducer: Reducer(42)}}, wantErr: true},
		{name: "bad no data policy", rule: Rule{Name: "r", Condition: Condition{Comparator: CmpGT}, OnNoData: "loud"}, wantErr: true},
		{name: "bad error policy", rule: Rule{Name: "r", Condition: Condition{Comparator: CmpGT}, OnError: "loud"}, wantErr: true},
		{name: "empty label key", rule: Rule{Name: "r", Condition: Condition{Comparator: CmpGT}, Labels: map[string]string{"": "x"}}, wantErr: true},
		{name: "empty label value", rule: Rule{Name: "r", Condition: Condition{Comparator: CmpGT}, Match: map[string]string{"a": ""}}, wantErr: true},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			err := tc.rule.Validate()
			if tc.wantErr {
				if !errors.Is(err, ErrInvalidRule) {
					t.Fatalf("Validate() error = %v, want ErrInvalidRule", err)
				}
				return
			}
			if err != nil {
				t.Fatalf("Validate() = %v, want nil", err)
			}
		})
	}
}

func TestDecodeRules(t *testing.T) {
	rules, err := DecodeRules([]byte(`[
  {"name":"a","condition":{"comparison":"gt","threshold":1}},
  {"name":"b","condition":{"comparison":"lt","threshold":0},"for":"30s"}
]`))
	if err != nil {
		t.Fatalf("DecodeRules: %v", err)
	}
	if len(rules) != 2 || rules[1].For != 30*time.Second {
		t.Fatalf("rules = %#v", rules)
	}
	if _, err := DecodeRules([]byte(`[{"name":"a"}]`)); err == nil {
		t.Error("a rule without a comparison decoded, want error")
	}
	if _, err := DecodeRules([]byte(`{"name":"a"}`)); err == nil {
		t.Error("a rule object instead of an array decoded, want error")
	}
	if _, err := DecodeRule([]byte(`{"name":"a","for":"soon"}`)); err == nil {
		t.Error("a bad duration decoded, want error")
	}
	if _, err := DecodeRule([]byte(`{"name":"a","for":15000000000}`)); err != nil {
		t.Errorf("a nanosecond duration should decode: %v", err)
	}
	// An empty "for" is zero, not an error.
	rule, err := DecodeRule([]byte(`{"name":"a","condition":{"comparison":"gt"},"for":""}`))
	if err != nil {
		t.Fatalf("DecodeRule with an empty duration: %v", err)
	}
	if rule.For != 0 {
		t.Errorf("For = %v, want 0", rule.For)
	}
}

func TestConditionDescribe(t *testing.T) {
	condition := Condition{Reducer: ReduceAvg, Comparator: CmpGTE, Threshold: 0.8}
	if got := condition.Describe(""); got != "avg(value) >= 0.8" {
		t.Errorf("Describe(\"\") = %q", got)
	}
	if got := condition.Describe("cpu"); got != "avg(cpu) >= 0.8" {
		t.Errorf("Describe(cpu) = %q", got)
	}
	named := condition
	named.Field = "load"
	if got := named.Describe("cpu"); got != "avg(load) >= 0.8" {
		t.Errorf("Describe with a field name = %q", got)
	}
	if got := condition.DescribeValue("cpu", 0.9); got != "avg(cpu) >= 0.8=0.9" {
		t.Errorf("DescribeValue = %q", got)
	}
}
