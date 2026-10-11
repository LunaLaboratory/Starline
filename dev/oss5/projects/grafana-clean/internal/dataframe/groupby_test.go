package dataframe

import (
	"errors"
	"reflect"
	"testing"
)

func TestGroupBySingleKey(t *testing.T) {
	df, err := NewDataFrame("m",
		mustField(t, "host", FieldTypeString, "a", "a", "a", "b"),
		mustField(t, "region", FieldTypeString, "x", "y", "x", "x"),
		mustField(t, "value", FieldTypeNumber, 1, 3, nil, 2),
	)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	out, err := df.GroupBy([]string{"host"}, []Aggregation{
		{Func: AggSum, Field: "value"},
		{Func: AggAvg, Field: "value"},
		{Func: AggMin, Field: "value"},
		{Func: AggMax, Field: "value"},
		{Func: AggCount, Field: "value"},
		{Func: AggLast, Field: "value"},
	})
	if err != nil {
		t.Fatalf("GroupBy: %v", err)
	}
	if got := out.FieldNames(); !reflect.DeepEqual(got, []string{"host", "sum_value", "avg_value", "min_value", "max_value", "count_value", "last_value"}) {
		t.Fatalf("FieldNames() = %v", got)
	}
	if out.Len() != 2 {
		t.Fatalf("Len() = %d, want 2 groups", out.Len())
	}
	if got := out.Fields[0].Values; !reflect.DeepEqual(got, []any{"a", "b"}) {
		t.Errorf("groups = %v, want [a b]", got)
	}
	sums := out.Fields[1].Values
	if !reflect.DeepEqual(sums, []any{4.0, 2.0}) {
		t.Errorf("sums = %v, want [4 2]", sums)
	}
	avgs := out.Fields[2].Values
	if !reflect.DeepEqual(avgs, []any{2.0, 2.0}) {
		t.Errorf("avgs = %v, want [2 2]", avgs)
	}
	mins := out.Fields[3].Values
	if !reflect.DeepEqual(mins, []any{1.0, 2.0}) {
		t.Errorf("mins = %v, want [1 2]", mins)
	}
	maxs := out.Fields[4].Values
	if !reflect.DeepEqual(maxs, []any{3.0, 2.0}) {
		t.Errorf("maxes = %v, want [3 2]", maxs)
	}
	counts := out.Fields[5].Values
	if !reflect.DeepEqual(counts, []any{2.0, 1.0}) {
		t.Errorf("counts = %v, want [2 1]", counts)
	}
	lasts := out.Fields[6].Values
	if !reflect.DeepEqual(lasts, []any{nil, 2.0}) {
		t.Errorf("lasts = %v, want [<nil> 2]", lasts)
	}
	if out.Fields[6].Type != FieldTypeNumber {
		t.Errorf("last field type = %q, want number", out.Fields[6].Type)
	}
}

func TestGroupByMultipleKeysAndCustomNames(t *testing.T) {
	base := mustField(t, "t", FieldTypeTime, "2026-10-11T00:00:00Z")
	df, err := NewDataFrame("series",
		mustField(t, "region", FieldTypeString, "x", "y", "y"),
		mustField(t, "value", FieldTypeNumber, 1, 2, 4),
		mustField(t, "flag", FieldTypeString, "z", "y", "y"),
	)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	_ = base
	out, err := df.GroupBy([]string{"region", "flag"}, []Aggregation{
		{Func: AggSum, Field: "value", As: "total"},
		{Func: AggLast, Field: "flag", As: "last_flag"},
	})
	if err != nil {
		t.Fatalf("GroupBy: %v", err)
	}
	if got := out.FieldNames(); !reflect.DeepEqual(got, []string{"region", "flag", "total", "last_flag"}) {
		t.Fatalf("FieldNames() = %v", got)
	}
	if out.Len() != 2 {
		t.Fatalf("Len() = %d, want 2", out.Len())
	}
	if got := out.Fields[0].Values; !reflect.DeepEqual(got, []any{"x", "y"}) {
		t.Errorf("first group column = %v, want [x y]", got)
	}
	if got := out.Fields[2].Values; !reflect.DeepEqual(got, []any{1.0, 6.0}) {
		t.Errorf("total = %v, want [1 6]", got)
	}
	if got := out.Fields[3].Values; !reflect.DeepEqual(got, []any{"z", "y"}) {
		t.Errorf("last_flag = %v, want [z y]", got)
	}
	if out.Fields[3].Type != FieldTypeString {
		t.Errorf("last_flag type = %q, want string", out.Fields[3].Type)
	}
}

