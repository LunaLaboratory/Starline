package model_test

import (
	"encoding/json"
	"testing"

	"github.com/example/otel-clean/internal/otlp/model"
)

func TestParseTraceID(t *testing.T) {
	good := []struct {
		in   string
		want string
	}{
		{"0af7651916cd43dd8448eb211c80319c", "0af7651916cd43dd8448eb211c80319c"},
		{"4BF92F3577B34DA6A3CE929D0E0E4736", "4bf92f3577b34da6a3ce929d0e0e4736"},
		{"0000000000000000000000000000000f", "0000000000000000000000000000000f"},
	}
	for _, tc := range good {
		id, err := model.ParseTraceID(tc.in)
		if err != nil {
			t.Fatalf("ParseTraceID(%q): %v", tc.in, err)
		}
		if id.String() != tc.want {
			t.Errorf("ParseTraceID(%q) = %s, want %s", tc.in, id, tc.want)
		}
	}

	bad := []string{
		"",
		"0af7651916cd43dd8448eb211c80319",   // one character short
		"0af7651916cd43dd8448eb211c80319cc", // one character long
		"zaf7651916cd43dd8448eb211c80319c",  // not hex
		"0af7651916cd43dd8448eb211c80319 ",  // trailing space
	}
	for _, in := range bad {
		if _, err := model.ParseTraceID(in); err == nil {
			t.Errorf("ParseTraceID(%q) must fail", in)
		}
	}
}

func TestParseSpanID(t *testing.T) {
	id, err := model.ParseSpanID("B7AD6B7169203331")
	if err != nil {
		t.Fatalf("ParseSpanID: %v", err)
	}
	if id.String() != "b7ad6b7169203331" {
		t.Errorf("got %s, want b7ad6b7169203331", id)
	}
	for _, in := range []string{"", "b7ad6b716920333", "b7ad6b71692033311", "b7ad6b716920333g"} {
		if _, err := model.ParseSpanID(in); err == nil {
			t.Errorf("ParseSpanID(%q) must fail", in)
		}
	}
}

// The data model defines the all-zero identifier as invalid, even though it
// is what an absent field decodes to.
func TestZeroIdentifiers(t *testing.T) {
	var tid model.TraceID
	if tid.Valid() {
		t.Error("an all-zero trace id must be invalid")
	}
	if !tid.IsZero() {
		t.Error("an all-zero trace id must report IsZero")
	}
	var sid model.SpanID
	if sid.Valid() || !sid.IsZero() {
		t.Error("an all-zero span id must be invalid and zero")
	}
}

func TestIDJSONRoundTrip(t *testing.T) {
	in := `{"traceId":"0AF7651916CD43DD8448EB211C80319C","spanId":"B7AD6B7169203331","name":"x"}`
	var s model.Span
	if err := json.Unmarshal([]byte(in), &s); err != nil {
		t.Fatalf("unmarshal: %v", err)
	}
	if s.TraceID.String() != "0af7651916cd43dd8448eb211c80319c" {
		t.Errorf("traceId: got %s", s.TraceID)
	}
	out, err := json.Marshal(s)
	if err != nil {
		t.Fatalf("marshal: %v", err)
	}
	want := `{"traceId":"0af7651916cd43dd8448eb211c80319c","spanId":"b7ad6b7169203331",` +
		`"name":"x","startTimeUnixNano":"0","endTimeUnixNano":"0"}`
	if string(out) != want {
		t.Errorf("marshal:\n got %s\nwant %s", out, want)
	}
}

// An empty traceId is how OTLP/JSON represents an absent identifier, so it
// must decode to the zero value instead of failing.
func TestEmptyIDDecodesToZero(t *testing.T) {
	var s model.Span
	if err := json.Unmarshal([]byte(`{"traceId":"","spanId":""}`), &s); err != nil {
		t.Fatalf("unmarshal: %v", err)
	}
	if !s.TraceID.IsZero() || !s.SpanID.IsZero() {
		t.Error("an empty hex string must decode to the zero identifier")
	}
	if err := s.Validate(); err == nil {
		t.Error("a span with zero identifiers must not validate")
	}
}

func TestInt64JSONForms(t *testing.T) {
	var n model.Int64
	if err := json.Unmarshal([]byte(`"42"`), &n); err != nil {
		t.Fatalf("string form: %v", err)
	}
	if n != 42 {
		t.Errorf("string form: got %d", n)
	}
	if err := json.Unmarshal([]byte(`43`), &n); err != nil {
		t.Fatalf("number form: %v", err)
	}
	if n != 43 {
		t.Errorf("number form: got %d", n)
	}
	for _, bad := range []string{`"x"`, `""`, `1.5`, `true`, `"9223372036854775808"`} {
		if err := json.Unmarshal([]byte(bad), &n); err == nil {
			t.Errorf("decoding %s must fail", bad)
		}
	}
	out, err := json.Marshal(model.Int64(-7))
	if err != nil {
		t.Fatalf("marshal: %v", err)
	}
	if string(out) != `"-7"` {
		t.Errorf("marshal: got %s, want \"-7\"", out)
	}
}

