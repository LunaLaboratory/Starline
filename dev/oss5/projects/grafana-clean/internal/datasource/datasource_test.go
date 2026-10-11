package datasource

import (
	"context"
	"errors"
	"testing"
	"time"

	"example.com/grafana-clean/internal/dataframe"
)

func fixture(t *testing.T) *dataframe.DataFrame {
	t.Helper()
	base := time.Date(2026, 10, 11, 9, 0, 0, 0, time.UTC)
	times := make([]any, 4)
	for i := range times {
		times[i] = base.Add(time.Duration(i) * time.Minute)
	}
	timeField, err := dataframe.NewField("time", dataframe.FieldTypeTime, times...)
	if err != nil {
		t.Fatalf("time field: %v", err)
	}
	hostField, err := dataframe.NewField("host", dataframe.FieldTypeString, "a", "a", "b", "b")
	if err != nil {
		t.Fatalf("host field: %v", err)
	}
	valueField, err := dataframe.NewField("value", dataframe.FieldTypeNumber, 1, 2, 3, nil)
	if err != nil {
		t.Fatalf("value field: %v", err)
	}
	frame, err := dataframe.NewDataFrame("cpu", timeField, hostField, valueField)
	if err != nil {
		t.Fatalf("frame: %v", err)
	}
	return frame
}

// window builds a query for a slice of the fixture day, for example
// window("09:00", "09:01") covers the first two minutes of the fixture frame.
func window(start, end string) Query {
	base := time.Date(2026, 10, 11, 9, 0, 0, 0, time.UTC)
	return Query{RefID: "A", Start: clockOffset(base, start), End: clockOffset(base, end)}
}

// clockOffset returns base shifted to a wall clock time on the same day.
func clockOffset(base time.Time, clock string) time.Time {
	parsed, err := time.Parse("15:04", clock)
	if err != nil {
		panic(err)
	}
	minutes := parsed.Hour()*60 + parsed.Minute() - (base.Hour()*60 + base.Minute())
	return base.Add(time.Duration(minutes) * time.Minute)
}

func TestMemorySourceTimeWindow(t *testing.T) {
	source, err := NewMemorySource("cpu", fixture(t))
	if err != nil {
		t.Fatalf("NewMemorySource: %v", err)
	}
	if source.Name() != "cpu" {
		t.Errorf("Name() = %q, want cpu", source.Name())
	}
	if source.Rows() != 4 {
		t.Fatalf("Rows() = %d, want 4", source.Rows())
	}
	response, err := source.Query(context.Background(), window("09:00", "09:01"))
	if err != nil {
		t.Fatalf("Query: %v", err)
	}
	if response.Frame.Len() != 2 {
		t.Errorf("rows = %d, want 2 (the window is inclusive on both ends)", response.Frame.Len())
	}
	if got, _ := response.Frame.Value("host", 1); got != "a" {
		t.Errorf("row 1 host = %v, want a", got)
	}
	if err := Validate(window("09:00", "09:01"), response); err != nil {
		t.Errorf("Validate: %v", err)
	}
	// A window with a single point returns one row.
	single, err := source.Query(context.Background(), window("09:02", "09:02"))
	if err != nil {
		t.Fatalf("Query: %v", err)
	}
	if single.Frame.Len() != 1 {
		t.Errorf("rows = %d, want 1", single.Frame.Len())
	}
	// An empty window is an empty frame, which Validate rejects.
	empty, err := source.Query(context.Background(), window("10:00", "10:05"))
	if err != nil {
		t.Fatalf("Query: %v", err)
	}
	if empty.Frame.Len() != 0 {
		t.Errorf("rows = %d, want 0", empty.Frame.Len())
	}
	if err := Validate(window("10:00", "10:05"), empty); !errors.Is(err, ErrEmptyFrame) {
		t.Errorf("Validate of an empty frame error = %v, want ErrEmptyFrame", err)
	}
}

func TestMemorySourceLabelFilter(t *testing.T) {
	source, err := NewMemorySource("cpu", fixture(t))
	if err != nil {
		t.Fatalf("NewMemorySource: %v", err)
	}
	query := window("09:00", "09:03")
	query.Labels = map[string]string{"host": "b"}
	response, err := source.Query(context.Background(), query)
	if err != nil {
		t.Fatalf("Query: %v", err)
	}
	if response.Frame.Len() != 2 {
		t.Fatalf("rows = %d, want 2", response.Frame.Len())
	}
	for row := 0; row < response.Frame.Len(); row++ {
		if got, _ := response.Frame.Value("host", row); got != "b" {
			t.Errorf("row %d host = %v, want b", row, got)
		}
	}
	if err := Validate(query, response); err != nil {
		t.Errorf("Validate: %v", err)
	}
	// A matcher on a value the frame does not hold simply selects nothing.
	missing := window("09:00", "09:03")
	missing.Labels = map[string]string{"host": "c"}
	if response, err := source.Query(context.Background(), missing); err != nil {
		t.Fatalf("Query: %v", err)
	} else if response.Frame.Len() != 0 {
		t.Errorf("rows = %d, want 0", response.Frame.Len())
	}
	// A matcher on a field that does not exist also selects nothing.
	unknown := window("09:00", "09:03")
	unknown.Labels = map[string]string{"region": "eu"}
	if response, err := source.Query(context.Background(), unknown); err != nil {
		t.Fatalf("Query: %v", err)
	} else if response.Frame.Len() != 0 {
		t.Errorf("rows = %d, want 0", response.Frame.Len())
	}
	if got := query.LabelNames(); len(got) != 1 || got[0] != "host" {
		t.Errorf("LabelNames() = %v, want [host]", got)
	}
}

