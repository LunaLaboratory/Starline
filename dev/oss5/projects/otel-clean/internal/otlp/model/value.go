package model

import (
	"bytes"
	"encoding/json"
	"fmt"
	"strconv"
)

// Int64 is a signed 64-bit integer.
//
// The proto3 JSON mapping encodes 64-bit integers as decimal strings;
// decoders must accept a string and may accept a number. Int64 implements
// that asymmetry: it always marshals as a quoted decimal string and
// unmarshals from either form.
type Int64 int64

// Uint64 is an unsigned 64-bit integer with the same JSON rules as Int64.
type Uint64 uint64

// MarshalJSON writes the integer as a quoted decimal string.
func (n Int64) MarshalJSON() ([]byte, error) {
	return json.Marshal(strconv.FormatInt(int64(n), 10))
}

// UnmarshalJSON accepts "123" or 123.
func (n *Int64) UnmarshalJSON(data []byte) error {
	v, err := numberFromJSON(data, false)
	if err != nil {
		return err
	}
	*n = Int64(v)
	return nil
}

// MarshalJSON writes the integer as a quoted decimal string.
func (n Uint64) MarshalJSON() ([]byte, error) {
	return json.Marshal(strconv.FormatUint(uint64(n), 10))
}

// UnmarshalJSON accepts "123" or 123.
func (n *Uint64) UnmarshalJSON(data []byte) error {
	v, err := numberFromJSON(data, true)
	if err != nil {
		return err
	}
	*n = Uint64(v)
	return nil
}

func numberFromJSON(data []byte, unsigned bool) (int64, error) {
	trimmed := bytes.TrimSpace(data)
	if len(trimmed) > 0 && trimmed[0] == '"' {
		var s string
		if err := json.Unmarshal(trimmed, &s); err != nil {
			return 0, fmt.Errorf("model: expected a JSON integer, got %s", preview(data))
		}
		if unsigned {
			v, err := strconv.ParseUint(s, 10, 64)
			if err != nil {
				return 0, fmt.Errorf("model: %q is not an unsigned 64-bit integer: %w", s, err)
			}
			return int64(v), nil
		}
		v, err := strconv.ParseInt(s, 10, 64)
		if err != nil {
			return 0, fmt.Errorf("model: %q is not a 64-bit integer: %w", s, err)
		}
		return v, nil
	}
	if unsigned {
		v, err := strconv.ParseUint(string(trimmed), 10, 64)
		if err != nil {
			return 0, fmt.Errorf("model: %s is not an unsigned 64-bit integer: %w", preview(data), err)
		}
		return int64(v), nil
	}
	v, err := strconv.ParseInt(string(trimmed), 10, 64)
	if err != nil {
		return 0, fmt.Errorf("model: %s is not a 64-bit integer: %w", preview(data), err)
	}
	return v, nil
}

// AnyValue is a typed attribute value.
//
// In the protobuf schema AnyValue is a oneof, so in OTLP/JSON exactly one of
// the variant fields below is present. An AnyValue with every variant nil is
// the empty value and is encoded as {}. Values of the "intValue" and
// "doubleValue" variants are only distinguishable from their zero values by
// the presence of the field, which is why the variants are pointers.
type AnyValue struct {
	StringValue *string       `json:"stringValue,omitempty"`
	BoolValue   *bool         `json:"boolValue,omitempty"`
	IntValue    *Int64        `json:"intValue,omitempty"`
	DoubleValue *float64      `json:"doubleValue,omitempty"`
	ArrayValue  *ArrayValue   `json:"arrayValue,omitempty"`
	KVListValue *KeyValueList `json:"kvlistValue,omitempty"`
	BytesValue  *[]byte       `json:"bytesValue,omitempty"`
}

// AnyValueKind names the variant held by an AnyValue.
type AnyValueKind int

// The variants of AnyValue.
const (
	AnyValueEmpty AnyValueKind = iota
	AnyValueString
	AnyValueBool
	AnyValueInt
	AnyValueDouble
	AnyValueArray
	AnyValueKVList
	AnyValueBytes
)

