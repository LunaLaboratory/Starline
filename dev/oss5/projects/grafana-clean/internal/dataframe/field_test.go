package dataframe

import (
	"encoding/json"
	"errors"
	"math"
	"reflect"
	"strconv"
	"testing"
	"time"
)

func TestCoerceTable(t *testing.T) {
	fixed := time.Date(2026, 10, 11, 9, 30, 15, 250000000, time.UTC)
	tests := []struct {
		name        string
		in          any
		target      FieldType
		want        any
		wantMissing bool
		wantErr     bool
	}{
		// number, normal
		{name: "int", in: 1, target: FieldTypeNumber, want: 1.0},
		{name: "int64", in: int64(-7), target: FieldTypeNumber, want: -7.0},
		{name: "uint8", in: uint8(200), target: FieldTypeNumber, want: 200.0},
		{name: "float32", in: float32(0.5), target: FieldTypeNumber, want: 0.5},
		{name: "float64", in: 1.25, target: FieldTypeNumber, want: 1.25},
		{name: "json number", in: json.Number("2.5"), target: FieldTypeNumber, want: 2.5},
		{name: "bool true", in: true, target: FieldTypeNumber, want: 1.0},
		{name: "bool false", in: false, target: FieldTypeNumber, want: 0.0},
		{name: "plain string", in: "42", target: FieldTypeNumber, want: 42.0},
		{name: "trimmed string", in: "  1.5 ", target: FieldTypeNumber, want: 1.5},
		{name: "exponent string", in: "1e3", target: FieldTypeNumber, want: 1000.0},
		{name: "negative string", in: "-0.75", target: FieldTypeNumber, want: -0.75},
		{name: "hex float string", in: "0x1p-2", target: FieldTypeNumber, want: 0.25},
		// number, missing and boundary
		{name: "nil", in: nil, target: FieldTypeNumber, wantMissing: true},
		{name: "empty string", in: "", target: FieldTypeNumber, wantMissing: true},
		{name: "blank string", in: "   ", target: FieldTypeNumber, wantMissing: true},
		{name: "nan string", in: "NAN", target: FieldTypeNumber, wantMissing: true},
		{name: "nan number", in: math.NaN(), target: FieldTypeNumber, wantMissing: true},
		{name: "positive inf", in: math.Inf(1), target: FieldTypeNumber, want: math.Inf(1)},
		// number, invalid
		{name: "not a number", in: "abc", target: FieldTypeNumber, wantErr: true},
		{name: "out of range", in: "1e400", target: FieldTypeNumber, wantErr: true},
		{name: "time to number", in: fixed, target: FieldTypeNumber, wantErr: true},
		// string, normal
		{name: "string", in: "cpu", target: FieldTypeString, want: "cpu"},
		{name: "int to string", in: 5, target: FieldTypeString, want: "5"},
		{name: "int64 to string", in: int64(1700000000000), target: FieldTypeString, want: "1700000000000"},
		{name: "float to string", in: 1.5, target: FieldTypeString, want: "1.5"},
		{name: "bool to string", in: true, target: FieldTypeString, want: "true"},
		{name: "time to string", in: fixed, target: FieldTypeString, want: "2026-10-11T09:30:15.25Z"},
		// string, missing and invalid
		{name: "nil to string", in: nil, target: FieldTypeString, wantMissing: true},
		{name: "nan to string", in: math.NaN(), target: FieldTypeString, wantMissing: true},
		{name: "slice to string", in: []int{1}, target: FieldTypeString, wantErr: true},
		// bool, normal
		{name: "bool", in: true, target: FieldTypeBool, want: true},
		{name: "string true", in: "TRUE", target: FieldTypeBool, want: true},
		{name: "string t", in: "t", target: FieldTypeBool, want: true},
		{name: "string on", in: " On ", target: FieldTypeBool, want: true},
		{name: "string one", in: "1", target: FieldTypeBool, want: true},
		{name: "string false", in: "False", target: FieldTypeBool, want: false},
		{name: "string n", in: "n", target: FieldTypeBool, want: false},
		{name: "string off", in: "0", target: FieldTypeBool, want: false},
		{name: "empty string bool", in: "", target: FieldTypeBool, want: false},
		{name: "zero bool", in: 0, target: FieldTypeBool, want: false},
		{name: "nonzero bool", in: -1, target: FieldTypeBool, want: true},
		// bool, missing and invalid
		{name: "nil to bool", in: nil, target: FieldTypeBool, wantMissing: true},
		{name: "nan to bool", in: math.NaN(), target: FieldTypeBool, wantErr: true},
		{name: "not a bool", in: "maybe", target: FieldTypeBool, wantErr: true},
		{name: "time to bool", in: fixed, target: FieldTypeBool, wantErr: true},
		// time, normal
		{name: "time value", in: fixed, target: FieldTypeTime, want: fixed},
		{name: "rfc3339 nano", in: "2026-10-11T09:30:15.25Z", target: FieldTypeTime, want: fixed},
		{name: "rfc3339", in: "2026-10-11T09:30:15Z", target: FieldTypeTime, want: fixed.Truncate(time.Second)},
		{name: "date only", in: "2026-10-11", target: FieldTypeTime, want: time.Date(2026, 10, 11, 0, 0, 0, 0, time.UTC)},
		{name: "sql style", in: "2026-10-11 09:30:15", target: FieldTypeTime, want: fixed.Truncate(time.Second)},
		{name: "unix millis", in: fixed.Truncate(time.Millisecond).UnixMilli(), target: FieldTypeTime, want: fixed.Truncate(time.Millisecond)},
		{name: "unix millis float", in: float64(fixed.Truncate(time.Millisecond).UnixMilli()), target: FieldTypeTime, want: fixed.Truncate(time.Millisecond)},
		// time, missing and invalid
		{name: "nil to time", in: nil, target: FieldTypeTime, wantMissing: true},
		{name: "empty to time", in: "", target: FieldTypeTime, wantMissing: true},
		{name: "bad time", in: "11/10/2026", target: FieldTypeTime, wantErr: true},
		{name: "bool to time", in: true, target: FieldTypeTime, wantErr: true},
	}
	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			got, err := Coerce(tc.in, tc.target)
			if tc.wantErr {
				if err == nil {
					t.Fatalf("Coerce(%#v, %s) = %#v, want error", tc.in, tc.target, got)
				}
				if !errors.Is(err, ErrNotConvertible) {
					t.Fatalf("Coerce(%#v, %s) error = %v, want ErrNotConvertible", tc.in, tc.target, err)
				}
				return
			}
			if err != nil {
				t.Fatalf("Coerce(%#v, %s) unexpected error: %v", tc.in, tc.target, err)
			}
			if tc.wantMissing {
				if got != nil {
					t.Fatalf("Coerce(%#v, %s) = %#v, want missing (nil)", tc.in, tc.target, got)
				}
				return
			}
			if !reflect.DeepEqual(got, tc.want) {
				t.Fatalf("Coerce(%#v, %s) = %#v (%T), want %#v (%T)", tc.in, tc.target, got, got, tc.want, tc.want)
			}
		})
	}
}

