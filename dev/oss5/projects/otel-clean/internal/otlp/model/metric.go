package model

import "fmt"

// AggregationTemporality describes how a reported value relates to the time
// interval it is aggregated over.
type AggregationTemporality int32

// AggregationTemporality values (OTLP AggregationTemporality).
const (
	AggregationTemporalityUnspecified AggregationTemporality = 0
	AggregationTemporalityDelta       AggregationTemporality = 1
	AggregationTemporalityCumulative  AggregationTemporality = 2
)

// String returns the OTLP enum name.
func (a AggregationTemporality) String() string {
	switch a {
	case AggregationTemporalityDelta:
		return "AGGREGATION_TEMPORALITY_DELTA"
	case AggregationTemporalityCumulative:
		return "AGGREGATION_TEMPORALITY_CUMULATIVE"
	default:
		return "AGGREGATION_TEMPORALITY_UNSPECIFIED"
	}
}

// Data point flag masks (OTLP DataPointFlags).
const (
	DataPointFlagsNoRecordedValue uint32 = 0x00000001
)

// MetricsData is the top level message for a metric payload. It also models
// the OTLP/HTTP request body for the metrics signal.
type MetricsData struct {
	ResourceMetrics []*ResourceMetrics `json:"resourceMetrics,omitempty"`
}

// Signal implements the pipeline Record interface.
func (*MetricsData) Signal() Signal { return SignalMetrics }

// ResourceMetrics is one resource plus the metrics produced for it.
type ResourceMetrics struct {
	Resource     *Resource       `json:"resource,omitempty"`
	ScopeMetrics []*ScopeMetrics `json:"scopeMetrics,omitempty"`
	SchemaURL    string          `json:"schemaUrl,omitempty"`
}

// Signal implements the pipeline Record interface.
func (*ResourceMetrics) Signal() Signal { return SignalMetrics }

// ScopeMetrics is one instrumentation scope plus its metrics.
type ScopeMetrics struct {
	Scope     *InstrumentationScope `json:"scope,omitempty"`
	Metrics   []*Metric             `json:"metrics,omitempty"`
	SchemaURL string                `json:"schemaUrl,omitempty"`
}

// Metric is metadata (name, description, unit) plus one of the data kinds.
type Metric struct {
	Name        string      `json:"name"`
	Description string      `json:"description,omitempty"`
	Unit        string      `json:"unit,omitempty"`
	Gauge       *Gauge      `json:"gauge,omitempty"`
	Sum         *Sum        `json:"sum,omitempty"`
	Histogram   *Histogram  `json:"histogram,omitempty"`
	Metadata    []*KeyValue `json:"metadata,omitempty"`
}

// Validate reports an error when the metric carries more than one data kind
// (OTLP forbids it because Metric.data is a oneof) or when any data point is
// inconsistent.
func (m *Metric) Validate() error {
	if m == nil {
		return nil
	}
	set := 0
	if m.Gauge != nil {
		set++
	}
	if m.Sum != nil {
		set++
	}
	if m.Histogram != nil {
		set++
	}
	if set > 1 {
		return fmt.Errorf("model: metric %q must carry at most one data kind, got %d", m.Name, set)
	}
	check := func(dp *NumberDataPoint) error {
		if dp.AsDouble == nil && dp.AsInt == nil {
			return fmt.Errorf("data point at time %d carries no value", dp.Time)
		}
		if dp.AsDouble != nil && dp.AsInt != nil {
			return fmt.Errorf("data point at time %d carries two values", dp.Time)
		}
		return validateKeyValues(dp.Attributes)
	}
	for i, dp := range m.gaugePoints() {
		if err := check(dp); err != nil {
			return fmt.Errorf("model: metric %q gauge dataPoints[%d]: %w", m.Name, i, err)
		}
	}
	for i, dp := range m.sumPoints() {
		if err := check(dp); err != nil {
			return fmt.Errorf("model: metric %q sum dataPoints[%d]: %w", m.Name, i, err)
		}
	}
	if m.Histogram != nil {
		for i, dp := range m.Histogram.DataPoints {
			if err := validateKeyValues(dp.Attributes); err != nil {
				return fmt.Errorf("model: metric %q histogram dataPoints[%d]: %w", m.Name, i, err)
			}
			if err := validateBuckets(dp); err != nil {
				return fmt.Errorf("model: metric %q histogram dataPoints[%d]: %w", m.Name, i, err)
			}
		}
	}
	return nil
}

// Gauge is a metric that always reports the current value.
type Gauge struct {
	DataPoints []*NumberDataPoint `json:"dataPoints,omitempty"`
}

// Sum is a metric aggregated by addition over an interval.
type Sum struct {
	DataPoints             []*NumberDataPoint     `json:"dataPoints,omitempty"`
	AggregationTemporality AggregationTemporality `json:"aggregationTemporality,omitempty"`
	IsMonotonic            bool                   `json:"isMonotonic,omitempty"`
}

// Histogram is a metric aggregated into buckets.
type Histogram struct {
	DataPoints             []*HistogramDataPoint  `json:"dataPoints,omitempty"`
	AggregationTemporality AggregationTemporality `json:"aggregationTemporality,omitempty"`
}

// NumberDataPoint is one point of a gauge or sum.
type NumberDataPoint struct {
	Attributes []*KeyValue `json:"attributes,omitempty"`
	StartTime  Uint64      `json:"startTimeUnixNano"`
	Time       Uint64      `json:"timeUnixNano"`
	AsDouble   *float64    `json:"asDouble,omitempty"`
	AsInt      *Int64      `json:"asInt,omitempty"`
	Flags      uint32      `json:"flags,omitempty"`
}

// HistogramDataPoint is one point of a histogram.
type HistogramDataPoint struct {
	Attributes     []*KeyValue `json:"attributes,omitempty"`
	StartTime      Uint64      `json:"startTimeUnixNano"`
	Time           Uint64      `json:"timeUnixNano"`
	Count          Uint64      `json:"count"`
	Sum            *float64    `json:"sum,omitempty"`
	BucketCounts   []Uint64    `json:"bucketCounts,omitempty"`
	ExplicitBounds []float64   `json:"explicitBounds,omitempty"`
	Min            *float64    `json:"min,omitempty"`
	Max            *float64    `json:"max,omitempty"`
	Flags          uint32      `json:"flags,omitempty"`
}
