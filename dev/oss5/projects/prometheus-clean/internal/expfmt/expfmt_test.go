package expfmt

import (
	"math"
	"strings"
	"testing"
)

const sampleBody = `# HELP http_requests_total Total requests.
# TYPE http_requests_total counter
http_requests_total{code="200",job="api"} 1027 1565069680000
http_requests_total{code="200",job="api"} 1029 1565069695000
http_requests_total{code="500",job="api"} 3
up{job="api"} 1
up{job="web"} 0
go_goroutines 18
metric_with_escapes{note="a\"b\\c\nd"} 1
temperature_degc{zone="south"} 21.5
`

func TestParseSampleBody(t *testing.T) {
	res, err := Parse(strings.NewReader(sampleBody))
	if err != nil {
		t.Fatal(err)
	}
	if len(res.Samples) != 8 {
		t.Fatalf("got %d samples, want 8", len(res.Samples))
	}
	s := res.Samples[0]
	if v, _ := s.Metric.Get("__name__"); v != "http_requests_total" {
		t.Fatalf("name = %q", v)
	}
	if v, _ := s.Metric.Get("code"); v != "200" {
		t.Fatalf("code = %q", v)
	}
	if s.Value != 1027 || s.Timestamp != 1565069680000 {
		t.Fatalf("sample = %+v", s)
	}
	if res.Samples[2].Timestamp != 0 {
		t.Fatalf("missing timestamp should decode to 0, got %d", res.Samples[2].Timestamp)
	}
	if res.Samples[3].Value != 1 || len(res.Samples[3].Metric) != 2 {
		t.Fatalf("up sample = %+v", res.Samples[3])
	}
	if res.Samples[4].Value != 0 {
		t.Fatalf("up{job=web} value = %v", res.Samples[4].Value)
	}
	if res.Samples[5].Metric.String() != `{__name__="go_goroutines"}` {
		t.Fatalf("bare metric = %s", res.Samples[5].Metric)
	}
	esc := res.Samples[6]
	if v, _ := esc.Metric.Get("note"); v != "a\"b\\c\nd" {
		t.Fatalf("escapes = %q", v)
	}
	if res.Samples[7].Value != 21.5 {
		t.Fatalf("temperature = %v", res.Samples[7].Value)
	}
}

func TestMetadata(t *testing.T) {
	res, err := Parse(strings.NewReader(sampleBody))
	if err != nil {
		t.Fatal(err)
	}
	if res.Metadata.Type["http_requests_total"] != "counter" {
		t.Fatalf("TYPE = %q", res.Metadata.Type["http_requests_total"])
	}
	if res.Metadata.Help["http_requests_total"] != "Total requests." {
		t.Fatalf("HELP = %q", res.Metadata.Help["http_requests_total"])
	}
}

func TestSpecialFloatValues(t *testing.T) {
	body := "nan_value NaN\npos_inf +Inf\nneg_inf -INF\nsci 1.5e-3\n"
	res, err := Parse(strings.NewReader(body))
	if err != nil {
		t.Fatal(err)
	}
	if !math.IsNaN(res.Samples[0].Value) {
		t.Fatalf("NaN not parsed: %v", res.Samples[0].Value)
	}
	if !math.IsInf(res.Samples[1].Value, 1) {
		t.Fatalf("+Inf not parsed: %v", res.Samples[1].Value)
	}
	if !math.IsInf(res.Samples[2].Value, -1) {
		t.Fatalf("-Inf not parsed: %v", res.Samples[2].Value)
	}
	if res.Samples[3].Value != 0.0015 {
		t.Fatalf("scientific notation: %v", res.Samples[3].Value)
	}
}

func TestErrorsAndEmptyInput(t *testing.T) {
	bad := []string{
		"metric{a=\"1\"",        // unterminated label list
		"metric{a=1} 2",         // unquoted value
		"metric notanumber",     // bad value
		"metric{a=\"1\"} 1 xyz", // bad timestamp
		"metric{a=\"1\",} 1 1",  // trailing comma
		"metric{a=\"1\" b=2} 1", // missing comma
		"metric{a=\"unclosed 2", // unterminated quote
		"metricnamewith noval",  // no value at all
	}
	for _, b := range bad {
		if _, err := Parse(strings.NewReader(b + "\n")); err == nil {
			t.Errorf("expected an error for %q", b)
		}
	}
	// A bare metric name may carry a timestamp, just like the labelled form.
	bare, err := Parse(strings.NewReader("metric 1 1500000000000\n"))
	if err != nil {
		t.Fatalf("bare metric with timestamp: %v", err)
	}
	if bare.Samples[0].Timestamp != 1500000000000 {
		t.Fatalf("timestamp = %d", bare.Samples[0].Timestamp)
	}
	res, err := Parse(strings.NewReader(""))
	if err != nil {
		t.Fatal(err)
	}
	if len(res.Samples) != 0 {
		t.Fatal("empty input must yield no samples")
	}
	// Comments and blank lines only.
	res, err = Parse(strings.NewReader("# comment\n\n   \n"))
	if err != nil || len(res.Samples) != 0 {
		t.Fatalf("err=%v samples=%d", err, len(res.Samples))
	}
}
