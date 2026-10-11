package dataframe

import (
	"bytes"
	"encoding/json"
	"fmt"
	"math"
	"time"
)

// fieldJSON mirrors Field but keeps the values as raw JSON so that the field
// type, not the JSON token, decides how a value is stored.
type fieldJSON struct {
	Name   string            `json:"name"`
	Type   FieldType         `json:"type"`
	Values []json.RawMessage `json:"values"`
	Labels map[string]string `json:"labels,omitempty"`
}

// MarshalJSON renders the field with values normalised for its type: times as
// RFC3339 strings with nanosecond precision, missing values as null and the
// special numbers as the strings "NaN", "+Inf" and "-Inf".
func (f *Field) MarshalJSON() ([]byte, error) {
	if f == nil {
		return []byte("null"), nil
	}
	out := fieldJSON{Name: f.Name, Type: f.Type, Labels: f.Labels}
	for i, v := range f.Values {
		token, err := marshalValue(v, f.Type)
		if err != nil {
			return nil, fmt.Errorf("dataframe: field %q row %d: %w", f.Name, i, err)
		}
		out.Values = append(out.Values, token)
	}
	return json.Marshal(out)
}

func marshalValue(v any, t FieldType) (json.RawMessage, error) {
	if v == nil {
		return json.RawMessage("null"), nil
	}
	switch t {
	case FieldTypeTime:
		tm, err := AsTime(v)
		if err != nil {
			return nil, err
		}
		return json.Marshal(tm.UTC().Format(time.RFC3339Nano))
	case FieldTypeNumber:
		n, err := AsNumber(v)
		if err != nil {
			return nil, err
		}
		switch {
		case math.IsNaN(n):
			return json.Marshal("NaN")
		case math.IsInf(n, 1):
			return json.Marshal("+Inf")
		case math.IsInf(n, -1):
			return json.Marshal("-Inf")
		}
		return json.Marshal(n)
	case FieldTypeBool:
		b, err := AsBool(v)
		if err != nil {
			return nil, err
		}
		return json.Marshal(b)
	default:
		s, err := AsText(v)
		if err != nil {
			return nil, err
		}
		return json.Marshal(s)
	}
}

// UnmarshalJSON decodes a field. Values are stored in the canonical form of the
// field type, so a time column decodes to time.Time and a number column decodes
// to float64 even when the JSON holds a quoted value such as "NaN".
func (f *Field) UnmarshalJSON(data []byte) error {
	var in fieldJSON
	if err := json.Unmarshal(data, &in); err != nil {
		return err
	}
	if in.Name == "" {
		return ErrEmptyFieldName
	}
	t, err := ParseFieldType(string(in.Type))
	if err != nil {
		return err
	}
	values := make([]any, 0, len(in.Values))
	for i, raw := range in.Values {
		v, err := unmarshalValue(raw, t)
		if err != nil {
			return fmt.Errorf("dataframe: field %q row %d: %w", in.Name, i, err)
		}
		values = append(values, v)
	}
	f.Name = in.Name
	f.Type = t
	f.Values = values
	f.Labels = in.Labels
	return nil
}

func unmarshalValue(raw json.RawMessage, t FieldType) (any, error) {
	if string(bytes.TrimSpace(raw)) == "null" {
		return nil, nil
	}
	var v any
	if err := json.Unmarshal(raw, &v); err != nil {
		return nil, err
	}
	return Coerce(v, t)
}

// frameJSON is DataFrame without its own JSON methods.
type frameJSON DataFrame

// UnmarshalJSON decodes a frame and validates it afterwards, so a decoded frame
// always satisfies Validate.
func (df *DataFrame) UnmarshalJSON(data []byte) error {
	var in frameJSON
	if err := json.Unmarshal(data, &in); err != nil {
		return err
	}
	*df = DataFrame(in)
	if err := df.Validate(); err != nil {
		return err
	}
	return nil
}

// DecodeJSON decodes a frame from JSON text.
func DecodeJSON(data []byte) (*DataFrame, error) {
	var df DataFrame
	if err := json.Unmarshal(data, &df); err != nil {
		return nil, err
	}
	return &df, nil
}

// EncodeJSON renders a frame as JSON.
func (df *DataFrame) EncodeJSON() ([]byte, error) {
	return json.Marshal(df)
}