func TestUint64JSONForms(t *testing.T) {
	var n model.Uint64
	if err := json.Unmarshal([]byte(`"18446744073709551615"`), &n); err != nil {
		t.Fatalf("max uint64: %v", err)
	}
	if n != 18446744073709551615 {
		t.Errorf("max uint64: got %d", n)
	}
	if err := json.Unmarshal([]byte(`18446744073709551615`), &n); err != nil {
		t.Fatalf("max uint64 as a number: %v", err)
	}
	if err := json.Unmarshal([]byte(`"-1"`), &n); err == nil {
		t.Error("a negative value must not decode into Uint64")
	}
	out, err := json.Marshal(model.Uint64(0))
	if err != nil {
		t.Fatalf("marshal: %v", err)
	}
	if string(out) != `"0"` {
		t.Errorf("marshal: got %s, want \"0\"", out)
	}
}

// Every AnyValue variant must survive a JSON trip, including the empty
// variant ({}), and no variant may be confused with another.
func TestAnyValueVariants(t *testing.T) {
	ptr := func(s string) *string { return &s }
	num := func(f float64) *float64 { return &f }
	blob := func(b []byte) *[]byte { return &b }

	cases := []struct {
		name  string
		value model.AnyValue
		json  string
	}{
		{"string", model.AnyValue{StringValue: ptr("GET")}, `{"stringValue":"GET"}`},
		{"bool", model.AnyValue{BoolValue: boolPtr(false)}, `{"boolValue":false}`},
		{"int", model.AnyValue{IntValue: int64Ptr(200)}, `{"intValue":"200"}`},
		{"double", model.AnyValue{DoubleValue: num(1.5)}, `{"doubleValue":1.5}`},
		{"empty", model.AnyValue{}, `{}`},
		{"bytes", model.AnyValue{BytesValue: blob([]byte{0, 1, 2, 255})}, `{"bytesValue":"AAEC/w=="}`},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			out, err := json.Marshal(tc.value)
			if err != nil {
				t.Fatalf("marshal: %v", err)
			}
			if string(out) != tc.json {
				t.Errorf("marshal:\n got %s\nwant %s", out, tc.json)
			}
		})
	}

	// Nested values.
	nested := model.AnyValue{ArrayValue: &model.ArrayValue{Values: []*model.AnyValue{
		{StringValue: ptr("a")},
		{IntValue: int64Ptr(1)},
	}}}
	out, err := json.Marshal(nested)
	if err != nil {
		t.Fatalf("marshal array: %v", err)
	}
	want := `{"arrayValue":{"values":[{"stringValue":"a"},{"intValue":"1"}]}}`
	if string(out) != want {
		t.Errorf("marshal array:\n got %s\nwant %s", out, want)
	}
	var back model.AnyValue
	if err := json.Unmarshal(out, &back); err != nil {
		t.Fatalf("unmarshal array: %v", err)
	}
	if back.Kind() != model.AnyValueArray || len(back.ArrayValue.Values) != 2 {
		t.Errorf("array did not survive: %+v", back)
	}
	if got := back.ArrayValue.Values[1].String(); got != "1" {
		t.Errorf("nested int renders as %q", got)
	}
}

func TestAnyValueRejectsTwoVariants(t *testing.T) {
	v := model.AnyValue{
		StringValue: strPtr("a"),
		IntValue:    int64Ptr(1),
	}
	if err := v.Validate(); err == nil {
		t.Error("two variants must be rejected")
	}
	empty := model.AnyValue{}
	if err := empty.Validate(); err != nil {
		t.Errorf("the empty value must be valid: %v", err)
	}
	if empty.Kind() != model.AnyValueEmpty {
		t.Errorf("the empty value must have the empty kind, got %s", empty.Kind())
	}
}

func TestMetricRejectsTwoDataKinds(t *testing.T) {
	d := 1.0
	one := d
	m := model.Metric{Name: "m", Gauge: &model.Gauge{}, Sum: &model.Sum{}}
	if err := m.Validate(); err == nil {
		t.Error("a metric with two data kinds must be rejected")
	}
	_ = one
	g := model.Metric{Name: "m", Gauge: &model.Gauge{DataPoints: []*model.NumberDataPoint{
		{Time: 1, AsDouble: &one},
	}}}
	if err := g.Validate(); err != nil {
		t.Errorf("gauge with one double point: %v", err)
	}
	bad := model.Metric{Name: "m", Gauge: &model.Gauge{DataPoints: []*model.NumberDataPoint{
		{Time: 1},
	}}}
	if err := bad.Validate(); err == nil {
		t.Error("a data point without a value must be rejected")
	}
}