func TestGroupByNullGroup(t *testing.T) {
	df, err := NewDataFrame("m",
		mustField(t, "host", FieldTypeString, "a", "b", "b"),
		mustField(t, "value", FieldTypeNumber, nil, nil, 4),
	)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	out, err := df.GroupBy([]string{"host"}, []Aggregation{{Func: AggSum, Field: "value"}})
	if err != nil {
		t.Fatalf("GroupBy: %v", err)
	}
	if got := out.Fields[1].Values; !reflect.DeepEqual(got, []any{nil, 4.0}) {
		t.Errorf("sums = %v, want [<nil> 4]", got)
	}
	missing, err := NewDataFrame("m",
		mustField(t, "host", FieldTypeString, "a", "a"),
		mustField(t, "value", FieldTypeString, "x", "y"))
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if _, err := missing.GroupBy([]string{"host"}, []Aggregation{{Func: AggSum, Field: "value"}}); err == nil {
		t.Error("sum over a non numeric field succeeded, want error")
	}
}

func TestGroupByValidation(t *testing.T) {
	df, err := NewDataFrame("m",
		mustField(t, "host", FieldTypeString, "a"),
		mustField(t, "value", FieldTypeNumber, 1),
	)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if _, err := df.GroupBy([]string{"host"}, nil); err == nil {
		t.Error("no aggregation succeeded, want error")
	}
	if _, err := df.GroupBy(nil, []Aggregation{{Func: AggSum, Field: "value"}}); err != nil {
		t.Errorf("empty key list is allowed, got %v", err)
	}
	if _, err := df.GroupBy([]string{"host", "host"}, []Aggregation{{Func: AggSum, Field: "value"}}); !errors.Is(err, ErrDuplicateField) {
		t.Errorf("duplicate key error = %v, want ErrDuplicateField", err)
	}
	if _, err := df.GroupBy([]string{"nope"}, []Aggregation{{Func: AggSum, Field: "value"}}); !errors.Is(err, ErrFieldNotFound) {
		t.Errorf("unknown key error = %v, want ErrFieldNotFound", err)
	}
	if _, err := df.GroupBy([]string{"host"}, []Aggregation{{Func: AggSum, Field: "nope"}}); !errors.Is(err, ErrFieldNotFound) {
		t.Errorf("unknown agg field error = %v, want ErrFieldNotFound", err)
	}
	if _, err := df.GroupBy([]string{"host"}, []Aggregation{{Func: AggSum, Field: ""}}); !errors.Is(err, ErrFieldNotFound) {
		t.Errorf("empty agg field error = %v, want ErrFieldNotFound", err)
	}
	if _, err := df.GroupBy([]string{"host"}, []Aggregation{{Func: AggFunc(99), Field: "value"}}); err == nil {
		t.Error("unknown aggregation succeeded, want error")
	}
	var nilDF *DataFrame
	if _, err := nilDF.GroupBy([]string{"host"}, []Aggregation{{Func: AggSum, Field: "value"}}); !errors.Is(err, ErrNilFrame) {
		t.Errorf("nil frame error = %v, want ErrNilFrame", err)
	}
	// The default output name is "<func>_<field>".
	if got := (Aggregation{Func: AggAvg, Field: "value"}).OutputName(); got != "avg_value" {
		t.Errorf("OutputName() = %q, want avg_value", got)
	}
	if got := (Aggregation{Func: AggAvg, Field: "value", As: "mean"}).OutputName(); got != "mean" {
		t.Errorf("OutputName() = %q, want mean", got)
	}
}
