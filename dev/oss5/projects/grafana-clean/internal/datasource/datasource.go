// Package datasource abstracts a query that produces a DataFrame and the
// validation of the frame it produced.
//
// A DataSource is a small interface so that the alerting engine can be tested
// against an in memory frame without a network. The validation rules (time
// window and label matchers) are the same ones a real client applies to the
// response of a query API.
package datasource

import (
	"context"
	"errors"
	"fmt"
	"sort"
	"time"

	"example.com/grafana-clean/internal/dataframe"
)

// Sentinel errors returned by this package.
var (
	// ErrInvalidRange is returned for a query whose end is before its start.
	ErrInvalidRange = errors.New("datasource: invalid time range")
	// ErrNegativeLimit is returned for a negative row limit.
	ErrNegativeLimit = errors.New("datasource: invalid row limit")
	// ErrNilResponse is returned when a response holds no frame.
	ErrNilResponse = errors.New("datasource: response has no frame")
	// ErrEmptyFrame is returned when a validated frame has no rows.
	ErrEmptyFrame = errors.New("datasource: frame has no rows")
	// ErrTimeOutOfRange is returned when a row is outside the query window.
	ErrTimeOutOfRange = errors.New("datasource: row is outside the time range")
	// ErrLabelMismatch is returned when a row does not satisfy a label matcher.
	ErrLabelMismatch = errors.New("datasource: row does not match the label filter")
	// ErrTooManyRows is returned when a frame exceeds the row limit.
	ErrTooManyRows = errors.New("datasource: frame has too many rows")
	// ErrDuplicateSource is returned when a name is registered twice.
	ErrDuplicateSource = errors.New("datasource: duplicate data source name")
	// ErrUnknownSource is returned when a name is not registered.
	ErrUnknownSource = errors.New("datasource: unknown data source")
	// ErrNoSourceName is returned for a source without a name.
	ErrNoSourceName = errors.New("datasource: data source needs a name")
)

// Query is a request for the rows of a window of time that match a set of
// label values.
//
// Start and End are inclusive. Labels are equality matchers, and each name must
// be a field of the frame the source produces. MaxRows, when positive, limits
// the number of rows a single response may carry.
type Query struct {
	RefID   string            `json:"refId,omitempty"`
	Start   time.Time         `json:"start"`
	End     time.Time         `json:"end"`
	Labels  map[string]string `json:"labels,omitempty"`
	MaxRows int               `json:"maxRows,omitempty"`
}

// Validate reports whether the query can be run.
func (q Query) Validate() error {
	if q.End.Before(q.Start) {
		return fmt.Errorf("%w: end %s is before start %s", ErrInvalidRange, q.End.UTC(), q.Start.UTC())
	}
	if q.MaxRows < 0 {
		return fmt.Errorf("%w: %d", ErrNegativeLimit, q.MaxRows)
	}
	return nil
}

// LabelNames returns the label names the query filters on, in a stable order.
func (q Query) LabelNames() []string {
	names := make([]string, 0, len(q.Labels))
	for name := range q.Labels {
		names = append(names, name)
	}
	sort.Strings(names)
	return names
}

// Response is what a data source produced for one query.
type Response struct {
	RefID string               `json:"refId,omitempty"`
	Frame *dataframe.DataFrame `json:"frame"`
}

// DataSource runs a query and returns a frame.
//
// Name identifies the source in a Registry. Implementations must return an
// error rather than a frame they cannot fill, and must honour the time window
// and the label matchers of the query.
type DataSource interface {
	Name() string
	Query(ctx context.Context, query Query) (*Response, error)
}

// Validate reports whether a frame is a valid answer to a query.
//
// The frame must have rows, every timestamp must lie inside the window, every
// row must satisfy every label matcher and the row count must stay within the
// limit. A matcher that names a field the frame does not have can never be
// satisfied and is reported as a mismatch.
func Validate(query Query, response *Response) error {
	if err := query.Validate(); err != nil {
		return err
	}
	if response == nil || response.Frame == nil {
		return fmt.Errorf("%w: query %q", ErrNilResponse, query.RefID)
	}
	frame := response.Frame
	if err := frame.Validate(); err != nil {
		return err
	}
	if frame.Len() == 0 {
		return fmt.Errorf("%w: query %q", ErrEmptyFrame, query.RefID)
	}
	if query.MaxRows > 0 && frame.Len() > query.MaxRows {
		return fmt.Errorf("%w: %d rows, limit %d", ErrTooManyRows, frame.Len(), query.MaxRows)
	}
	timeField := timeFieldOf(frame)
	for row := 0; row < frame.Len(); row++ {
		for _, name := range query.LabelNames() {
			field, err := frame.Field(name)
			if err != nil {
				return fmt.Errorf("%w: label %q is not a field of the frame", ErrLabelMismatch, name)
			}
			got, err := field.Text(row)
			if err != nil {
				return fmt.Errorf("%w: row %d label %q: %v", ErrLabelMismatch, row, name, err)
			}
			if got != query.Labels[name] {
				return fmt.Errorf("%w: row %d label %q = %q, want %q", ErrLabelMismatch, row, name, got, query.Labels[name])
			}
		}
		if timeField == nil {
			continue
		}
		stamp, err := timeField.Timestamp(row)
		if err != nil {
			return fmt.Errorf("%w: row %d: %v", ErrTimeOutOfRange, row, err)
		}
		if stamp.Before(query.Start) || stamp.After(query.End) {
			return fmt.Errorf("%w: row %d is at %s, window is %s..%s",
				ErrTimeOutOfRange, row, stamp.UTC(), query.Start.UTC(), query.End.UTC())
		}
	}
	return nil
}

