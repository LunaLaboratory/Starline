// Package otlpjson implements the OTLP/JSON codec used by otel-clean.
//
// OTLP/JSON is the JSON Protobuf encoding of OTLP defined by the OpenTelemetry
// specification section "JSON Protobuf Encoding". Compared with the generic
// proto3 JSON mapping it deviates in four ways, all of which this codec
// implements:
//
//  1. traceId and spanId byte fields are case-insensitive hex strings instead
//     of base64 (model.TraceID, model.SpanID).
//  2. Enum values are integers; enum name strings are not accepted on decode.
//  3. Unknown message fields are ignored, exactly as a binary unmarshaler
//     does when it meets a new field (see "Unknown fields" below).
//  4. Object keys are the lowerCamelCase form of the protobuf field name.
//
// Additionally, 64-bit integers are written as decimal strings and read from
// either a string or a number (model.Uint64, model.Int64).
//
// The JSON mapping is described by the specification only; nothing here was
// derived from upstream code.
//
// # Unknown fields
//
// The specification requires OTLP/JSON receivers to ignore message fields
// with unknown names, so decoding never fails on an extra field. This is the
// behavior of Decode and its friends. The deliberate consequence is that a
// payload using a field this project does not model (for example a metric
// with exponentialHistogram or summary data) loses that field silently; see
// SPEC.md for the list of such fields and the rationale.
package otlpjson

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"strings"

	"github.com/example/otel-clean/internal/otlp/model"
)

// Top level keys that identify an OTLP/JSON payload. Trace and metric data
// share their message shape with the collector Export requests, so a request
// body and a stored payload decode identically.
const (
	keyResourceSpans   = "resourceSpans"
	keyResourceMetrics = "resourceMetrics"
	keyResourceLogs    = "resourceLogs"
)

// UnknownFieldBehavior documents the policy; see the package comment.
const UnknownFieldBehavior = "ignore"

