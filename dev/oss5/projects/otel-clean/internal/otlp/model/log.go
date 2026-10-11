package model

import "fmt"

// SeverityNumber is the numeric severity of a log record.
type SeverityNumber int32

// SeverityNumber values (OTLP SeverityNumber).
const (
	SeverityNumberUnspecified SeverityNumber = 0
	SeverityNumberTrace       SeverityNumber = 1
	SeverityNumberTrace2      SeverityNumber = 2
	SeverityNumberTrace3      SeverityNumber = 3
	SeverityNumberTrace4      SeverityNumber = 4
	SeverityNumberDebug       SeverityNumber = 5
	SeverityNumberDebug2      SeverityNumber = 6
	SeverityNumberDebug3      SeverityNumber = 7
	SeverityNumberDebug4      SeverityNumber = 8
	SeverityNumberInfo        SeverityNumber = 9
	SeverityNumberInfo2       SeverityNumber = 10
	SeverityNumberInfo3       SeverityNumber = 11
	SeverityNumberInfo4       SeverityNumber = 12
	SeverityNumberWarn        SeverityNumber = 13
	SeverityNumberWarn2       SeverityNumber = 14
	SeverityNumberWarn3       SeverityNumber = 15
	SeverityNumberWarn4       SeverityNumber = 16
	SeverityNumberError       SeverityNumber = 17
	SeverityNumberError2      SeverityNumber = 18
	SeverityNumberError3      SeverityNumber = 19
	SeverityNumberError4      SeverityNumber = 20
	SeverityNumberFatal       SeverityNumber = 21
	SeverityNumberFatal2      SeverityNumber = 22
	SeverityNumberFatal3      SeverityNumber = 23
	SeverityNumberFatal4      SeverityNumber = 24
)

// String returns the OTLP enum name.
func (s SeverityNumber) String() string {
	switch s {
	case SeverityNumberTrace, SeverityNumberTrace2, SeverityNumberTrace3, SeverityNumberTrace4:
		return "SEVERITY_NUMBER_TRACE"
	case SeverityNumberDebug, SeverityNumberDebug2, SeverityNumberDebug3, SeverityNumberDebug4:
		return "SEVERITY_NUMBER_DEBUG"
	case SeverityNumberInfo, SeverityNumberInfo2, SeverityNumberInfo3, SeverityNumberInfo4:
		return "SEVERITY_NUMBER_INFO"
	case SeverityNumberWarn, SeverityNumberWarn2, SeverityNumberWarn3, SeverityNumberWarn4:
		return "SEVERITY_NUMBER_WARN"
	case SeverityNumberError, SeverityNumberError2, SeverityNumberError3, SeverityNumberError4:
		return "SEVERITY_NUMBER_ERROR"
	case SeverityNumberFatal, SeverityNumberFatal2, SeverityNumberFatal3, SeverityNumberFatal4:
		return "SEVERITY_NUMBER_FATAL"
	default:
		return "SEVERITY_NUMBER_UNSPECIFIED"
	}
}

// Log record flag masks (OTLP LogRecordFlags).
const (
	LogRecordFlagsTraceFlagsMask uint32 = 0x000000FF
)

// LogsData is the top level message for a log payload. It also models the
// OTLP/HTTP request body for the logs signal.
type LogsData struct {
	ResourceLogs []*ResourceLogs `json:"resourceLogs,omitempty"`
}

// Signal implements the pipeline Record interface.
func (*LogsData) Signal() Signal { return SignalLogs }

// ResourceLogs is one resource plus the log records produced for it.
type ResourceLogs struct {
	Resource  *Resource    `json:"resource,omitempty"`
	ScopeLogs []*ScopeLogs `json:"scopeLogs,omitempty"`
	SchemaURL string       `json:"schemaUrl,omitempty"`
}

// Signal implements the pipeline Record interface.
func (*ResourceLogs) Signal() Signal { return SignalLogs }

// ScopeLogs is one instrumentation scope plus its log records.
type ScopeLogs struct {
	Scope      *InstrumentationScope `json:"scope,omitempty"`
	LogRecords []*LogRecord          `json:"logRecords,omitempty"`
	SchemaURL  string                `json:"schemaUrl,omitempty"`
}

// LogRecord is one log entry.
type LogRecord struct {
	Time                   Uint64         `json:"timeUnixNano"`
	ObservedTime           Uint64         `json:"observedTimeUnixNano"`
	SeverityNumber         SeverityNumber `json:"severityNumber,omitempty"`
	SeverityText           string         `json:"severityText,omitempty"`
	Body                   *AnyValue      `json:"body,omitempty"`
	Attributes             []*KeyValue    `json:"attributes,omitempty"`
	DroppedAttributesCount uint32         `json:"droppedAttributesCount,omitempty"`
	Flags                  uint32         `json:"flags,omitempty"`
	TraceID                *TraceID       `json:"traceId,omitempty"`
	SpanID                 *SpanID        `json:"spanId,omitempty"`
	EventName              string         `json:"eventName,omitempty"`
}

// Validate reports an error when the log record is inconsistent: when its
// attribute list contains duplicate keys (which OTLP forbids), or when a
// span id is present without a trace id.
func (r *LogRecord) Validate() error {
	if err := duplicateKeys(r.Attributes); err != nil {
		return err
	}
	if r.SpanID != nil && !r.SpanID.IsZero() && (r.TraceID == nil || r.TraceID.IsZero()) {
		return fmt.Errorf("model: log record has spanId %s without a trace id", r.SpanID)
	}
	return nil
}

func duplicateKeys(kvs []*KeyValue) error {
	seen := make(map[string]struct{}, len(kvs))
	for _, kv := range kvs {
		if kv == nil {
			continue
		}
		if _, ok := seen[kv.Key]; ok {
			return fmt.Errorf("model: duplicate attribute key %q", kv.Key)
		}
		seen[kv.Key] = struct{}{}
	}
	return nil
}
