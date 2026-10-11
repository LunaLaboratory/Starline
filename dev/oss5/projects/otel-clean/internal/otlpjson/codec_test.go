package otlpjson_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/example/otel-clean/internal/otlp/model"
	"github.com/example/otel-clean/internal/otlpjson"
)

// testdataPath resolves a fixture from the project testdata directory.
func testdataPath(name string) string {
	return filepath.Join("..", "..", "testdata", name)
}

func readTestdata(t *testing.T, name string) []byte {
	t.Helper()
	b, err := os.ReadFile(testdataPath(name))
	if err != nil {
		t.Fatalf("read testdata/%s: %v", name, err)
	}
	return b
}

// The fixtures in testdata/ are hand written in exactly the shape the OTLP
// JSON examples use, so a decode/encode/decode round trip must be lossless:
// the JSON produced from the second decode must be identical to the JSON
// produced from the first.
func TestTracesRoundTrip(t *testing.T) {
	in := readTestdata(t, "traces.json")
	first, err := otlpjson.DecodeTraces(in)
	if err != nil {
		t.Fatalf("decode: %v", err)
	}
	if err := first.Validate(); err != nil {
		t.Fatalf("validate: %v", err)
	}
	assertRoundTrip(t, in, otlpjson.DecodeTraces, "traces")

	// The fixture must actually have filled the model in.
	if len(first.ResourceSpans) != 2 {
		t.Fatalf("resource spans: got %d, want 2", len(first.ResourceSpans))
	}
	span := first.ResourceSpans[0].ScopeSpans[0].Spans[0]
	if got, want := span.TraceID.String(), "4bf92f3577b34da6a3ce929d0e0e4736"; got != want {
		t.Errorf("traceId: got %s, want %s", got, want)
	}
	if span.Kind != model.SpanKindServer {
		t.Errorf("kind: got %s, want %s", span.Kind, model.SpanKindServer)
	}
	if len(span.Events) != 2 || len(span.Links) != 2 {
		t.Errorf("events=%d links=%d, want 2 of each", len(span.Events), len(span.Links))
	}
	link := span.Links[1]
	if link.TraceID == nil {
		t.Fatal("the second link must carry a trace id")
	}
	if want := "5b8efff798038103d269b633813fc60c"; link.TraceID.String() != want {
		t.Errorf("link traceId: got %s, want %s", link.TraceID, want)
	}
	if link.Flags != 257 {
		t.Errorf("link flags: got %d, want 257", link.Flags)
	}
	if last := span.Links[0]; last.TraceID == nil || !last.TraceID.IsZero() {
		t.Errorf("an all-zero link identifier must decode to the zero id, got %v", last.TraceID)
	}
	// A parent span id is optional, so it must stay absent when it is absent.
	if first.ResourceSpans[1].ScopeSpans[0].Spans[0].ParentSpanID != nil {
		t.Error("a span without parentSpanId must decode to a nil pointer")
	}
	// Every value variant must survive the trip.
	kinds := map[model.AnyValueKind]bool{}
	for _, attr := range first.ResourceSpans[0].Resource.Attributes {
		kinds[attr.Value.Kind()] = true
	}
	for _, want := range []model.AnyValueKind{
		model.AnyValueString, model.AnyValueBool, model.AnyValueInt,
		model.AnyValueDouble, model.AnyValueArray, model.AnyValueKVList,
		model.AnyValueBytes,
	} {
		if !kinds[want] {
			t.Errorf("resource attributes are missing the %s variant", want)
		}
	}
}

