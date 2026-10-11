package dataframe

import (
	"errors"
	"fmt"
	"math"
	"sort"
	"strings"
	"time"
)

// Errors returned by DataFrame operations.
var (
	// ErrNilFrame is returned when a nil frame is used.
	ErrNilFrame = errors.New("dataframe: frame is nil")
	// ErrEmptyFrame is returned when an operation needs at least one field.
	ErrEmptyFrame = errors.New("dataframe: frame has no fields")
	// ErrDuplicateField is returned when two fields share a name.
	ErrDuplicateField = errors.New("dataframe: duplicate field name")
	// ErrFieldNotFound is returned when a field name does not exist.
	ErrFieldNotFound = errors.New("dataframe: field not found")
	// ErrRowLenMismatch is returned when a row does not have one value per field.
	ErrRowLenMismatch = errors.New("dataframe: row length does not match field count")
	// ErrRaggedFields is returned when fields have different row counts.
	ErrRaggedFields = errors.New("dataframe: fields have different row counts")
)

// AggFunc is a supported aggregation for GroupBy.
type AggFunc int

// The supported aggregations.
const (
	// AggSum adds the non null numeric values of the group.
	AggSum AggFunc = iota
	// AggAvg averages the non null numeric values of the group.
	AggAvg
	// AggMin returns the smallest non null numeric value of the group.
	AggMin
	// AggMax returns the largest non null numeric value of the group.
	AggMax
	// AggCount counts the non null values of the group.
	AggCount
	// AggLast returns the last value of the group, missing values included.
	AggLast
)

func (a AggFunc) String() string {
	switch a {
	case AggSum:
		return "sum"
	case AggAvg:
		return "avg"
	case AggMin:
		return "min"
	case AggMax:
		return "max"
	case AggCount:
		return "count"
	case AggLast:
		return "last"
	}
	return fmt.Sprintf("AggFunc(%d)", int(a))
}

// Valid reports whether a is a supported aggregation.
func (a AggFunc) Valid() bool {
	return a >= AggSum && a <= AggLast
}

// Aggregation is one aggregate computed by GroupBy.
//
// Field names the input column and As the output column name. When As is empty
// the output name is "<func>_<field>", for example "sum_value".
type Aggregation struct {
	Func  AggFunc
	Field string
	As    string
}

// OutputName returns the field name the aggregation produces.
func (a Aggregation) OutputName() string {
	if a.As != "" {
		return a.As
	}
	return a.Func.String() + "_" + a.Field
}

// DataFrame is a frame: an ordered set of named fields that all have the same
// number of rows, plus the queries that act on it.
type DataFrame struct {
	Name   string   `json:"name,omitempty"`
	Fields []*Field `json:"fields"`
}

// NewDataFrame builds a frame from fields. It rejects empty frames, empty or
// duplicate field names, unknown field types and fields of different lengths,
// and it normalises every value into the canonical storage of its field.
// The frame takes ownership of the fields it is given.
func NewDataFrame(name string, fields ...*Field) (*DataFrame, error) {
	if len(fields) == 0 {
		return nil, ErrEmptyFrame
	}
	names := make(map[string]bool, len(fields))
	rows := -1
	for _, f := range fields {
		if f == nil {
			return nil, ErrNilField
		}
		if f.Name == "" {
			return nil, ErrEmptyFieldName
		}
		if !f.Type.Valid() {
			return nil, fmt.Errorf("dataframe: field %q has unknown type %q", f.Name, f.Type)
		}
		if names[f.Name] {
			return nil, fmt.Errorf("%w: %q", ErrDuplicateField, f.Name)
		}
		names[f.Name] = true
		if rows < 0 {
			rows = f.Len()
		} else if f.Len() != rows {
			return nil, fmt.Errorf("%w: field %q has %d rows, want %d", ErrRaggedFields, f.Name, f.Len(), rows)
		}
	}
	df := &DataFrame{Name: name, Fields: fields}
	if err := df.normalize(); err != nil {
		return nil, err
	}
	return df, nil
}

