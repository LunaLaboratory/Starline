// Package model defines the OpenTelemetry data model used by otel-clean:
// traces, metrics and logs, together with the OTLP envelope messages that
// carry them.
//
// The Go structs follow the public OTLP protobuf definitions
// (opentelemetry-proto, Apache-2.0) field by field. Only the JSON field
// names differ: they are lowerCamelCase, as required by the OTLP/JSON
// mapping. See package github.com/example/otel-clean/internal/otlpjson for
// the codec.
//
// No upstream Go code was read or copied; this package was written from the
// published protobuf definitions and the OTLP specification text.
package model

// Signal names a kind of telemetry.
type Signal int

// Enumerates the signals carried by OTLP.
const (
	SignalUnspecified Signal = iota
	SignalTraces
	SignalMetrics
	SignalLogs
)

// String returns the OTLP signal name ("traces", "metrics", "logs").
func (s Signal) String() string {
	switch s {
	case SignalTraces:
		return "traces"
	case SignalMetrics:
		return "metrics"
	case SignalLogs:
		return "logs"
	default:
		return "unspecified"
	}
}