func TestFormatFloatTable(t *testing.T) {
	tests := []struct {
		in   float64
		want string
	}{
		{in: 0, want: "0"},
		{in: 1, want: "1"},
		{in: -42, want: "-42"},
		{in: 1.5, want: "1.5"},
		{in: 1700000000000, want: "1700000000000"},
		{in: 1.0 / 3.0, want: "0.3333333333333333"},
		{in: 0.000001, want: "1e-06"},
		{in: math.NaN(), want: "NaN"},
		{in: math.Inf(1), want: "+Inf"},
		{in: math.Inf(-1), want: "-Inf"},
	}
	for _, tc := range tests {
		if got := FormatFloat(tc.in); got != tc.want {
			t.Errorf("FormatFloat(%v) = %q, want %q", tc.in, got, tc.want)
		}
	}
}

func TestAsNumberErrors(t *testing.T) {
	if _, err := AsNumber(""); !errors.Is(err, ErrMissingValue) {
		t.Errorf("AsNumber(\"\") error = %v, want ErrMissingValue", err)
	}
	if _, err := AsNumber("nan"); !errors.Is(err, ErrMissingValue) {
		t.Errorf("AsNumber(\"nan\") error = %v, want ErrMissingValue", err)
	}
	if _, err := AsNumber("abc"); !errors.Is(err, ErrNotConvertible) {
		t.Errorf("AsNumber(\"abc\") error = %v, want ErrNotConvertible", err)
	}
	if _, err := AsNumber("1e999"); !errors.Is(err, ErrNotConvertible) {
		t.Errorf("AsNumber(\"1e999\") error = %v, want ErrNotConvertible", err)
	}
	var numErr *strconv.NumError
	if _, err := strconv.ParseFloat("1e999", 64); err == nil || !errors.As(err, &numErr) {
		t.Logf("ParseFloat range behaviour: %v", err)
	}
}

func TestNewFieldValidation(t *testing.T) {
	if _, err := NewField("", FieldTypeNumber, 1); !errors.Is(err, ErrEmptyFieldName) {
		t.Errorf("NewField with empty name error = %v, want ErrEmptyFieldName", err)
	}
	if _, err := NewField("x", FieldType("just"), 1); err == nil {
		t.Error("NewField with unknown type succeeded, want error")
	}
	_, err := NewField("value", FieldTypeNumber, 1, "abc", 3)
	if err == nil {
		t.Fatal("NewField with a bad value succeeded, want error")
	}
	if !errors.Is(err, ErrNotConvertible) {
		t.Errorf("NewField error = %v, want ErrNotConvertible", err)
	}
	if !contains(err.Error(), "row 1") {
		t.Errorf("NewField error = %q, want a row index", err)
	}
}