func TestMemorySourceErrors(t *testing.T) {
	source, err := NewMemorySource("cpu", fixture(t))
	if err != nil {
		t.Fatalf("NewMemorySource: %v", err)
	}
	bad := window("09:05", "09:00")
	if err := bad.Validate(); !errors.Is(err, ErrInvalidRange) {
		t.Errorf("inverted range error = %v, want ErrInvalidRange", err)
	}
	if _, err := source.Query(context.Background(), bad); !errors.Is(err, ErrInvalidRange) {
		t.Errorf("Query error = %v, want ErrInvalidRange", err)
	}
	negative := window("09:00", "09:05")
	negative.MaxRows = -1
	if err := negative.Validate(); !errors.Is(err, ErrNegativeLimit) {
		t.Errorf("negative limit error = %v, want ErrNegativeLimit", err)
	}
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	if _, err := source.Query(ctx, window("09:00", "09:01")); !errors.Is(err, context.Canceled) {
		t.Errorf("cancelled context error = %v, want context.Canceled", err)
	}
	if _, err := NewMemorySource("", fixture(t)); !errors.Is(err, ErrNoSourceName) {
		t.Errorf("nameless source error = %v, want ErrNoSourceName", err)
	}
	if _, err := NewMemorySource("cpu", nil); !errors.Is(err, ErrNilResponse) {
		t.Errorf("nil frame error = %v, want ErrNilResponse", err)
	}
	if _, err := NewMemorySource("cpu", &dataframe.DataFrame{}); !errors.Is(err, dataframe.ErrEmptyFrame) {
		t.Errorf("empty frame error = %v, want ErrEmptyFrame", err)
	}
	// The source holds a copy: changing the caller frame does not change it.
	mutable := fixture(t)
	copied, err := NewMemorySource("cpu", mutable)
	if err != nil {
		t.Fatalf("NewMemorySource: %v", err)
	}
	if err := mutable.SortBy("time", true); err != nil {
		t.Fatalf("SortBy: %v", err)
	}
	response, err := copied.Query(context.Background(), window("09:00", "09:01"))
	if err != nil {
		t.Fatalf("Query: %v", err)
	}
	if got, _ := response.Frame.Value("host", 0); got != "a" {
		t.Errorf("the source shares its frame with the caller: host = %v", got)
	}
}

func TestValidateTable(t *testing.T) {
	query := window("09:00", "09:01")
	frame, err := dataframe.NewDataFrame("cpu",
		mustField(t, "time", dataframe.FieldTypeTime, "2026-10-11T09:00:00Z", "2026-10-11T09:01:00Z"),
		mustField(t, "host", dataframe.FieldTypeString, "a", "a"))
	if err != nil {
		t.Fatalf("frame: %v", err)
	}
	response := &Response{RefID: "A", Frame: frame}
	if err := Validate(query, response); err != nil {
		t.Errorf("Validate: %v", err)
	}
	late, err := dataframe.NewDataFrame("cpu",
		mustField(t, "time", dataframe.FieldTypeTime, "2026-10-11T09:00:30Z", "2026-10-11T09:02:00Z"),
		mustField(t, "host", dataframe.FieldTypeString, "a", "a"))
	if err != nil {
		t.Fatalf("frame: %v", err)
	}
	if err := Validate(query, &Response{Frame: late}); !errors.Is(err, ErrTimeOutOfRange) {
		t.Errorf("late row error = %v, want ErrTimeOutOfRange", err)
	}
	mismatch := window("09:00", "09:01")
	mismatch.Labels = map[string]string{"host": "b"}
	if err := Validate(mismatch, response); !errors.Is(err, ErrLabelMismatch) {
		t.Errorf("label error = %v, want ErrLabelMismatch", err)
	}
	noField := window("09:00", "09:01")
	noField.Labels = map[string]string{"region": "eu"}
	if err := Validate(noField, response); !errors.Is(err, ErrLabelMismatch) {
		t.Errorf("unknown label error = %v, want ErrLabelMismatch", err)
	}
	limited := window("09:00", "09:01")
	limited.MaxRows = 1
	if err := Validate(limited, response); !errors.Is(err, ErrTooManyRows) {
		t.Errorf("row limit error = %v, want ErrTooManyRows", err)
	}
	if err := Validate(query, &Response{RefID: "A"}); !errors.Is(err, ErrNilResponse) {
		t.Errorf("nil frame error = %v, want ErrNilResponse", err)
	}
	if err := Validate(query, nil); !errors.Is(err, ErrNilResponse) {
		t.Errorf("nil response error = %v, want ErrNilResponse", err)
	}
	empty, err := dataframe.NewDataFrame("cpu",
		mustField(t, "time", dataframe.FieldTypeTime),
		mustField(t, "host", dataframe.FieldTypeString))
	if err != nil {
		t.Fatalf("frame: %v", err)
	}
	if err := Validate(query, &Response{Frame: empty}); !errors.Is(err, ErrEmptyFrame) {
		t.Errorf("empty frame error = %v, want ErrEmptyFrame", err)
	}
	broken := window("09:05", "09:00")
	if err := Validate(broken, response); !errors.Is(err, ErrInvalidRange) {
		t.Errorf("invalid range error = %v, want ErrInvalidRange", err)
	}
	// A frame that is not usable is rejected by the frame validation.
	if err := Validate(query, &Response{Frame: &dataframe.DataFrame{Fields: []*dataframe.Field{
		{Name: "time", Type: dataframe.FieldTypeTime, Values: []any{"2026-10-11T09:00:00Z"}},
		{Name: "time", Type: dataframe.FieldTypeTime, Values: []any{"2026-10-11T09:00:00Z"}},
	}}}); err == nil {
		t.Error("a frame with duplicate fields validated, want error")
	}
	// A frame without a time field skips the window check.
	timeless := &Response{Frame: mustFrame(t, "m",
		mustField(t, "host", dataframe.FieldTypeString, "a", "a"))}
	if err := Validate(query, timeless); err != nil {
		t.Errorf("a frame without a time field should validate: %v", err)
	}
}

