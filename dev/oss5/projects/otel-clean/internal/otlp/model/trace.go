package model

// SpanKind is the type of a span.
type SpanKind int32

// SpanKind values (OTLP Span.SpanKind).
const (
	SpanKindUnspecified SpanKind = 0
	SpanKindInternal    SpanKind = 1
	SpanKindServer      SpanKind = 2
	SpanKindClient      SpanKind = 3
	SpanKindProducer    SpanKind = 4
	SpanKindConsumer    SpanKind = 5
)

// String returns the OTLP enum name.
func (k SpanKind) String() string {
	switch k {
	case SpanKindInternal:
		return "SPAN_KIND_INTERNAL"
	case SpanKindServer:
		return "SPAN_KIND_SERVER"
	case SpanKindClient:
		return "SPAN_KIND_CLIENT"
	case SpanKindProducer:
		return "SPAN_KIND_PRODUCER"
	case SpanKindConsumer:
		return "SPAN_KIND_CONSUMER"
	default:
		return "SPAN_KIND_UNSPECIFIED"
	}
}

// StatusCode is the logical outcome of a span.
type StatusCode int32

// StatusCode values (OTLP Status.StatusCode).
const (
	StatusCodeUnset StatusCode = 0
	StatusCodeOK    StatusCode = 1
	StatusCodeError StatusCode = 2
)

// String returns the OTLP enum name.
func (c StatusCode) String() string {
	switch c {
	case StatusCodeOK:
		return "STATUS_CODE_OK"
	case StatusCodeError:
		return "STATUS_CODE_ERROR"
	default:
		return "STATUS_CODE_UNSET"
	}
}

// Span flag masks (OTLP SpanFlags).
const (
	SpanFlagsTraceFlagsMask     uint32 = 0x000000FF
	SpanFlagsContextHasIsRemote uint32 = 0x00000100
	SpanFlagsContextIsRemote    uint32 = 0x00000200
)

// TracesData is the top level message for a trace payload. ExportTrace-
// ServiceRequest has the same single field, so this type also models the
// OTLP/HTTP request body for the traces signal.
type TracesData struct {
	ResourceSpans []*ResourceSpans `json:"resourceSpans,omitempty"`
}

// Signal implements the pipeline Record interface.
func (*TracesData) Signal() Signal { return SignalTraces }

// ResourceSpans is one resource plus the spans produced for it.
type ResourceSpans struct {
	Resource   *Resource     `json:"resource,omitempty"`
	ScopeSpans []*ScopeSpans `json:"scopeSpans,omitempty"`
	SchemaURL  string        `json:"schemaUrl,omitempty"`
}

// Signal implements the pipeline Record interface.
func (*ResourceSpans) Signal() Signal { return SignalTraces }

// ScopeSpans is one instrumentation scope plus its spans.
type ScopeSpans struct {
	Scope     *InstrumentationScope `json:"scope,omitempty"`
	Spans     []*Span               `json:"spans,omitempty"`
	SchemaURL string                `json:"schemaUrl,omitempty"`
}

// Span is one operation.
type Span struct {
	TraceID      TraceID  `json:"traceId"`
	SpanID       SpanID   `json:"spanId"`
	TraceState   string   `json:"traceState,omitempty"`
	ParentSpanID *SpanID  `json:"parentSpanId,omitempty"`
	Flags        uint32   `json:"flags,omitempty"`
	Name         string   `json:"name"`
	Kind         SpanKind `json:"kind,omitempty"`
	StartTime    Uint64   `json:"startTimeUnixNano"`
	EndTime      Uint64   `json:"endTimeUnixNano"`

	Attributes             []*KeyValue  `json:"attributes,omitempty"`
	DroppedAttributesCount uint32       `json:"droppedAttributesCount,omitempty"`
	Events                 []*SpanEvent `json:"events,omitempty"`
	DroppedEventsCount     uint32       `json:"droppedEventsCount,omitempty"`
	Links                  []*SpanLink  `json:"links,omitempty"`
	DroppedLinksCount      uint32       `json:"droppedLinksCount,omitempty"`
	Status                 *SpanStatus  `json:"status,omitempty"`
}

// SpanEvent is a time stamped annotation on a span.
type SpanEvent struct {
	Time                   Uint64      `json:"timeUnixNano"`
	Name                   string      `json:"name"`
	Attributes             []*KeyValue `json:"attributes,omitempty"`
	DroppedAttributesCount uint32      `json:"droppedAttributesCount,omitempty"`
}

// SpanLink points from this span to another span.
type SpanLink struct {
	TraceID                *TraceID    `json:"traceId,omitempty"`
	SpanID                 *SpanID     `json:"spanId,omitempty"`
	TraceState             string      `json:"traceState,omitempty"`
	Attributes             []*KeyValue `json:"attributes,omitempty"`
	DroppedAttributesCount uint32      `json:"droppedAttributesCount,omitempty"`
	Flags                  uint32      `json:"flags,omitempty"`
}

// SpanStatus is the optional final status of a span.
type SpanStatus struct {
	Message string     `json:"message,omitempty"`
	Code    StatusCode `json:"code,omitempty"`
}