// normalize rewrites every value into the canonical storage of its field and
// reports the first value that cannot be stored.
func (df *DataFrame) normalize() error {
	for _, f := range df.Fields {
		for i, v := range f.Values {
			stored, err := Coerce(v, f.Type)
			if err != nil {
				return fmt.Errorf("dataframe: field %q row %d: %w", f.Name, i, err)
			}
			f.Values[i] = stored
		}
	}
	return nil
}

// Validate reports whether the frame is internally consistent: at least one
// field, unique field names, valid types and equal row counts.
func (df *DataFrame) Validate() error {
	if df == nil || len(df.Fields) == 0 {
		return ErrEmptyFrame
	}
	names := make(map[string]bool, len(df.Fields))
	rows := -1
	for _, f := range df.Fields {
		if f == nil {
			return ErrNilField
		}
		if f.Name == "" {
			return ErrEmptyFieldName
		}
		if !f.Type.Valid() {
			return fmt.Errorf("dataframe: field %q has unknown type %q", f.Name, f.Type)
		}
		if names[f.Name] {
			return fmt.Errorf("%w: %q", ErrDuplicateField, f.Name)
		}
		names[f.Name] = true
		if rows < 0 {
			rows = f.Len()
		} else if f.Len() != rows {
			return fmt.Errorf("%w: field %q has %d rows, want %d", ErrRaggedFields, f.Name, f.Len(), rows)
		}
	}
	return nil
}

// Len returns the number of rows in the frame.
func (df *DataFrame) Len() int {
	if df == nil || len(df.Fields) == 0 {
		return 0
	}
	return df.Fields[0].Len()
}

// FieldNames returns the field names in frame order.
func (df *DataFrame) FieldNames() []string {
	if df == nil {
		return nil
	}
	out := make([]string, 0, len(df.Fields))
	for _, f := range df.Fields {
		out = append(out, f.Name)
	}
	return out
}

// Field looks up a field by name.
func (df *DataFrame) Field(name string) (*Field, error) {
	if df == nil {
		return nil, ErrNilFrame
	}
	for _, f := range df.Fields {
		if f != nil && f.Name == name {
			return f, nil
		}
	}
	return nil, fmt.Errorf("%w: %q", ErrFieldNotFound, name)
}

// Value returns the raw stored value of a field at a row.
func (df *DataFrame) Value(field string, row int) (any, error) {
	f, err := df.Field(field)
	if err != nil {
		return nil, err
	}
	return f.at(row)
}

// Row returns the row as a map of field name to raw value.
func (df *DataFrame) Row(row int) (map[string]any, error) {
	if df == nil {
		return nil, ErrNilFrame
	}
	if row < 0 || row >= df.Len() {
		return nil, ErrIndexOutOfRange
	}
	out := make(map[string]any, len(df.Fields))
	for _, f := range df.Fields {
		out[f.Name] = f.Values[row]
	}
	return out, nil
}

// Clone returns a deep copy of the frame.
func (df *DataFrame) Clone() *DataFrame {
	if df == nil {
		return nil
	}
	out := &DataFrame{Name: df.Name}
	for _, f := range df.Fields {
		out.Fields = append(out.Fields, f.Clone())
	}
	return out
}

// AppendRow appends one row. Every value is coerced to the type of its field
// and the row is only appended once all values are convertible, so a rejected
// row never leaves the frame half updated.
func (df *DataFrame) AppendRow(values ...any) error {
	if df == nil || len(df.Fields) == 0 {
		return ErrEmptyFrame
	}
	if len(values) != len(df.Fields) {
		return fmt.Errorf("%w: got %d values, frame has %d fields", ErrRowLenMismatch, len(values), len(df.Fields))
	}
	stored := make([]any, len(values))
	for i, v := range values {
		f := df.Fields[i]
		s, err := Coerce(v, f.Type)
		if err != nil {
			return fmt.Errorf("dataframe: field %q: %w", f.Name, err)
		}
		stored[i] = s
	}
	for i, f := range df.Fields {
		f.Values = append(f.Values, stored[i])
	}
	return nil
}

// AppendRows appends rows in order, stopping at the first failure. Rows that
// were accepted before the failure are kept.
func (df *DataFrame) AppendRows(rows [][]any) error {
	for i, row := range rows {
		if err := df.AppendRow(row...); err != nil {
			return fmt.Errorf("dataframe: row %d: %w", i, err)
		}
	}
	return nil
}