func TestMetricsRoundTrip(t *testing.T) {
	in := readTestdata(t, "metrics.json")
	first, err := otlpjson.DecodeMetrics(in)
	if err != nil {
		t.Fatalf("decode: %v", err)
	}
	if err := first.Validate(); err != nil {
		t.Fatalf("validate: %v", err)
	}
	assertRoundTrip(t, in, otlpjson.DecodeMetrics, "metrics")

	metrics := first.ResourceMetrics[0].ScopeMetrics[0].Metrics
	if len(metrics) != 3 {
		t.Fatalf("metrics: got %d, want 3", len(metrics))
	}
	if metrics[0].Gauge == nil || len(metrics[0].Gauge.DataPoints) != 2 {
		t.Fatalf("gauge data points: got %+v", metrics[0].Gauge)
	}
	if metrics[0].Gauge.DataPoints[0].AsDouble == nil ||
		*metrics[0].Gauge.DataPoints[0].AsDouble != 12.5 {
		t.Errorf("asDouble: got %v", metrics[0].Gauge.DataPoints[0].AsDouble)
	}
	if metrics[0].Gauge.DataPoints[1].AsInt == nil || *metrics[0].Gauge.DataPoints[1].AsInt != 3 {
		t.Errorf("asInt: got %v", metrics[0].Gauge.DataPoints[1].AsInt)
	}
	if metrics[1].Sum == nil || metrics[1].Sum.AggregationTemporality != model.AggregationTemporalityCumulative ||
		!metrics[1].Sum.IsMonotonic {
		t.Errorf("sum: got %+v", metrics[1].Sum)
	}
	hist := metrics[2].Histogram
	if hist == nil || len(hist.DataPoints) != 1 {
		t.Fatalf("histogram: got %+v", hist)
	}
	dp := hist.DataPoints[0]
	if dp.Count != 7 {
		t.Errorf("count: got %d, want 7", dp.Count)
	}
	if len(dp.BucketCounts) != 4 || uint64(dp.BucketCounts[0]) != 1 || uint64(dp.BucketCounts[3]) != 1 {
		t.Errorf("bucketCounts: got %v", dp.BucketCounts)
	}
	if len(dp.ExplicitBounds) != 3 || dp.ExplicitBounds[1] != 5 {
		t.Errorf("explicitBounds: got %v", dp.ExplicitBounds)
	}
	if dp.Sum == nil || *dp.Sum != 43.75 || dp.Min == nil || *dp.Min != 0.4 || dp.Max == nil || *dp.Max != 21.75 {
		t.Errorf("optional histogram values: sum=%v min=%v max=%v", dp.Sum, dp.Min, dp.Max)
	}
}

func TestLogsRoundTrip(t *testing.T) {
	in := readTestdata(t, "logs.json")
	first, err := otlpjson.DecodeLogs(in)
	if err != nil {
		t.Fatalf("decode: %v", err)
	}
	if err := first.Validate(); err != nil {
		t.Fatalf("validate: %v", err)
	}
	assertRoundTrip(t, in, otlpjson.DecodeLogs, "logs")

	records := first.ResourceLogs[0].ScopeLogs[0].LogRecords
	if len(records) != 3 {
		t.Fatalf("log records: got %d, want 3", len(records))
	}
	if records[0].SeverityNumber != model.SeverityNumberInfo ||
		records[0].SeverityText != "INFO" {
		t.Errorf("first record severity: got %d (%s) / %q",
			records[0].SeverityNumber, records[0].SeverityNumber, records[0].SeverityText)
	}
	if records[0].Body == nil || records[0].Body.Kind() != model.AnyValueString {
		t.Errorf("first record body: got %+v", records[0].Body)
	}
	if records[1].Body.Kind() != model.AnyValueKVList {
		t.Errorf("second record body: got %+v", records[1].Body)
	}
	if records[2].Body.Kind() != model.AnyValueArray {
		t.Errorf("third record body: got %+v", records[2].Body)
	}
	if records[1].TraceID == nil || records[1].SpanID == nil {
		t.Fatal("the second record must carry trace and span ids")
	}
	if records[1].EventName != "payment.declined" {
		t.Errorf("eventName: got %q", records[1].EventName)
	}
	if uint64(records[2].Time) != 0 || uint64(records[2].ObservedTime) == 0 {
		t.Errorf("unknown timestamps: time=%d observed=%d",
			records[2].Time, records[2].ObservedTime)
	}
}

// assertRoundTrip decodes, encodes and decodes again, and requires the two
// encoded forms to be byte identical. Re-encoding the structs (rather than
// comparing them with reflect.DeepEqual) is what makes the check meaningful:
// an omitted empty repeated field and a nil one encode the same, while any
// actual loss shows up as different JSON.
func assertRoundTrip[T any](t *testing.T, in []byte,
	dec func([]byte) (*T, error), what string) *T {
	t.Helper()
	first, err := dec(in)
	if err != nil {
		t.Fatalf("decode %s: %v", what, err)
	}
	out, err := otlpjson.Marshal(first)
	if err != nil {
		t.Fatalf("marshal %s: %v", what, err)
	}
	second, err := dec(out)
	if err != nil {
		t.Fatalf("re-decode %s: %v (json: %s)", what, err, out)
	}
	out2, err := otlpjson.Marshal(second)
	if err != nil {
		t.Fatalf("re-marshal %s: %v", what, err)
	}
	if string(out) != string(out2) {
		t.Errorf("%s round trip lost data:\nfirst:  %s\nsecond: %s", what, out, out2)
	}
	return first
}