// mustField is a helper that panics on a bad field, for compact tables.
func mustField(t *testing.T, name string, ft dataframe.FieldType, values ...any) *dataframe.Field {
	t.Helper()
	field, err := dataframe.NewField(name, ft, values...)
	if err != nil {
		t.Fatalf("NewField(%q): %v", name, err)
	}
	return field
}

// mustFrame is a helper that panics on a bad frame.
func mustFrame(t *testing.T, name string, fields ...*dataframe.Field) *dataframe.DataFrame {
	t.Helper()
	frame, err := dataframe.NewDataFrame(name, fields...)
	if err != nil {
		t.Fatalf("NewDataFrame(%q): %v", name, err)
	}
	return frame
}

func TestRegistry(t *testing.T) {
	cpu, err := NewMemorySource("cpu", fixture(t))
	if err != nil {
		t.Fatalf("NewMemorySource: %v", err)
	}
	mem, err := NewMemorySource("mem", fixture(t))
	if err != nil {
		t.Fatalf("NewMemorySource: %v", err)
	}
	registry, err := NewRegistry(cpu, mem)
	if err != nil {
		t.Fatalf("NewRegistry: %v", err)
	}
	if registry.Len() != 2 {
		t.Fatalf("Len() = %d, want 2", registry.Len())
	}
	if names := registry.Names(); len(names) != 2 || names[0] != "cpu" || names[1] != "mem" {
		t.Errorf("Names() = %v", names)
	}
	if _, ok := registry.Get("cpu"); !ok {
		t.Error("cpu is missing")
	}
	if _, ok := registry.Get("ghost"); ok {
		t.Error("an unknown source resolved")
	}
	if err := registry.Add(mem); !errors.Is(err, ErrDuplicateSource) {
		t.Errorf("duplicate error = %v, want ErrDuplicateSource", err)
	}
	if err := registry.Add(nil); !errors.Is(err, ErrUnknownSource) {
		t.Errorf("nil source error = %v, want ErrUnknownSource", err)
	}
	if err := registry.Add(&badSource{}); !errors.Is(err, ErrNoSourceName) {
		t.Errorf("nameless source error = %v, want ErrNoSourceName", err)
	}
	if _, err := NewRegistry(cpu, cpu); !errors.Is(err, ErrDuplicateSource) {
		t.Errorf("NewRegistry with duplicates error = %v, want ErrDuplicateSource", err)
	}
	var nilRegistry *Registry
	if nilRegistry.Len() != 0 || nilRegistry.Names() != nil {
		t.Error("nil registry accessors misbehave")
	}
	if err := nilRegistry.Add(cpu); err == nil {
		t.Error("Add on a nil registry succeeded, want error")
	}
	// Query runs the source and validates the answer in one call.
	response, err := registry.Query(context.Background(), "cpu", window("09:00", "09:01"))
	if err != nil {
		t.Fatalf("Query: %v", err)
	}
	if response.RefID != "A" || response.Frame.Len() != 2 {
		t.Errorf("response = %#v", response)
	}
	if _, err := registry.Query(context.Background(), "ghost", window("09:00", "09:01")); !errors.Is(err, ErrUnknownSource) {
		t.Errorf("unknown source error = %v, want ErrUnknownSource", err)
	}
}

// badSource has no name and is used to test registry validation.
type badSource struct{}

func (badSource) Name() string { return "" }

func (badSource) Query(context.Context, Query) (*Response, error) {
	return nil, nil
}