// String returns the OTLP/JSON field name of the variant.
func (k AnyValueKind) String() string {
	switch k {
	case AnyValueString:
		return "stringValue"
	case AnyValueBool:
		return "boolValue"
	case AnyValueInt:
		return "intValue"
	case AnyValueDouble:
		return "doubleValue"
	case AnyValueArray:
		return "arrayValue"
	case AnyValueKVList:
		return "kvlistValue"
	case AnyValueBytes:
		return "bytesValue"
	default:
		return "empty"
	}
}

// Kind reports which variant the value holds. It reports AnyValueEmpty for
// the empty value; several variants set at once is undefined and reported by
// Validate.
func (v *AnyValue) Kind() AnyValueKind {
	if v == nil || v.StringValue == nil && v.BoolValue == nil && v.IntValue == nil &&
		v.DoubleValue == nil && v.ArrayValue == nil && v.KVListValue == nil &&
		v.BytesValue == nil {
		return AnyValueEmpty
	}
	switch {
	case v.StringValue != nil:
		return AnyValueString
	case v.BoolValue != nil:
		return AnyValueBool
	case v.IntValue != nil:
		return AnyValueInt
	case v.DoubleValue != nil:
		return AnyValueDouble
	case v.ArrayValue != nil:
		return AnyValueArray
	case v.KVListValue != nil:
		return AnyValueKVList
	default:
		return AnyValueBytes
	}
}

// Validate reports an error when more than one variant is set, which OTLP
// forbids because AnyValue is a oneof. An empty AnyValue is valid.
func (v *AnyValue) Validate() error {
	if v == nil {
		return nil
	}
	set := 0
	if v.StringValue != nil {
		set++
	}
	if v.BoolValue != nil {
		set++
	}
	if v.IntValue != nil {
		set++
	}
	if v.DoubleValue != nil {
		set++
	}
	if v.ArrayValue != nil {
		set++
	}
	if v.KVListValue != nil {
		set++
	}
	if v.BytesValue != nil {
		set++
	}
	if set > 1 {
		return fmt.Errorf("model: AnyValue must hold at most one variant, got %d", set)
	}
	return nil
}

// ArrayValue is an ordered list of AnyValue.
type ArrayValue struct {
	Values []*AnyValue `json:"values,omitempty"`
}

// KeyValueList is an ordered list of KeyValue.
type KeyValueList struct {
	Values []*KeyValue `json:"values,omitempty"`
}

// KeyValue is one attribute: a name plus its value.
type KeyValue struct {
	Key   string    `json:"key"`
	Value *AnyValue `json:"value,omitempty"`
}

// InstrumentationScope identifies the library that produced telemetry.
type InstrumentationScope struct {
	Name                   string      `json:"name,omitempty"`
	Version                string      `json:"version,omitempty"`
	Attributes             []*KeyValue `json:"attributes,omitempty"`
	DroppedAttributesCount uint32      `json:"droppedAttributesCount,omitempty"`
}

// Resource describes the entity that produced telemetry.
type Resource struct {
	Attributes             []*KeyValue `json:"attributes,omitempty"`
	DroppedAttributesCount uint32      `json:"droppedAttributesCount,omitempty"`
}

// String renders an AnyValue for human readable output. Nested values are
// rendered one level deep; arrays and lists fall back to their JSON form.
func (v *AnyValue) String() string {
	if v == nil {
		return ""
	}
	switch v.Kind() {
	case AnyValueString:
		return strconv.Quote(*v.StringValue)
	case AnyValueBool:
		return strconv.FormatBool(*v.BoolValue)
	case AnyValueInt:
		return strconv.FormatInt(int64(*v.IntValue), 10)
	case AnyValueDouble:
		return strconv.FormatFloat(*v.DoubleValue, 'g', -1, 64)
	case AnyValueBytes:
		return fmt.Sprintf("bytes(%d)", len(*v.BytesValue))
	case AnyValueArray:
		if v.ArrayValue == nil || len(v.ArrayValue.Values) == 0 {
			return "[]"
		}
		return "[...]"
	case AnyValueKVList:
		if v.KVListValue == nil || len(v.KVListValue.Values) == 0 {
			return "{}"
		}
		return "{...}"
	default:
		return ""
	}
}
