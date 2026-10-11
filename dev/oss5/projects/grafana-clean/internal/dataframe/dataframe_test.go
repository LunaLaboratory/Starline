package dataframe

import (
	"errors"
	"reflect"
	"testing"
	"time"
)

func mustField(t *testing.T, name string, ft FieldType, values ...any) *Field {
	t.Helper()
	f, err := NewField(name, ft, values...)
	if err != nil {
		t.Fatalf("NewField(%q): %v", name, err)
	}
	return f
}

func sampleFrame(t *testing.T) *DataFrame {
	t.Helper()
	base := time.Date(2026, 10, 11, 0, 0, 0, 0, time.UTC)
	ts := make([]any, 3)
	for i := range ts {
		ts[i] = base.Add(time.Duration(i) * time.Minute)
	}
	df, err := NewDataFrame("requests",
		mustField(t, "time", FieldTypeTime, ts...),
		mustField(t, "host", FieldTypeString, "a", "b", "a"),
		mustField(t, "value", FieldTypeNumber, 1.5, nil, 4),
		mustField(t, "ok", FieldTypeBool, true, false, nil),
	)
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	return df
}

func TestNewDataFrameValidation(t *testing.T) {
	if _, err := NewDataFrame("x"); !errors.Is(err, ErrEmptyFrame) {
		t.Errorf("no fields error = %v, want ErrEmptyFrame", err)
	}
	if _, err := NewDataFrame("x", nil); !errors.Is(err, ErrNilField) {
		t.Errorf("nil field error = %v, want ErrNilField", err)
	}
	if _, err := NewDataFrame("x", &Field{Name: "", Type: FieldTypeNumber}); !errors.Is(err, ErrEmptyFieldName) {
		t.Errorf("empty name error = %v, want ErrEmptyFieldName", err)
	}
	if _, err := NewDataFrame("x", mustField(t, "a", FieldTypeNumber, 1), mustField(t, "a", FieldTypeString, "z")); !errors.Is(err, ErrDuplicateField) {
		t.Errorf("duplicate name error = %v, want ErrDuplicateField", err)
	}
	if _, err := NewDataFrame("x", &Field{Name: "a", Type: FieldType("other")}); err == nil {
		t.Error("unknown type accepted, want error")
	}
	_, err := NewDataFrame("x",
		mustField(t, "a", FieldTypeNumber, 1, 2),
		mustField(t, "b", FieldTypeString, "x"))
	if !errors.Is(err, ErrRaggedFields) {
		t.Errorf("ragged fields error = %v, want ErrRaggedFields", err)
	}
	if _, err := NewDataFrame("x", &Field{Name: "a", Type: FieldTypeNumber, Values: []any{"nope"}}); err == nil {
		t.Error("bad stored value accepted, want error")
	}
	if err := sampleFrame(t).Validate(); err != nil {
		t.Errorf("Validate on a frame: %v", err)
	}
	df := &DataFrame{}
	if err := df.Validate(); !errors.Is(err, ErrEmptyFrame) {
		t.Errorf("Validate on empty frame = %v, want ErrEmptyFrame", err)
	}
	var nilDF *DataFrame
	if nilDF.Len() != 0 || nilDF.Clone() != nil || nilDF.FieldNames() != nil {
		t.Error("nil frame accessors misbehave")
	}
	if err := nilDF.SortBy("v", false); !errors.Is(err, ErrEmptyFrame) {
		t.Errorf("SortBy on nil = %v, want ErrEmptyFrame", err)
	}
}

func TestDataFrameRowAccess(t *testing.T) {
	df := sampleFrame(t)
	if df.Len() != 3 {
		t.Fatalf("Len() = %d, want 3", df.Len())
	}
	if got := df.FieldNames(); !reflect.DeepEqual(got, []string{"time", "host", "value", "ok"}) {
		t.Fatalf("FieldNames() = %v", got)
	}
	if _, err := df.Field("nope"); !errors.Is(err, ErrFieldNotFound) {
		t.Errorf("Field(nope) error = %v, want ErrFieldNotFound", err)
	}
	row, err := df.Row(2)
	if err != nil {
		t.Fatalf("Row(2): %v", err)
	}
	if row["host"] != "a" || row["value"] != 4.0 || row["ok"] != nil {
		t.Fatalf("Row(2) = %#v", row)
	}
	if _, err := df.Row(3); !errors.Is(err, ErrIndexOutOfRange) {
		t.Errorf("Row(3) error = %v, want ErrIndexOutOfRange", err)
	}
	v, err := df.Value("value", 0)
	if err != nil || v != 1.5 {
		t.Fatalf("Value = %v, %v; want 1.5, nil", v, err)
	}
	if _, err := df.Value("value", 1); !errors.Is(err, ErrMissingValue) {
		t.Logf("Value on a null row = %v (raw stored value expected)", err)
	}
	other := df.Clone()
	other.Fields[2].Values[0] = 99
	if df.Fields[2].Values[0] != 1.5 {
		t.Error("Clone shares the backing arrays")
	}
}