// SortBy orders the rows by one field.
//
// Missing values are always ordered last, whatever the direction. The sort is
// stable, so rows that compare equal keep their relative order.
func (df *DataFrame) SortBy(name string, descending bool) error {
	if df == nil || len(df.Fields) == 0 {
		return ErrEmptyFrame
	}
	f, err := df.Field(name)
	if err != nil {
		return err
	}
	n := df.Len()
	order := make([]int, n)
	for i := range order {
		order[i] = i
	}
	var sortErr error
	sort.SliceStable(order, func(a, b int) bool {
		if sortErr != nil {
			return false
		}
		c, err := compareValues(f.Values[order[a]], f.Values[order[b]], f.Type, descending)
		if err != nil {
			sortErr = fmt.Errorf("dataframe: sort by field %q: %w", name, err)
			return false
		}
		return c < 0
	})
	if sortErr != nil {
		return sortErr
	}
	sorted := true
	for i, idx := range order {
		if i != idx {
			sorted = false
			break
		}
	}
	if sorted {
		return nil
	}
	for _, field := range df.Fields {
		values := make([]any, n)
		for i, idx := range order {
			values[i] = field.Values[idx]
		}
		field.Values = values
	}
	return nil
}

// compareValues compares two values of a field, ordering nil last whatever the
// direction. It returns a negative number when a sorts before b.
func compareValues(a, b any, t FieldType, descending bool) (int, error) {
	if a == nil || b == nil {
		switch {
		case a == nil && b == nil:
			return 0, nil
		case a == nil:
			return 1, nil
		default:
			return -1, nil
		}
	}
	var c int
	switch t {
	case FieldTypeNumber:
		x, err := AsNumber(a)
		if err != nil {
			return 0, err
		}
		y, err := AsNumber(b)
		if err != nil {
			return 0, err
		}
		switch {
		case x < y:
			c = -1
		case x > y:
			c = 1
		}
	case FieldTypeString:
		x, err := AsText(a)
		if err != nil {
			return 0, err
		}
		y, err := AsText(b)
		if err != nil {
			return 0, err
		}
		c = strings.Compare(x, y)
	case FieldTypeBool:
		x, err := AsBool(a)
		if err != nil {
			return 0, err
		}
		y, err := AsBool(b)
		if err != nil {
			return 0, err
		}
		switch {
		case x == y:
			c = 0
		case !x:
			c = -1
		default:
			c = 1
		}
	default:
		x, err := AsTime(a)
		if err != nil {
			return 0, err
		}
		y, err := AsTime(b)
		if err != nil {
			return 0, err
		}
		c = x.Compare(y)
	}
	if descending {
		c = -c
	}
	return c, nil
}

// keyText renders a value as the string used to group rows.
func keyText(v any, t FieldType) (string, error) {
	if v == nil {
		return "\x00", nil
	}
	switch t {
	case FieldTypeNumber:
		n, err := AsNumber(v)
		if err != nil {
			return "", err
		}
		return FormatFloat(n), nil
	case FieldTypeString:
		return AsText(v)
	case FieldTypeBool:
		b, err := AsBool(v)
		if err != nil {
			return "", err
		}
		if b {
			return "true", nil
		}
		return "false", nil
	default:
		tv, err := AsTime(v)
		if err != nil {
			return "", err
		}
		return tv.Format(time.RFC3339Nano), nil
	}
}

