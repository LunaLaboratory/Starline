// Package dataframe implements a small columnar table model: named fields of
// typed values plus row oriented operations (append, sort, group by).
//
// The model is an original design written for this project. It is informed by
// the public, documented shape of a "frame of named typed columns" - the shape
// most query APIs return - and by no third-party source code. See SPEC.md.
package dataframe

import (
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"time"
)

// FieldType enumerates the value types a Field can hold.
type FieldType string

// The supported field types.
const (
	FieldTypeNumber FieldType = "number"
	FieldTypeString FieldType = "string"
	FieldTypeBool   FieldType = "bool"
	FieldTypeTime   FieldType = "time"
)

// FieldTypes returns every supported field type in a stable order.
func FieldTypes() []FieldType {
	return []FieldType{FieldTypeNumber, FieldTypeString, FieldTypeBool, FieldTypeTime}
}

// Valid reports whether t is a supported field type.
func (t FieldType) Valid() bool {
	switch t {
	case FieldTypeNumber, FieldTypeString, FieldTypeBool, FieldTypeTime:
		return true
	}
	return false
}

// ParseFieldType converts a serialized type name into a FieldType.
func ParseFieldType(s string) (FieldType, error) {
	t := FieldType(s)
	if !t.Valid() {
		return "", fmt.Errorf("dataframe: unknown field type %q", s)
	}
	return t, nil
}

// Sentinel errors returned by this package.
var (
	// ErrNilField is returned when a nil receiver or nil field is used.
	ErrNilField = errors.New("dataframe: field is nil")
	// ErrIndexOutOfRange is returned for a row index outside the field.
	ErrIndexOutOfRange = errors.New("dataframe: row index out of range")
	// ErrMissingValue is returned when the requested value is null.
	ErrMissingValue = errors.New("dataframe: value is missing (null)")
	// ErrNotConvertible is returned for a value that has no representation in
	// the requested field type.
	ErrNotConvertible = errors.New("dataframe: value is not convertible")
	// ErrEmptyFieldName is returned when a field is created without a name.
	ErrEmptyFieldName = errors.New("dataframe: field name must not be empty")
)

// Field is a single named column of a DataFrame.
//
// Values holds one entry per row. A nil entry is a missing value. Canonical
// storage is float64 for FieldTypeNumber, string for FieldTypeString, bool for
// FieldTypeBool and time.Time for FieldTypeTime. NewField, Coerce and the JSON
// decoder all normalise into that canonical form; the accessors additionally
// coerce values that were placed in the field by hand.
type Field struct {
	Name   string            `json:"name"`
	Type   FieldType         `json:"type"`
	Values []any             `json:"values"`
	Labels map[string]string `json:"labels,omitempty"`
}

// NewField builds a field of type t whose values are coerced with Coerce.
func NewField(name string, t FieldType, values ...any) (*Field, error) {
	if name == "" {
		return nil, ErrEmptyFieldName
	}
	if !t.Valid() {
		return nil, fmt.Errorf("dataframe: unknown field type %q", t)
	}
	f := &Field{Name: name, Type: t}
	for i, v := range values {
		stored, err := Coerce(v, t)
		if err != nil {
			return nil, fmt.Errorf("dataframe: field %q row %d: %w", name, i, err)
		}
		f.Values = append(f.Values, stored)
	}
	return f, nil
}

// Len returns the number of rows in the field.
func (f *Field) Len() int {
	if f == nil {
		return 0
	}
	return len(f.Values)
}

// IsNull reports whether the row holds a missing value. An out of range index
// counts as missing so that callers do not need a bounds check.
func (f *Field) IsNull(i int) bool {
	if f == nil || i < 0 || i >= len(f.Values) {
		return true
	}
	return f.Values[i] == nil
}

// NullCount returns the number of missing values in the field.
func (f *Field) NullCount() int {
	if f == nil {
		return 0
	}
	n := 0
	for _, v := range f.Values {
		if v == nil {
			n++
		}
	}
	return n
}

// Label returns a field label and whether it is set.
func (f *Field) Label(key string) (string, bool) {
	if f == nil {
		return "", false
	}
	v, ok := f.Labels[key]
	return v, ok
}

// Clone returns a deep copy of the field.
func (f *Field) Clone() *Field {
	if f == nil {
		return nil
	}
	out := &Field{Name: f.Name, Type: f.Type}
	if f.Values != nil {
		out.Values = make([]any, len(f.Values))
		copy(out.Values, f.Values)
	}
	out.Labels = copyLabels(f.Labels)
	return out
}

func (f *Field) at(i int) (any, error) {
	if f == nil {
		return nil, ErrNilField
	}
	if i < 0 || i >= len(f.Values) {
		return nil, ErrIndexOutOfRange
	}
	return f.Values[i], nil
}

// Number returns the numeric value of row i.
func (f *Field) Number(i int) (float64, error) {
	v, err := f.at(i)
	if err != nil {
		return 0, err
	}
	if v == nil {
		return 0, ErrMissingValue
	}
	return AsNumber(v)
}