func TestCoerceUnknownTargetType(t *testing.T) {
	if _, err := Coerce(1, FieldType("duration")); err == nil {
		t.Fatal("Coerce to an unknown field type succeeded, want error")
	}
	if _, err := NewField("x", FieldType("duration"), 1); err == nil {
		t.Fatal("NewField with an unknown type succeeded, want error")
	}
	if _, err := ParseFieldType("duration"); err == nil {
		t.Fatal("ParseFieldType(\"duration\") succeeded, want error")
	}
	if got, err := ParseFieldType("time"); err != nil || got != FieldTypeTime {
		t.Fatalf("ParseFieldType(time) = %q, %v; want time, nil", got, err)
	}
	for _, ft := range FieldTypes() {
		if !ft.Valid() {
			t.Errorf("FieldType %q is not valid", ft)
		}
	}
}

func TestFieldAccessors(t *testing.T) {
	numbers, err := NewField("value", FieldTypeNumber, 1.5, nil, 3)
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	if numbers.NullCount() != 1 {
		t.Errorf("NullCount() = %d, want 1", numbers.NullCount())
	}
	if !numbers.IsNull(1) || numbers.IsNull(0) {
		t.Error("IsNull reported the wrong rows")
	}
	if !numbers.IsNull(9) {
		t.Error("IsNull(out of range) = false, want true")
	}
	if got, err := numbers.Number(0); err != nil || got != 1.5 {
		t.Errorf("Number(0) = %v, %v; want 1.5, nil", got, err)
	}
	if _, err := numbers.Number(1); !errors.Is(err, ErrMissingValue) {
		t.Errorf("Number(1) error = %v, want ErrMissingValue", err)
	}
	if _, err := numbers.Number(3); !errors.Is(err, ErrIndexOutOfRange) {
		t.Errorf("Number(3) error = %v, want ErrIndexOutOfRange", err)
	}
	if _, err := numbers.Number(-1); !errors.Is(err, ErrIndexOutOfRange) {
		t.Errorf("Number(-1) error = %v, want ErrIndexOutOfRange", err)
	}
	if _, err := numbers.Text(0); err != nil {
		t.Errorf("Text(0) error = %v, want nil (lenient accessor)", err)
	}
	if numbers.Len() != 3 {
		t.Errorf("Len() = %d, want 3", numbers.Len())
	}
	words, err := NewField("word", FieldTypeString, "a", nil)
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	if _, err := words.Number(0); !errors.Is(err, ErrNotConvertible) {
		t.Errorf("Number on a non numeric string error = %v, want ErrNotConvertible", err)
	}
	numeric := &Field{Name: "raw", Type: FieldTypeString, Values: []any{7}}
	got, err := numeric.Number(0)
	if err != nil || got != 7 {
		t.Errorf("Number on a hand built field = %v, %v; want 7, nil", got, err)
	}
}

func TestFieldConvertTo(t *testing.T) {
	src, err := NewField("value", FieldTypeNumber, 1, nil, 2.5)
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	text, err := src.ConvertTo(FieldTypeString)
	if err != nil {
		t.Fatalf("ConvertTo(string): %v", err)
	}
	if text.Type != FieldTypeString {
		t.Fatalf("Type = %q, want string", text.Type)
	}
	if text.NullCount() != 1 || text.Values[0] != "1" || text.Values[2] != "2.5" {
		t.Fatalf("values = %#v, want [1 <nil> 2.5]", text.Values)
	}
	bad, err := NewField("bad", FieldTypeString, "nope")
	if err != nil {
		t.Fatalf("NewField: %v", err)
	}
	if _, err := bad.ConvertTo(FieldTypeNumber); !errors.Is(err, ErrNotConvertible) {
		t.Errorf("ConvertTo(number) error = %v, want ErrNotConvertible", err)
	}
	if _, err := bad.ConvertTo(FieldType("wrong")); err == nil {
		t.Error("ConvertTo to an unknown type succeeded, want error")
	}
	var nilField *Field
	if _, err := nilField.ConvertTo(FieldTypeNumber); !errors.Is(err, ErrNilField) {
		t.Errorf("nil receiver error = %v, want ErrNilField", err)
	}
	if nilField.Clone() != nil {
		t.Error("Clone of nil = non-nil, want nil")
	}
	if nilField.Len() != 0 || nilField.NullCount() != 0 {
		t.Error("nil field counts are not zero")
	}
}

func contains(haystack, needle string) bool {
	return len(haystack) >= len(needle) && (haystack == needle || indexOf(haystack, needle) >= 0)
}

func indexOf(haystack, needle string) int {
	for i := 0; i+len(needle) <= len(haystack); i++ {
		if haystack[i:i+len(needle)] == needle {
			return i
		}
	}
	return -1
}
