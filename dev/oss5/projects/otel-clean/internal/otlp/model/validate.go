package model

import "fmt"

// The Validate methods below are the semantic checks that OTLP receivers are
// expected to apply. They are deliberately separate from decoding: a decoder
// must accept whatever the wire format allows, while a pipeline decides what
// it considers valid. Duplicate attribute keys are the one rule that is
// normative in both directions ("Attribute keys MUST be unique"), so the
// check is shared.

// Validate walks a trace payload and reports the first problem it finds.
func (t *TracesData) Validate() error {
	if t == nil {
		return nil
	}
	for i, rs := range t.ResourceSpans {
		if err := rs.Validate(); err != nil {
			return fmt.Errorf("resourceSpans[%d]: %w", i, err)
		}
	}
	return nil
}

// Validate walks a ResourceSpans message.
func (rs *ResourceSpans) Validate() error {
	if rs == nil {
		return nil
	}
	if err := validateKeyValues(rs.Resource.GetAttributes()); err != nil {
		return fmt.Errorf("resource: %w", err)
	}
	for i, ss := range rs.ScopeSpans {
		if err := ss.Validate(); err != nil {
			return fmt.Errorf("scopeSpans[%d]: %w", i, err)
		}
	}
	return nil
}

// Validate walks a ScopeSpans message.
func (ss *ScopeSpans) Validate() error {
	if ss == nil {
		return nil
	}
	if err := validateKeyValues(ss.Scope.GetAttributes()); err != nil {
		return fmt.Errorf("scope: %w", err)
	}
	for i, sp := range ss.Spans {
		if err := sp.Validate(); err != nil {
			return fmt.Errorf("spans[%d]: %w", i, err)
		}
	}
	return nil
}

// Validate walks a Span. Zero or malformed identifiers are reported because
// the trace id and span id of a span are required and must be 16 and 8 bytes.
func (s *Span) Validate() error {
	if s == nil {
		return nil
	}
	if !s.TraceID.Valid() {
		return fmt.Errorf("span %q has an invalid traceId %q", s.Name, s.TraceID)
	}
	if !s.SpanID.Valid() {
		return fmt.Errorf("span %q has an invalid spanId %q", s.Name, s.SpanID)
	}
	if s.EndTime != 0 && s.StartTime > s.EndTime {
		return fmt.Errorf("span %q has startTimeUnixNano %d after endTimeUnixNano %d",
			s.Name, s.StartTime, s.EndTime)
	}
	if err := validateKeyValues(s.Attributes); err != nil {
		return err
	}
	for i, ev := range s.Events {
		if err := validateKeyValues(ev.GetAttributes()); err != nil {
			return fmt.Errorf("events[%d]: %w", i, err)
		}
	}
	for i, ln := range s.Links {
		if err := validateKeyValues(ln.GetAttributes()); err != nil {
			return fmt.Errorf("links[%d]: %w", i, err)
		}
	}
	return nil
}

// Validate walks a metric payload.
func (m *MetricsData) Validate() error {
	if m == nil {
		return nil
	}
	for i, rm := range m.ResourceMetrics {
		if err := rm.Validate(); err != nil {
			return fmt.Errorf("resourceMetrics[%d]: %w", i, err)
		}
	}
	return nil
}

// Validate walks a ResourceMetrics message.
func (rm *ResourceMetrics) Validate() error {
	if rm == nil {
		return nil
	}
	if err := validateKeyValues(rm.Resource.GetAttributes()); err != nil {
		return fmt.Errorf("resource: %w", err)
	}
	for i, sm := range rm.ScopeMetrics {
		if err := sm.Validate(); err != nil {
			return fmt.Errorf("scopeMetrics[%d]: %w", i, err)
		}
	}
	return nil
}

// Validate walks a ScopeMetrics message.
func (sm *ScopeMetrics) Validate() error {
	if sm == nil {
		return nil
	}
	if err := validateKeyValues(sm.Scope.GetAttributes()); err != nil {
		return fmt.Errorf("scope: %w", err)
	}
	for i, mt := range sm.Metrics {
		if err := mt.Validate(); err != nil {
			return fmt.Errorf("metrics[%d]: %w", i, err)
		}
	}
	return nil
}