// Text returns the string value of row i.
func (f *Field) Text(i int) (string, error) {
	v, err := f.at(i)
	if err != nil {
		return "", err
	}
	if v == nil {
		return "", ErrMissingValue
	}
	return AsText(v)
}

// Logical returns the boolean value of row i.
func (f *Field) Logical(i int) (bool, error) {
	v, err := f.at(i)
	if err != nil {
		return false, err
	}
	if v == nil {
		return false, ErrMissingValue
	}
	return AsBool(v)
}

// Timestamp returns the time value of row i.
func (f *Field) Timestamp(i int) (time.Time, error) {
	v, err := f.at(i)
	if err != nil {
		return time.Time{}, err
	}
	if v == nil {
		return time.Time{}, ErrMissingValue
	}
	return AsTime(v)
}

// ConvertTo returns a new field whose values are converted to t. Missing values
// are preserved, a row that cannot be converted fails the whole operation.
func (f *Field) ConvertTo(t FieldType) (*Field, error) {
	if f == nil {
		return nil, ErrNilField
	}
	if !t.Valid() {
		return nil, fmt.Errorf("dataframe: unknown field type %q", t)
	}
	out := &Field{Name: f.Name, Type: t, Labels: copyLabels(f.Labels)}
	if f.Values != nil {
		out.Values = make([]any, 0, len(f.Values))
	}
	for i, v := range f.Values {
		stored, err := Coerce(v, t)
		if err != nil {
			return nil, fmt.Errorf("dataframe: field %q row %d: %w", f.Name, i, err)
		}
		out.Values = append(out.Values, stored)
	}
	return out, nil
}

// CopyFieldLabels keeps tests and helpers explicit about the label copy rule.
func copyLabels(in map[string]string) map[string]string {
	if in == nil {
		return nil
	}
	out := make(map[string]string, len(in))
	for k, v := range in {
		out[k] = v
	}
	return out
}

// Coerce converts v into the value stored for a field of type t.
//
// A missing value is stored as nil. Missing inputs are: nil, a NaN number, and
// a string that is empty or "nan" (any case) once surrounding whitespace is
// trimmed. Every other input must have a representation in t, otherwise
// Coerce reports an error wrapping ErrNotConvertible.
func Coerce(v any, t FieldType) (any, error) {
	if !t.Valid() {
		return nil, fmt.Errorf("dataframe: unknown field type %q", t)
	}
	if v == nil {
		return nil, nil
	}
	switch t {
	case FieldTypeNumber:
		return coerceNumber(v)
	case FieldTypeString:
		return coerceText(v)
	case FieldTypeBool:
		return coerceBool(v)
	default:
		return coerceTime(v)
	}
}

func coerceNumber(v any) (any, error) {
	n, err := AsNumber(v)
	if err != nil {
		if errors.Is(err, ErrMissingValue) {
			return nil, nil
		}
		return nil, err
	}
	if math.IsNaN(n) {
		return nil, nil
	}
	return n, nil
}

func coerceText(v any) (any, error) {
	s, err := AsText(v)
	if err != nil {
		if errors.Is(err, ErrMissingValue) {
			return nil, nil
		}
		return nil, err
	}
	if strings.EqualFold(strings.TrimSpace(s), "NaN") {
		return nil, nil
	}
	return s, nil
}

func coerceBool(v any) (any, error) {
	b, err := AsBool(v)
	if err != nil {
		if errors.Is(err, ErrMissingValue) {
			return nil, nil
		}
		return nil, err
	}
	return b, nil
}

func coerceTime(v any) (any, error) {
	t, err := AsTime(v)
	if err != nil {
		if errors.Is(err, ErrMissingValue) {
			return nil, nil
		}
		return nil, err
	}
	return t, nil
}

// AsNumber converts v to a float64.
//
// It accepts every Go numeric type, a json.Number and a bool. A string is
// trimmed and parsed with strconv.ParseFloat, so "1e3" and "-0.5" work. A
// string that is empty or "nan" (any case) is reported as ErrMissingValue and a
// value outside float64 range is reported as ErrNotConvertible. Numbers are the
// only accepted representation for a timestamp: use AsTime for time fields.
func AsNumber(v any) (float64, error) {
	switch x := v.(type) {
	case float64:
		return x, nil
	case float32:
		return float64(x), nil
	case int:
		return float64(x), nil
	case int8:
		return float64(x), nil
	case int16:
		return float64(x), nil
	case int32:
		return float64(x), nil
	case int64:
		return float64(x), nil
	case uint:
		return float64(x), nil
	case uint8:
		return float64(x), nil
	case uint16:
		return float64(x), nil
	case uint32:
		return float64(x), nil
	case uint64:
		return float64(x), nil
	case json.Number:
		return parseNumberString(x.String(), x.String())
	case bool:
		if x {
			return 1, nil
		}
		return 0, nil
	case string:
		return parseNumberString(x, x)
	}
	return 0, fmt.Errorf("%w: %T is not a number", ErrNotConvertible, v)
}