// GroupBy aggregates the rows of the frame by the given key fields.
//
// The result has the key fields in the requested order followed by one field
// per aggregation. Groups are emitted ordered by their key, which keeps the
// output deterministic. Key values keep their own field type, aggregate values
// are numbers except AggLast, which keeps the input field type. A group whose
// values are all missing yields a missing sum, avg, min or max.
func (df *DataFrame) GroupBy(keys []string, aggs []Aggregation) (*DataFrame, error) {
	if df == nil {
		return nil, ErrNilFrame
	}
	if len(aggs) == 0 {
		return nil, fmt.Errorf("dataframe: GroupBy needs at least one aggregation")
	}
	keyFields := make([]*Field, len(keys))
	seenKeys := make(map[string]bool, len(keys))
	for i, k := range keys {
		if seenKeys[k] {
			return nil, fmt.Errorf("%w: %q", ErrDuplicateField, k)
		}
		seenKeys[k] = true
		f, err := df.Field(k)
		if err != nil {
			return nil, err
		}
		keyFields[i] = f
	}
	aggFields := make([]*Field, len(aggs))
	for i, a := range aggs {
		if !a.Func.Valid() {
			return nil, fmt.Errorf("dataframe: unknown aggregation %d", int(a.Func))
		}
		f, err := df.Field(a.Field)
		if err != nil {
			return nil, err
		}
		aggFields[i] = f
	}

	type group struct {
		keyValues []any
		values    [][]any
	}
	groups := make(map[string]*group)
	order := make([]string, 0, df.Len())
	for r := 0; r < df.Len(); r++ {
		parts := make([]string, len(keys))
		kv := make([]any, len(keys))
		for i, kf := range keyFields {
			kv[i] = kf.Values[r]
			text, err := keyText(kv[i], kf.Type)
			if err != nil {
				return nil, fmt.Errorf("dataframe: group by field %q: %w", kf.Name, err)
			}
			parts[i] = kf.Name + "\x1f" + text
		}
		id := strings.Join(parts, "\x1e")
		g, ok := groups[id]
		if !ok {
			g = &group{keyValues: kv, values: make([][]any, len(aggs))}
			groups[id] = g
			order = append(order, id)
		}
		for j := range aggFields {
			g.values[j] = append(g.values[j], aggFields[j].Values[r])
		}
	}
	sort.Strings(order)

	out := make([]*Field, 0, len(keys)+len(aggs))
	for i := range keyFields {
		kf := keyFields[i]
		out = append(out, &Field{Name: kf.Name, Type: kf.Type, Labels: copyLabels(kf.Labels)})
	}
	for i, a := range aggs {
		t := aggFields[i].Type
		if a.Func != AggLast {
			t = FieldTypeNumber
		}
		out = append(out, &Field{Name: a.OutputName(), Type: t})
	}
	result, err := NewDataFrame(df.Name, out...)
	if err != nil {
		return nil, err
	}
	for _, id := range order {
		g := groups[id]
		for i := range keyFields {
			result.Fields[i].Values = append(result.Fields[i].Values, g.keyValues[i])
		}
		for i, a := range aggs {
			field := result.Fields[len(keys)+i]
			v, err := applyAggregation(a, aggFields[i], g.values[i])
			if err != nil {
				return nil, err
			}
			stored, err := Coerce(v, field.Type)
			if err != nil {
				return nil, err
			}
			field.Values = append(field.Values, stored)
		}
	}
	return result, nil
}

// applyAggregation reduces the collected values of one group.
func applyAggregation(a Aggregation, field *Field, values []any) (any, error) {
	switch a.Func {
	case AggCount:
		n := 0
		for _, v := range values {
			if v != nil {
				n++
			}
		}
		return float64(n), nil
	case AggLast:
		if len(values) == 0 {
			return nil, nil
		}
		return values[len(values)-1], nil
	}
	numbers := make([]float64, 0, len(values))
	for _, v := range values {
		if v == nil {
			continue
		}
		n, err := AsNumber(v)
		if err != nil {
			return nil, fmt.Errorf("dataframe: aggregate %s over field %q: %w", a.Func, a.Field, err)
		}
		if math.IsNaN(n) {
			continue
		}
		numbers = append(numbers, n)
	}
	if len(numbers) == 0 {
		return nil, nil
	}
	var result float64
	switch a.Func {
	case AggSum:
		for _, n := range numbers {
			result += n
		}
	case AggAvg:
		for _, n := range numbers {
			result += n
		}
		result /= float64(len(numbers))
	case AggMin:
		result = numbers[0]
		for _, n := range numbers[1:] {
			if n < result {
				result = n
			}
		}
	case AggMax:
		result = numbers[0]
		for _, n := range numbers[1:] {
			if n > result {
				result = n
			}
		}
	default:
		return nil, fmt.Errorf("dataframe: unknown aggregation %d", int(a.Func))
	}
	return result, nil
}