func TestHistogramValidation(t *testing.T) {
	f := func(v float64) *float64 { return &v }
	good := model.Metric{Name: "h", Histogram: &model.Histogram{DataPoints: []*model.HistogramDataPoint{{
		Time: 7, Count: 3, BucketCounts: []model.Uint64{1, 1, 1},
		ExplicitBounds: []float64{1, 2}, Sum: f(4), Min: f(1), Max: f(2.5),
	}}}}
	if err := good.Validate(); err != nil {
		t.Errorf("a consistent histogram: %v", err)
	}
	unbalanced := model.Metric{Name: "h", Histogram: &model.Histogram{DataPoints: []*model.HistogramDataPoint{{
		Time: 7, Count: 3, BucketCounts: []model.Uint64{1, 1},
		ExplicitBounds: []float64{1, 2},
	}}}}
	if err := unbalanced.Validate(); err == nil {
		t.Error("bucket_counts must have exactly one more entry than explicit_bounds")
	}
	notIncreasing := model.Metric{Name: "h", Histogram: &model.Histogram{DataPoints: []*model.HistogramDataPoint{{
		Time: 7, Count: 2, BucketCounts: []model.Uint64{1, 0, 1},
		ExplicitBounds: []float64{2, 2},
	}}}}
	if err := notIncreasing.Validate(); err == nil {
		t.Error("explicit_bounds must be strictly increasing")
	}
	// A histogram without buckets is valid when both lists are omitted.
	summaryOnly := model.Metric{Name: "h", Histogram: &model.Histogram{DataPoints: []*model.HistogramDataPoint{{
		Time: 7, Count: 2, Sum: f(3),
	}}}}
	if err := summaryOnly.Validate(); err != nil {
		t.Errorf("a summary-only histogram: %v", err)
	}
	// ... but not when only one of them is.
	mismatch := model.Metric{Name: "h", Histogram: &model.Histogram{DataPoints: []*model.HistogramDataPoint{{
		Time: 7, Count: 2, ExplicitBounds: []float64{1},
	}}}}
	if err := mismatch.Validate(); err == nil {
		t.Error("explicit_bounds without bucket_counts must be rejected")
	}
}

func TestDuplicateAttributeKeys(t *testing.T) {
	span := model.Span{
		TraceID: traceID(),
		SpanID:  spanID(),
		Name:    "dup",
		Attributes: []*model.KeyValue{
			{Key: "k", Value: &model.AnyValue{IntValue: int64Ptr(1)}},
			{Key: "k", Value: &model.AnyValue{IntValue: int64Ptr(2)}},
		},
	}
	if err := span.Validate(); err == nil {
		t.Error("a duplicate attribute key must be reported")
	}
}

func TestSpanValidation(t *testing.T) {
	if err := (&model.Span{}).Validate(); err == nil {
		t.Error("a span without identifiers must be rejected")
	}
	backwards := model.Span{
		TraceID: traceID(), SpanID: spanID(), Name: "t", StartTime: 10, EndTime: 5,
	}
	if err := backwards.Validate(); err == nil {
		t.Error("a span that ends before it starts must be rejected")
	}
	ok := model.Span{TraceID: traceID(), SpanID: spanID(), Name: "t", StartTime: 5, EndTime: 10}
	if err := ok.Validate(); err != nil {
		t.Errorf("a well formed span: %v", err)
	}
}

func TestLogRecordValidation(t *testing.T) {
	tid := traceID()
	sid := spanID()
	missing := model.LogRecord{SpanID: &sid}
	if err := missing.Validate(); err == nil {
		t.Error("a span id without a trace id must be reported")
	}
	orphan := model.LogRecord{TraceID: &tid}
	if err := orphan.Validate(); err != nil {
		t.Errorf("a log record with no span id is fine: %v", err)
	}
}

func TestSignalNames(t *testing.T) {
	for sig, want := range map[model.Signal]string{
		model.SignalTraces:  "traces",
		model.SignalMetrics: "metrics",
		model.SignalLogs:    "logs",
	} {
		if got := sig.String(); got != want {
			t.Errorf("signal %d: got %q, want %q", sig, got, want)
		}
	}
}

func TestEnumNames(t *testing.T) {
	if got := model.SpanKindServer.String(); got != "SPAN_KIND_SERVER" {
		t.Errorf("SpanKind: got %q", got)
	}
	if got := model.StatusCodeError.String(); got != "STATUS_CODE_ERROR" {
		t.Errorf("StatusCode: got %q", got)
	}
	if got := model.AggregationTemporalityDelta.String(); got != "AGGREGATION_TEMPORALITY_DELTA" {
		t.Errorf("AggregationTemporality: got %q", got)
	}
	if got := model.SeverityNumberInfo.String(); got != "SEVERITY_NUMBER_INFO" {
		t.Errorf("SeverityNumber: got %q", got)
	}
	// Unknown enum values must keep their number, which is how proto3 open
	// enums behave, and must not panic.
	if got := model.SpanKind(99).String(); got != "SPAN_KIND_UNSPECIFIED" {
		t.Errorf("unknown SpanKind: got %q", got)
	}
}

func boolPtr(b bool) *bool          { return &b }
func int64Ptr(v int64) *model.Int64 { n := model.Int64(v); return &n }
func strPtr(s string) *string       { return &s }

func traceID() model.TraceID {
	id, err := model.ParseTraceID("0af7651916cd43dd8448eb211c80319c")
	if err != nil {
		panic(err)
	}
	return id
}

func spanID() model.SpanID {
	id, err := model.ParseSpanID("b7ad6b7169203331")
	if err != nil {
		panic(err)
	}
	return id
}