func parseNumberString(text, raw string) (float64, error) {
	trimmed := strings.TrimSpace(text)
	if trimmed == "" || strings.EqualFold(trimmed, "nan") {
		return 0, fmt.Errorf("%w: %q", ErrMissingValue, raw)
	}
	f, err := strconv.ParseFloat(trimmed, 64)
	if err != nil {
		var numErr *strconv.NumError
		if errors.As(err, &numErr) && numErr.Err == strconv.ErrRange {
			return 0, fmt.Errorf("%w: %q is out of float64 range", ErrNotConvertible, raw)
		}
		return 0, fmt.Errorf("%w: %q is not a number", ErrNotConvertible, raw)
	}
	return f, nil
}

// FormatFloat renders f as the shortest exact form: plain digits for integral
// values that fit in an int64, the shortest round-tripping form otherwise, and
// "NaN", "+Inf" or "-Inf" for the special values.
func FormatFloat(f float64) string {
	switch {
	case math.IsNaN(f):
		return "NaN"
	case math.IsInf(f, 1):
		return "+Inf"
	case math.IsInf(f, -1):
		return "-Inf"
	case f == math.Trunc(f) && math.Abs(f) < 1e15:
		return strconv.FormatInt(int64(f), 10)
	}
	return strconv.FormatFloat(f, 'g', -1, 64)
}

// AsText converts v to a string. Numbers use FormatFloat, times use RFC3339
// with nanoseconds, bools use "true"/"false". A NaN number formats as "NaN".
func AsText(v any) (string, error) {
	switch x := v.(type) {
	case string:
		return x, nil
	case bool:
		return strconv.FormatBool(x), nil
	case time.Time:
		return x.UTC().Format(time.RFC3339Nano), nil
	}
	if n, err := AsNumber(v); err == nil {
		return FormatFloat(n), nil
	}
	return "", fmt.Errorf("%w: %v (%T) is not a string", ErrNotConvertible, v, v)
}

// AsBool converts v to a bool.
//
// Accepted truthy strings are "true", "t", "yes", "y", "1" and "on"; accepted
// falsy strings are "false", "f", "no", "n", "0", "off" and the empty string
// (case insensitive, whitespace trimmed). Numbers map 0 to false and anything
// else to true. A NaN number is reported as ErrNotConvertible because NaN
// denotes a missing value.
func AsBool(v any) (bool, error) {
	switch x := v.(type) {
	case bool:
		return x, nil
	case string:
		switch strings.ToLower(strings.TrimSpace(x)) {
		case "true", "t", "yes", "y", "1", "on":
			return true, nil
		case "false", "f", "no", "n", "0", "off", "":
			return false, nil
		}
		return false, fmt.Errorf("%w: %q is not a boolean", ErrNotConvertible, x)
	}
	n, err := AsNumber(v)
	if err != nil {
		if errors.Is(err, ErrMissingValue) {
			return false, err
		}
		return false, fmt.Errorf("%w: %v (%T) is not a boolean", ErrNotConvertible, v, v)
	}
	if math.IsNaN(n) {
		return false, fmt.Errorf("%w: NaN is not a boolean", ErrNotConvertible)
	}
	return n != 0, nil
}

// timeLayouts are the string layouts AsTime accepts, most specific first.
var timeLayouts = []string{
	time.RFC3339Nano,
	time.RFC3339,
	"2006-01-02T15:04:05",
	"2006-01-02 15:04:05",
	"2006-01-02",
}

// AsTime converts v to a time.Time.
//
// A string is parsed against RFC3339 (with or without fractional seconds) and
// then against the date, date+time and SQL style layouts. A number is
// interpreted as Unix milliseconds, the convention used by the time fields of
// this package. The empty string is reported as ErrMissingValue.
func AsTime(v any) (time.Time, error) {
	switch x := v.(type) {
	case time.Time:
		return x, nil
	case bool:
		return time.Time{}, fmt.Errorf("%w: %T is not a timestamp", ErrNotConvertible, v)
	case string:
		s := strings.TrimSpace(x)
		if s == "" {
			return time.Time{}, fmt.Errorf("%w: %q", ErrMissingValue, x)
		}
		for _, layout := range timeLayouts {
			if t, err := time.Parse(layout, s); err == nil {
				return t.UTC(), nil
			}
		}
		return time.Time{}, fmt.Errorf("%w: %q is not a timestamp", ErrNotConvertible, x)
	}
	n, err := AsNumber(v)
	if err != nil {
		if errors.Is(err, ErrMissingValue) {
			return time.Time{}, err
		}
		return time.Time{}, fmt.Errorf("%w: %v (%T) is not a timestamp", ErrNotConvertible, v, v)
	}
	if math.IsNaN(n) {
		return time.Time{}, fmt.Errorf("%w: NaN is not a timestamp", ErrNotConvertible)
	}
	return time.UnixMilli(int64(n)).UTC(), nil
}