// timeFieldOf returns the first time field of a frame, or nil.
func timeFieldOf(frame *dataframe.DataFrame) *dataframe.Field {
	for _, field := range frame.Fields {
		if field.Type == dataframe.FieldTypeTime {
			return field
		}
	}
	return nil
}

// MemorySource serves windows of a frame that is already in memory. It is the
// test double of a data source and the fixture used by the example CLI.
//
// The frame it is built with must have a time field for the window filter to do
// anything, and one string field per label the query may filter on.
type MemorySource struct {
	name  string
	frame *dataframe.DataFrame
}

// NewMemorySource wraps a frame. The source keeps a copy, so later changes to
// the caller frame do not change what it serves.
func NewMemorySource(name string, frame *dataframe.DataFrame) (*MemorySource, error) {
	if name == "" {
		return nil, ErrNoSourceName
	}
	if frame == nil {
		return nil, ErrNilResponse
	}
	if err := frame.Validate(); err != nil {
		return nil, err
	}
	return &MemorySource{name: name, frame: frame.Clone()}, nil
}

// Name returns the name the source is registered under.
func (s *MemorySource) Name() string { return s.name }

// Rows returns the number of rows the source holds.
func (s *MemorySource) Rows() int {
	if s == nil || s.frame == nil {
		return 0
	}
	return s.frame.Len()
}

// Frame returns a copy of the whole frame of the source.
func (s *MemorySource) Frame() *dataframe.DataFrame {
	if s == nil {
		return nil
	}
	return s.frame.Clone()
}

// Query returns the rows of the window that satisfy every label matcher.
func (s *MemorySource) Query(ctx context.Context, query Query) (*Response, error) {
	if s == nil || s.frame == nil {
		return nil, fmt.Errorf("%w: %q", ErrUnknownSource, "memory")
	}
	if err := query.Validate(); err != nil {
		return nil, err
	}
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	kept := make([]*dataframe.Field, 0, len(s.frame.Fields))
	for _, field := range s.frame.Fields {
		clone := field.Clone()
		clone.Values = nil
		kept = append(kept, clone)
	}
	timeField := timeFieldOf(s.frame)
	for row := 0; row < s.frame.Len(); row++ {
		if !s.rowMatches(row, query, timeField) {
			continue
		}
		for i, field := range kept {
			field.Values = append(field.Values, s.frame.Fields[i].Values[row])
		}
	}
	frame, err := dataframe.NewDataFrame(s.frame.Name, kept...)
	if err != nil {
		return nil, err
	}
	return &Response{RefID: query.RefID, Frame: frame}, nil
}

// rowMatches reports whether a row satisfies the window and the matchers.
func (s *MemorySource) rowMatches(row int, query Query, timeField *dataframe.Field) bool {
	for _, name := range query.LabelNames() {
		field, err := s.frame.Field(name)
		if err != nil {
			return false
		}
		got, err := field.Text(row)
		if err != nil || got != query.Labels[name] {
			return false
		}
	}
	if timeField == nil {
		return true
	}
	stamp, err := timeField.Timestamp(row)
	if err != nil {
		return false
	}
	return !stamp.Before(query.Start) && !stamp.After(query.End)
}

// Registry maps names to data sources, the layer a rule consults to find the
// source it queries.
type Registry struct {
	sources map[string]DataSource
}

// NewRegistry builds a registry from sources with unique names.
func NewRegistry(sources ...DataSource) (*Registry, error) {
	r := &Registry{sources: make(map[string]DataSource, len(sources))}
	for _, source := range sources {
		if err := r.Add(source); err != nil {
			return nil, err
		}
	}
	return r, nil
}

// Add registers a source. A nil source and a duplicate name are rejected.
func (r *Registry) Add(source DataSource) error {
	if r == nil || r.sources == nil {
		return fmt.Errorf("%w: registry is not usable", ErrUnknownSource)
	}
	if source == nil {
		return fmt.Errorf("%w: nil source", ErrUnknownSource)
	}
	if source.Name() == "" {
		return ErrNoSourceName
	}
	if _, exists := r.sources[source.Name()]; exists {
		return fmt.Errorf("%w: %q", ErrDuplicateSource, source.Name())
	}
	r.sources[source.Name()] = source
	return nil
}

// Len returns the number of registered sources.
func (r *Registry) Len() int {
	if r == nil {
		return 0
	}
	return len(r.sources)
}

// Names returns the registered names in a stable order.
func (r *Registry) Names() []string {
	if r == nil {
		return nil
	}
	names := make([]string, 0, len(r.sources))
	for name := range r.sources {
		names = append(names, name)
	}
	sort.Strings(names)
	return names
}

// Get returns a source by name.
func (r *Registry) Get(name string) (DataSource, bool) {
	if r == nil {
		return nil, false
	}
	source, ok := r.sources[name]
	return source, ok
}

// Query runs a query against a registered source and validates the response.
func (r *Registry) Query(ctx context.Context, sourceName string, query Query) (*Response, error) {
	source, ok := r.Get(sourceName)
	if !ok {
		return nil, fmt.Errorf("%w: %q", ErrUnknownSource, sourceName)
	}
	response, err := source.Query(ctx, query)
	if err != nil {
		return nil, err
	}
	if err := Validate(query, response); err != nil {
		return nil, err
	}
	return response, nil
}