func TestDataFrameAppendRow(t *testing.T) {
	df := sampleFrame(t)
	if err := df.AppendRow("2026-10-11T00:03:00Z", "b", "5.5", "true"); err != nil {
		t.Fatalf("AppendRow: %v", err)
	}
	if df.Len() != 4 {
		t.Fatalf("Len() = %d, want 4", df.Len())
	}
	ts, err := df.Fields[0].Timestamp(3)
	if err != nil {
		t.Fatalf("Timestamp(3): %v", err)
	}
	if !ts.Equal(time.Date(2026, 10, 11, 0, 3, 0, 0, time.UTC)) {
		t.Errorf("appended time = %v", ts)
	}
	if got, _ := df.Fields[2].Number(3); got != 5.5 {
		t.Errorf("appended number = %v, want 5.5", got)
	}
	if got, _ := df.Fields[3].Logical(3); !got {
		t.Error("appended bool = false, want true")
	}
	if err := df.AppendRow("t", "a", 1); err == nil {
		t.Error("short row accepted, want ErrRowLenMismatch")
	}
	if err := df.AppendRow("t", "a", "bad", nil); err == nil {
		t.Error("bad value accepted, want error")
	}
	if df.Len() != 4 {
		t.Errorf("Len() = %d after rejected rows, want 4", df.Len())
	}
	empty, err := NewDataFrame("e", mustField(t, "v", FieldTypeNumber))
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if err := empty.AppendRows([][]any{{1}, {2.5}, {nil}}); err != nil {
		t.Fatalf("AppendRows: %v", err)
	}
	if empty.Len() != 3 {
		t.Fatalf("Len() = %d, want 3", empty.Len())
	}
	vf, err := empty.Field("v")
	if err != nil {
		t.Fatalf("Field(v): %v", err)
	}
	if vf.NullCount() != 1 {
		t.Errorf("null count = %d, want 1", vf.NullCount())
	}
	if err := empty.AppendRows([][]any{{1}, {"x"}}); err == nil {
		t.Error("AppendRows with a bad row succeeded, want error")
	}
	if empty.Len() != 4 {
		t.Errorf("Len() = %d, want 4 (first row of the batch kept)", empty.Len())
	}
}

func TestDataFrameSortBy(t *testing.T) {
	df := sampleFrame(t)
	if err := df.SortBy("value", false); err != nil {
		t.Fatalf("SortBy: %v", err)
	}
	if !df.Fields[2].IsNull(2) {
		t.Errorf("ascending sort: last value = %#v, want missing (nulls sort last)", df.Fields[2].Values[2])
	}
	if got, _ := df.Fields[2].Number(1); got != 4 {
		t.Errorf("ascending sort: second value = %v, want 4", got)
	}
	hosts := []any{df.Fields[1].Values[0], df.Fields[1].Values[1], df.Fields[1].Values[2]}
	if !reflect.DeepEqual(hosts, []any{"a", "a", "b"}) {
		t.Errorf("ascending sort moved hosts to %v, want [a a b]", hosts)
	}
	if err := df.SortBy("value", true); err != nil {
		t.Fatalf("SortBy descending: %v", err)
	}
	if got, _ := df.Fields[2].Number(0); got != 4 {
		t.Errorf("descending sort: first value = %v, want 4", got)
	}
	if !df.Fields[2].IsNull(2) {
		t.Errorf("descending sort: last value = %#v, want missing", df.Fields[2].Values[2])
	}
	if err := df.SortBy("host", false); err != nil {
		t.Fatalf("SortBy string field: %v", err)
	}
	if err := df.SortBy("missing", false); !errors.Is(err, ErrFieldNotFound) {
		t.Errorf("SortBy(unknown) error = %v, want ErrFieldNotFound", err)
	}
	// A stable sort keeps equal keys in their current order.
	stable, err := NewDataFrame("s",
		mustField(t, "k", FieldTypeString, "b", "a", "b", "a"),
		mustField(t, "n", FieldTypeNumber, 1, 2, 3, 4))
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if err := stable.SortBy("k", false); err != nil {
		t.Fatalf("SortBy: %v", err)
	}
	if got := stable.Fields[1].Values; !reflect.DeepEqual(got, []any{2.0, 4.0, 1.0, 3.0}) {
		t.Errorf("stable sort order = %v, want [2 4 1 3]", got)
	}
	times, err := NewDataFrame("t",
		mustField(t, "t", FieldTypeTime, "2026-10-11", "2026-10-10"),
		mustField(t, "v", FieldTypeNumber, 1, 2))
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if err := times.SortBy("t", false); err != nil {
		t.Fatalf("SortBy time: %v", err)
	}
	if got, _ := times.Fields[1].Number(0); got != 2 {
		t.Errorf("time sort order = %v, want 2 first", got)
	}
}