// gaugePoints returns the data points of a gauge, or nil.
func (m *Metric) gaugePoints() []*NumberDataPoint {
	if m.Gauge == nil {
		return nil
	}
	return m.Gauge.DataPoints
}

// sumPoints returns the data points of a sum, or nil.
func (m *Metric) sumPoints() []*NumberDataPoint {
	if m.Sum == nil {
		return nil
	}
	return m.Sum.DataPoints
}

func validateBuckets(dp *HistogramDataPoint) error {
	if len(dp.BucketCounts) == 0 {
		if len(dp.ExplicitBounds) != 0 {
			return fmt.Errorf("bucket_counts is empty but explicit_bounds has %d entries",
				len(dp.ExplicitBounds))
		}
		return nil
	}
	if len(dp.BucketCounts) != len(dp.ExplicitBounds)+1 {
		return fmt.Errorf("bucket_counts has %d entries, expected %d for %d bounds",
			len(dp.BucketCounts), len(dp.ExplicitBounds)+1, len(dp.ExplicitBounds))
	}
	var total Uint64
	for _, c := range dp.BucketCounts {
		total += Uint64(c)
	}
	for i := 1; i < len(dp.ExplicitBounds); i++ {
		if dp.ExplicitBounds[i] <= dp.ExplicitBounds[i-1] {
			return fmt.Errorf("explicit_bounds[%d] is not above explicit_bounds[%d]",
				i, i-1)
		}
	}
	if total != dp.Count {
		return fmt.Errorf("bucket_counts sum to %d but count is %d", total, dp.Count)
	}
	return nil
}

// Validate walks a log payload.
func (l *LogsData) Validate() error {
	if l == nil {
		return nil
	}
	for i, rl := range l.ResourceLogs {
		if err := rl.Validate(); err != nil {
			return fmt.Errorf("resourceLogs[%d]: %w", i, err)
		}
	}
	return nil
}

// Validate walks a ResourceLogs message.
func (rl *ResourceLogs) Validate() error {
	if rl == nil {
		return nil
	}
	if err := validateKeyValues(rl.Resource.GetAttributes()); err != nil {
		return fmt.Errorf("resource: %w", err)
	}
	for i, sl := range rl.ScopeLogs {
		if err := sl.Validate(); err != nil {
			return fmt.Errorf("scopeLogs[%d]: %w", i, err)
		}
	}
	return nil
}

// Validate walks a ScopeLogs message.
func (sl *ScopeLogs) Validate() error {
	if sl == nil {
		return nil
	}
	if err := validateKeyValues(sl.Scope.GetAttributes()); err != nil {
		return fmt.Errorf("scope: %w", err)
	}
	for i, lr := range sl.LogRecords {
		if err := lr.Validate(); err != nil {
			return fmt.Errorf("logRecords[%d]: %w", i, err)
		}
	}
	return nil
}

// GetAttributes returns the resource attributes, or nil when the resource is
// absent. It exists so the walkers above can run without nil checks.
func (r *Resource) GetAttributes() []*KeyValue {
	if r == nil {
		return nil
	}
	return r.Attributes
}

// GetAttributes returns the scope attributes, or nil when the scope is
// absent.
func (s *InstrumentationScope) GetAttributes() []*KeyValue {
	if s == nil {
		return nil
	}
	return s.Attributes
}

// GetAttributes returns the event attributes, or nil when the event is nil.
func (e *SpanEvent) GetAttributes() []*KeyValue {
	if e == nil {
		return nil
	}
	return e.Attributes
}

// GetAttributes returns the link attributes, or nil when the link is nil.
func (l *SpanLink) GetAttributes() []*KeyValue {
	if l == nil {
		return nil
	}
	return l.Attributes
}

func validateKeyValues(kvs []*KeyValue) error {
	for _, kv := range kvs {
		if kv == nil {
			return fmt.Errorf("nil key/value pair")
		}
		if kv.Key == "" {
			return fmt.Errorf("empty attribute key")
		}
		if err := kv.Value.Validate(); err != nil {
			return fmt.Errorf("attribute %q: %w", kv.Key, err)
		}
	}
	return duplicateKeys(kvs)
}