// A trace payload must also decode when 64-bit fields arrive as JSON numbers
// instead of decimal strings: the proto3 JSON mapping allows both forms.
func TestNumbersAcceptBothForms(t *testing.T) {
	in := `{"resourceSpans":[{"scopeSpans":[{"spans":[{
		"traceId":"0af7651916cd43dd8448eb211c80319c",
		"spanId":"b7ad6b7169203331",
		"name":"n",
		"kind":1,
		"startTimeUnixNano":1544712660000000000,
		"endTimeUnixNano":"1544712661000000000"
	}]}]}]}`
	td, err := otlpjson.DecodeTraces([]byte(in))
	if err != nil {
		t.Fatalf("decode: %v", err)
	}
	span := td.ResourceSpans[0].ScopeSpans[0].Spans[0]
	if uint64(span.StartTime) != 1544712660000000000 {
		t.Errorf("startTimeUnixNano as a number: got %d", span.StartTime)
	}
	if uint64(span.EndTime) != 1544712661000000000 {
		t.Errorf("endTimeUnixNano as a string: got %d", span.EndTime)
	}
	out, err := otlpjson.Marshal(td)
	if err != nil {
		t.Fatalf("marshal: %v", err)
	}
	if !strings.Contains(string(out), `"startTimeUnixNano":"1544712660000000000"`) {
		t.Errorf("64-bit integer was not written as a decimal string: %s", out)
	}
	if !strings.Contains(string(out), `"traceId":"0af7651916cd43dd8448eb211c80319c"`) {
		t.Errorf("trace id was not written as hex: %s", out)
	}
}

// Enum values are integers in OTLP/JSON; the enum name strings that the
// generic proto3 JSON mapping also allows must not be accepted here.
func TestEnumValuesAreIntegers(t *testing.T) {
	for _, tc := range []struct {
		name string
		json string
		want model.SpanKind
	}{
		{"server", `{"kind":2}`, model.SpanKindServer},
		{"client", `{"kind":3}`, model.SpanKindClient},
		{"zero", `{}`, model.SpanKindUnspecified},
	} {
		t.Run(tc.name, func(t *testing.T) {
			var s model.Span
			if err := otlpjson.Decode([]byte(tc.json), &s); err != nil {
				t.Fatalf("decode: %v", err)
			}
			if s.Kind != tc.want {
				t.Errorf("kind: got %d (%s), want %d (%s)",
					s.Kind, s.Kind, tc.want, tc.want)
			}
		})
	}

	var bad model.Span
	err := otlpjson.Decode([]byte(`{"kind":"SPAN_KIND_SERVER"}`), &bad)
	if err == nil {
		t.Fatal("decoding an enum name string must fail")
	}
}

// Unknown fields must be ignored, as the OTLP specification requires of
// receivers. A payload with a field this project does not model (here an
// exponential histogram) therefore decodes without it.
func TestUnknownFieldsIgnored(t *testing.T) {
	in := `{"resourceMetrics":[{"scopeMetrics":[{"metrics":[{
		"name":"m","unknownField":42,
		"exponentialHistogram":{"dataPoints":[{"timeUnixNano":"1","count":"1"}]}
	}]}]}]}`
	md, err := otlpjson.DecodeMetrics([]byte(in))
	if err != nil {
		t.Fatalf("decode: %v", err)
	}
	m := md.ResourceMetrics[0].ScopeMetrics[0].Metrics[0]
	if m.Name != "m" {
		t.Errorf("name: got %q", m.Name)
	}
	if m.Gauge != nil || m.Sum != nil || m.Histogram != nil {
		t.Errorf("a metric with only exponentialHistogram data must decode with no data kind: %+v", m)
	}
}

// The traceparent field exists in OTLP/JSON too, and its hex is
// case-insensitive there, unlike the HTTP header.
func TestTraceIDHexIsCaseInsensitive(t *testing.T) {
	in := `{"resourceSpans":[{"scopeSpans":[{"spans":[{
		"traceId":"4BF92F3577B34DA6A3CE929D0E0E4736",
		"spanId":"00F067AA0BA902B7",
		"name":"upper","kind":1,"startTimeUnixNano":"1","endTimeUnixNano":"2"
	}]}]}]}`
	td, err := otlpjson.DecodeTraces([]byte(in))
	if err != nil {
		t.Fatalf("decode: %v", err)
	}
	span := td.ResourceSpans[0].ScopeSpans[0].Spans[0]
	if got, want := span.TraceID.String(), "4bf92f3577b34da6a3ce929d0e0e4736"; got != want {
		t.Errorf("traceId: got %s, want %s", got, want)
	}
	if got, want := span.SpanID.String(), "00f067aa0ba902b7"; got != want {
		t.Errorf("spanId: got %s, want %s", got, want)
	}
}