// DecodeTraces decodes an OTLP/JSON trace payload into the generic model.
func DecodeTraces(data []byte) (*model.TracesData, error) {
	var out model.TracesData
	if err := Decode(data, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

// DecodeMetrics decodes an OTLP/JSON metric payload.
func DecodeMetrics(data []byte) (*model.MetricsData, error) {
	var out model.MetricsData
	if err := Decode(data, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

// DecodeLogs decodes an OTLP/JSON log payload.
func DecodeLogs(data []byte) (*model.LogsData, error) {
	var out model.LogsData
	if err := Decode(data, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

// Decode decodes data into out using the OTLP/JSON rules. Unknown fields are
// ignored; a duplicate field is resolved by taking the last occurrence, as in
// the proto3 JSON mapping.
func Decode(data []byte, out any) error {
	if len(bytes.TrimSpace(data)) == 0 {
		return fmt.Errorf("otlpjson: empty payload")
	}
	if err := json.Unmarshal(data, out); err != nil {
		return fmt.Errorf("otlpjson: %w", err)
	}
	return nil
}

// SignalOf reports which signal a payload carries by looking at its top level
// key. A payload with no recognized key, or with two of them, is an error:
// the caller must choose an envelope before decoding.
func SignalOf(data []byte) (model.Signal, error) {
	var top map[string]json.RawMessage
	if err := json.Unmarshal(data, &top); err != nil {
		return model.SignalUnspecified, fmt.Errorf("otlpjson: payload is not a JSON object: %w", err)
	}
	sig := model.SignalUnspecified
	for key, s := range map[string]model.Signal{
		keyResourceSpans:   model.SignalTraces,
		keyResourceMetrics: model.SignalMetrics,
		keyResourceLogs:    model.SignalLogs,
	} {
		if _, ok := top[key]; ok {
			if sig != model.SignalUnspecified {
				return model.SignalUnspecified, fmt.Errorf(
					"otlpjson: payload carries more than one signal envelope")
			}
			sig = s
		}
	}
	if sig == model.SignalUnspecified {
		return model.SignalUnspecified, fmt.Errorf(
			"otlpjson: payload has no %s, %s or %s envelope",
			keyResourceSpans, keyResourceMetrics, keyResourceLogs)
	}
	return sig, nil
}

// WriteOptions controls the output form.
type WriteOptions struct {
	// Indent, when non-empty, pretty prints with that unit.
	Indent string
	// Prefix is written before every line of pretty printed output.
	Prefix string
}

// Write encodes v as one OTLP/JSON document. HTML characters are not escaped,
// because OTLP payloads routinely contain URLs with & and <.
func (o WriteOptions) Write(w io.Writer, v any) error {
	enc := json.NewEncoder(w)
	enc.SetEscapeHTML(false)
	if o.Indent != "" {
		enc.SetIndent(o.Prefix, o.Indent)
	}
	if err := enc.Encode(v); err != nil {
		return fmt.Errorf("otlpjson: %w", err)
	}
	return nil
}

// Write encodes v as one OTLP/JSON document with the default options.
func Write(w io.Writer, v any) error { return WriteOptions{}.Write(w, v) }

// Marshal encodes v as one OTLP/JSON document.
func Marshal(v any) ([]byte, error) {
	var buf bytes.Buffer
	if err := Write(&buf, v); err != nil {
		return nil, err
	}
	return bytes.TrimRight(buf.Bytes(), "\n"), nil
}

// MarshalIndent encodes v as one pretty printed OTLP/JSON document.
func MarshalIndent(v any, prefix, indent string) ([]byte, error) {
	var buf bytes.Buffer
	opts := WriteOptions{Indent: indent, Prefix: prefix}
	if err := opts.Write(&buf, v); err != nil {
		return nil, err
	}
	return bytes.TrimRight(buf.Bytes(), "\n"), nil
}

// WriteRecords writes the records a pipeline exported. Traces, metrics and
// logs are grouped into separate envelopes and written in that order, so a
// single signal produces exactly one JSON document. Passing records of
// several signals produces several documents, which is why the function
// reports how many it wrote.
//
// A record is decoded from the generic representation it carries: *
// model.TracesData or *model.ResourceSpans for traces, *model.MetricsData
// or *model.ResourceMetrics for metrics, *model.LogsData or
// *model.ResourceLogs for logs.
func (o WriteOptions) WriteRecords(w io.Writer, records []any) (int, error) {
	groups := make(map[model.Signal][]any)
	for _, r := range records {
		sig := signalOfRecord(r)
		if sig == model.SignalUnspecified {
			return 0, fmt.Errorf("otlpjson: record of type %T is not an OTLP record", r)
		}
		groups[sig] = append(groups[sig], r)
	}
	written := 0
	for _, sig := range []model.Signal{model.SignalTraces, model.SignalMetrics, model.SignalLogs} {
		recs := groups[sig]
		if len(recs) == 0 {
			continue
		}
		var out any
		switch sig {
		case model.SignalTraces:
			out = TracesFromRecords(recs)
		case model.SignalMetrics:
			out = MetricsFromRecords(recs)
		case model.SignalLogs:
			out = LogsFromRecords(recs)
		}
		if err := o.Write(w, out); err != nil {
			return written, err
		}
		written++
	}
	return written, nil
}

func signalOfRecord(r any) model.Signal {
	switch v := r.(type) {
	case *model.TracesData:
		return v.Signal()
	case *model.ResourceSpans:
		return v.Signal()
	case *model.MetricsData:
		return v.Signal()
	case *model.ResourceMetrics:
		return v.Signal()
	case *model.LogsData:
		return v.Signal()
	case *model.ResourceLogs:
		return v.Signal()
	default:
		return model.SignalUnspecified
	}
}

// TracesFromRecords rebuilds a TracesData envelope from records. Records that
// are themselves TracesData are flattened, so the result of a pipeline that
// received whole envelopes can be forwarded on.
func TracesFromRecords(records []any) *model.TracesData {
	out := &model.TracesData{}
	for _, r := range records {
		switch v := r.(type) {
		case *model.TracesData:
			out.ResourceSpans = append(out.ResourceSpans, v.ResourceSpans...)
		case *model.ResourceSpans:
			out.ResourceSpans = append(out.ResourceSpans, v)
		}
	}
	return out
}

// MetricsFromRecords rebuilds a MetricsData envelope from records.
func MetricsFromRecords(records []any) *model.MetricsData {
	out := &model.MetricsData{}
	for _, r := range records {
		switch v := r.(type) {
		case *model.MetricsData:
			out.ResourceMetrics = append(out.ResourceMetrics, v.ResourceMetrics...)
		case *model.ResourceMetrics:
			out.ResourceMetrics = append(out.ResourceMetrics, v)
		}
	}
	return out
}

// LogsFromRecords rebuilds a LogsData envelope from records.
func LogsFromRecords(records []any) *model.LogsData {
	out := &model.LogsData{}
	for _, r := range records {
		switch v := r.(type) {
		case *model.LogsData:
			out.ResourceLogs = append(out.ResourceLogs, v.ResourceLogs...)
		case *model.ResourceLogs:
			out.ResourceLogs = append(out.ResourceLogs, v)
		}
	}
	return out
}

// Pretty reports whether an envelope carries any telemetry. Following the
// OTLP recommendation, senders should not create empty envelopes and
// receivers may drop them.
func IsEmptyEnvelope(v any) bool {
	switch t := v.(type) {
	case *model.TracesData:
		return len(t.ResourceSpans) == 0
	case *model.MetricsData:
		return len(t.ResourceMetrics) == 0
	case *model.LogsData:
		return len(t.ResourceLogs) == 0
	default:
		return false
	}
}

// EnvelopeKeys lists the recognized top level keys, used by SignalOf.
func EnvelopeKeys() []string {
	return []string{keyResourceSpans, keyResourceMetrics, keyResourceLogs}
}

// String renders a signal name for text output.
func SignalName(s model.Signal) string { return strings.ToLower(s.String()) }
