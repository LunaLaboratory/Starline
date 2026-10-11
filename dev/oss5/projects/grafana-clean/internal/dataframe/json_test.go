package dataframe

import (
	"encoding/json"
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"
	"time"
)

const sampleJSON = `{
  "name": "requests",
  "fields": [
    {"name": "time", "type": "time", "values": ["2026-10-11T09:30:15.25Z", null]},
    {"name": "host", "type": "string", "values": ["a", "b"], "labels": {"unit": "name"}},
    {"name": "value", "type": "number", "values": [1.5, "NaN"]},
    {"name": "ok", "type": "bool", "values": [true, null]},
    {"name": "big", "type": "number", "values": ["+Inf", "-Inf"]}
  ]
}`

func TestDataFrameJSONRoundTrip(t *testing.T) {
	df, err := DecodeJSON([]byte(sampleJSON))
	if err != nil {
		t.Fatalf("DecodeJSON: %v", err)
	}
	if df.Len() != 2 {
		t.Fatalf("Len() = %d, want 2", df.Len())
	}
	if df.Name != "requests" {
		t.Errorf("Name = %q, want requests", df.Name)
	}
	timeField, err := df.Field("time")
	if err != nil {
		t.Fatalf("Field(time): %v", err)
	}
	if timeField.Type != FieldTypeTime {
		t.Errorf("time type = %q", timeField.Type)
	}
	want := time.Date(2026, 10, 11, 9, 30, 15, 250000000, time.UTC)
	if got, err := timeField.Timestamp(0); err != nil || !got.Equal(want) {
		t.Errorf("Timestamp(0) = %v, %v; want %v", got, err, want)
	}
	if !timeField.IsNull(1) {
		t.Error("second time row is not null")
	}
	hostField, err := df.Field("host")
	if err != nil {
		t.Fatalf("Field(host): %v", err)
	}
	if unit, ok := hostField.Label("unit"); !ok || unit != "name" {
		t.Errorf("label unit = %q, %v", unit, ok)
	}
	valueField, err := df.Field("value")
	if err != nil {
		t.Fatalf("Field(value): %v", err)
	}
	if got, _ := valueField.Number(0); got != 1.5 {
		t.Errorf("value[0] = %v, want 1.5", got)
	}
	if !valueField.IsNull(1) {
		t.Errorf("value[1] = %#v, want null (quoted NaN decodes to missing)", valueField.Values[1])
	}
	bigField, err := df.Field("big")
	if err != nil {
		t.Fatalf("Field(big): %v", err)
	}
	if got, _ := bigField.Number(0); !math.IsInf(got, 1) {
		t.Errorf("big[0] = %v, want +Inf", got)
	}
	if got, _ := bigField.Number(1); !math.IsInf(got, -1) {
		t.Errorf("big[1] = %v, want -Inf", got)
	}
	encoded, err := df.EncodeJSON()
	if err != nil {
		t.Fatalf("EncodeJSON: %v", err)
	}
	again, err := DecodeJSON(encoded)
	if err != nil {
		t.Fatalf("DecodeJSON(round trip): %v", err)
	}
	if !reflect.DeepEqual(df, again) {
		t.Errorf("round trip mismatch:\n got %#v\nwant %#v", again, df)
	}
	if !strings.Contains(string(encoded), `"time"`) || !strings.Contains(string(encoded), `09:30:15.25Z`) {
		t.Errorf("encoded JSON = %s", encoded)
	}
	if err := df.Validate(); err != nil {
		t.Errorf("Validate: %v", err)
	}
}

func TestDataFrameJSONErrors(t *testing.T) {
	tests := []struct {
		name string
		in   string
	}{
		{name: "no fields", in: `{"name":"x","fields":[]}`},
		{name: "missing fields", in: `{"name":"x"}`},
		{name: "empty field name", in: `{"fields":[{"name":"","type":"number","values":[]}]}`},
		{name: "unknown field type", in: `{"fields":[{"name":"a","type":"duration","values":[]}]}`},
		{name: "ragged fields", in: `{"fields":[{"name":"a","type":"number","values":[1]},{"name":"b","type":"number","values":[1,2]}]}`},
		{name: "duplicate field", in: `{"fields":[{"name":"a","type":"number","values":[1]},{"name":"a","type":"number","values":[1]}]}`},
		{name: "bad value for type", in: `{"fields":[{"name":"a","type":"time","values":["nope"]}]}`},
		{name: "malformed json", in: `{"fields":`},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			if _, err := DecodeJSON([]byte(tc.in)); err == nil {
				t.Fatalf("DecodeJSON(%s) succeeded, want error", tc.in)
			}
		})
	}
	var f Field
	if err := json.Unmarshal([]byte(`{"name":"a","type":"number","values":["x"]}`), &f); !errors.Is(err, ErrNotConvertible) {
		t.Errorf("unknown field with a bad value error = %v, want ErrNotConvertible", err)
	}
	if err := json.Unmarshal([]byte(`{"name":"a","type":"number","values":[""]}`), &f); err != nil {
		t.Fatalf("blank number value should decode as missing, got %v", err)
	}
	if !f.IsNull(0) {
		t.Errorf("blank number value = %#v, want null", f.Values[0])
	}
	if err := json.Unmarshal([]byte(`{"name":"","type":"number"}`), &f); !errors.Is(err, ErrEmptyFieldName) {
		t.Errorf("empty field name error = %v, want ErrEmptyFieldName", err)
	}
	if err := json.Unmarshal([]byte(`{"name":"a","type":"nope"}`), &f); err == nil {
		t.Error("unknown field type accepted, want error")
	}
}

func TestDataFrameJSONEmptyValues(t *testing.T) {
	df, err := NewDataFrame("empty",
		mustField(t, "v", FieldTypeNumber),
		mustField(t, "s", FieldTypeString))
	if err != nil {
		t.Fatalf("NewDataFrame: %v", err)
	}
	if df.Len() != 0 {
		t.Fatalf("Len() = %d, want 0", df.Len())
	}
	encoded, err := df.EncodeJSON()
	if err != nil {
		t.Fatalf("EncodeJSON: %v", err)
	}
	if _, err := DecodeJSON(encoded); err != nil {
		t.Fatalf("DecodeJSON of an empty frame: %v", err)
	}
	if _, err := df.GroupBy([]string{"s"}, []Aggregation{{Func: AggCount, Field: "v"}}); err != nil {
		t.Fatalf("GroupBy over an empty frame: %v", err)
	}
}