func TestMalformedIdentifiers(t *testing.T) {
	cases := map[string]string{
		"too short":    `{"traceId":"abc"}`,
		"too long":     `{"traceId":"0000000000000000000000000000000000"}`,
		"not hex":      `{"traceId":"0000000000000000000000000000000z"}`,
		"not a string": `{"traceId":123}`,
		"span short":   `{"spanId":"00f067"}`,
		"span not hex": `{"spanId":"00f067aa0ba902bz"}`,
	}
	for name, span := range cases {
		t.Run(name, func(t *testing.T) {
			in := `{"resourceSpans":[{"scopeSpans":[{"spans":[` + span + `]}]}]}`
			var td model.TracesData
			if err := otlpjson.Decode([]byte(in), &td); err == nil {
				t.Fatalf("decoding %s must fail", span)
			}
		})
	}
}

func TestSignalOf(t *testing.T) {
	cases := []struct {
		name    string
		json    string
		signal  model.Signal
		wantErr bool
	}{
		{"traces", `{"resourceSpans":[]}`, model.SignalTraces, false},
		{"metrics", `{"resourceMetrics":[]}`, model.SignalMetrics, false},
		{"logs", `{"resourceLogs":[]}`, model.SignalLogs, false},
		{"traces with data", readTestdataName(t, "traces.json"), model.SignalTraces, false},
		{"metrics with data", readTestdataName(t, "metrics.json"), model.SignalMetrics, false},
		{"logs with data", readTestdataName(t, "logs.json"), model.SignalLogs, false},
		{"empty object", `{}`, model.SignalUnspecified, true},
		{"wrong key", `{"resourceProfiles":[]}`, model.SignalUnspecified, true},
		{"two envelopes", `{"resourceSpans":[],"resourceLogs":[]}`, model.SignalUnspecified, true},
		{"not json", `<html>`, model.SignalUnspecified, true},
		{"empty", ``, model.SignalUnspecified, true},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			got, err := otlpjson.SignalOf([]byte(tc.json))
			if tc.wantErr {
				if err == nil {
					t.Fatalf("expected an error, got signal %s", got)
				}
				return
			}
			if err != nil {
				t.Fatalf("unexpected error: %v", err)
			}
			if got != tc.signal {
				t.Errorf("signal: got %s, want %s", got, tc.signal)
			}
		})
	}
}

func readTestdataName(t *testing.T, name string) string {
	t.Helper()
	return string(readTestdata(t, name))
}

func TestSignalRecorded(t *testing.T) {
	if (&model.TracesData{}).Signal() != model.SignalTraces {
		t.Error("TracesData must report the traces signal")
	}
	if (&model.MetricsData{}).Signal() != model.SignalMetrics {
		t.Error("MetricsData must report the metrics signal")
	}
	if (&model.LogsData{}).Signal() != model.SignalLogs {
		t.Error("LogsData must report the logs signal")
	}
	if (&model.ResourceSpans{}).Signal() != model.SignalTraces {
		t.Error("ResourceSpans must report the traces signal")
	}
	if (&model.LogsData{}).Signal().String() != "logs" {
		t.Errorf("signal name: got %s", (&model.LogsData{}).Signal())
	}
}

func TestMarshalDoesNotEscapeHTML(t *testing.T) {
	in := `{"resourceSpans":[{"resource":{"attributes":[{"key":"u","value":{"stringValue":"/a?b=1&c=<d>"}}]}}]}`
	td, err := otlpjson.DecodeTraces([]byte(in))
	if err != nil {
		t.Fatalf("decode: %v", err)
	}
	out, err := otlpjson.Marshal(td)
	if err != nil {
		t.Fatalf("marshal: %v", err)
	}
	if !strings.Contains(string(out), `&c=<d>`) {
		t.Errorf("HTML characters were escaped: %s", out)
	}
}

func TestEmptyEnvelope(t *testing.T) {
	for _, in := range []string{
		`{"resourceSpans":[]}`,
		`{}`,
		`{"resourceSpans":null}`,
	} {
		td, err := otlpjson.DecodeTraces([]byte(in))
		if err != nil {
			t.Fatalf("decode %s: %v", in, err)
		}
		if len(td.ResourceSpans) != 0 {
			t.Errorf("%s decoded to %d resource spans", in, len(td.ResourceSpans))
		}
		if err := td.Validate(); err != nil {
			t.Errorf("%s failed validation: %v", in, err)
		}
		if !otlpjson.IsEmptyEnvelope(td) {
			t.Errorf("%s should be an empty envelope", in)
		}
	}
}

func TestEmptyPayloadIsAnError(t *testing.T) {
	for _, in := range []string{``, `   `, "\n"} {
		var td model.TracesData
		if err := otlpjson.Decode([]byte(in), &td); err == nil {
			t.Errorf("decoding %q must fail", in)
		}
	}
}
