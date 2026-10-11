// Command alerteval reads alert rules and a fixture frame, evaluates every rule
// over the frame step by step and prints the resulting instance states and
// events.
//
// Usage:
//
//	go run ./examples/alerteval -rules testdata/rules.json -frames testdata/frames.json
//
// The example wires the four building blocks of the project together: the data
// source abstraction (an in memory source built from a JSON frame), the
// alerting state machine, the event notifier interface (a stdout sink) and the
// JSON decoding of a rule.
package main

import (
	"context"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"os"
	"sort"
	"time"

	"example.com/grafana-clean/internal/alert"
	"example.com/grafana-clean/internal/dataframe"
	"example.com/grafana-clean/internal/datasource"
)

// sourceFile is one named frame of the frames file.
type sourceFile struct {
	Name  string               `json:"name"`
	Frame *dataframe.DataFrame `json:"frame"`
}

// framesFile holds every frame of the fixture.
type framesFile struct {
	Sources []sourceFile `json:"sources"`
}

// stdoutNotifier prints every event it is handed. It is the stand in for a
// webhook or mail sender.
type stdoutNotifier struct{}

// Notify prints the events in order.
func (stdoutNotifier) Notify(_ context.Context, events []alert.Event) error {
	for _, event := range events {
		fmt.Printf("    event: %s\n", event)
		if event.Reason != "" {
			fmt.Printf("           reason: %s\n", event.Reason)
		}
	}
	return nil
}

// ruleReport is what the run produced for one rule.
type ruleReport struct {
	Rule        string           `json:"rule"`
	Datasource  string           `json:"datasource"`
	Condition   string           `json:"condition"`
	For         string           `json:"for"`
	Evaluations int              `json:"evaluations"`
	Instances   []instanceReport `json:"instances"`
	Events      []alert.Event    `json:"events"`
}

// instanceReport is the final state of one instance.
type instanceReport struct {
	Key    string            `json:"key"`
	State  string            `json:"state"`
	Value  float64           `json:"value"`
	Labels map[string]string `json:"labels,omitempty"`
}

// report is the whole run.
type report struct {
	Generated string       `json:"generated"`
	Rules     []ruleReport `json:"rules"`
}

func main() {
	rulesPath := flag.String("rules", "testdata/rules.json", "path to the rules JSON file")
	framesPath := flag.String("frames", "testdata/frames.json", "path to the frames JSON file")
	outPath := flag.String("out", "", "optional path for a JSON report of the run")
	flag.Parse()
	if err := run(*rulesPath, *framesPath, *outPath); err != nil {
		fmt.Fprintf(os.Stderr, "alerteval: %v\n", err)
		os.Exit(1)
	}
}

func run(rulesPath, framesPath, outPath string) error {
	ctx := context.Background()
	rules, err := decodeFile(rulesPath, alert.DecodeRules)
	if err != nil {
		return err
	}
	sources, err := decodeFile(framesPath, decodeSources)
	if err != nil {
		return err
	}
	built, err := datasource.NewRegistry()
	if err != nil {
		return err
	}
	frames := make(map[string]*dataframe.DataFrame, len(sources))
	for _, source := range sources {
		frame := source.Frame
		if frame == nil {
			frame = &dataframe.DataFrame{Name: source.Name}
		}
		src, err := datasource.NewMemorySource(source.Name, frame)
		if err != nil {
			return fmt.Errorf("frame %q: %w", source.Name, err)
		}
		if err := built.Add(src); err != nil {
			return fmt.Errorf("frame %q: %w", source.Name, err)
		}
		frames[source.Name] = src.Frame()
	}

	result := report{Generated: time.Now().UTC().Format(time.RFC3339)}
	fmt.Printf("grafana-clean alert evaluation\n")
	fmt.Printf("rules:  %s\n", rulesPath)
	fmt.Printf("frames: %s\n\n", framesPath)
	for _, rule := range rules {
		ruleResult, err := evaluateRule(ctx, rule, built, frames)
		if err != nil {
			return fmt.Errorf("rule %q: %w", rule.Name, err)
		}
		result.Rules = append(result.Rules, ruleResult)
		printRule(ruleResult)
	}
	if outPath != "" {
		encoded, err := json.MarshalIndent(result, "", "  ")
		if err != nil {
			return err
		}
		if err := os.WriteFile(outPath, append(encoded, '\n'), 0o644); err != nil {
			return err
		}
		fmt.Printf("\nreport written to %s\n", outPath)
	}
	fmt.Printf("\ndone: %d rule(s), %d event(s)\n", len(result.Rules), countEvents(result))
	return nil
}

// evaluateRule runs one rule over the frame of its data source. The evaluation
// times are the distinct timestamps of the frame, so the example replays a
// series the way a scheduler would.
func evaluateRule(ctx context.Context, rule alert.Rule, registry *datasource.Registry, frames map[string]*dataframe.DataFrame) (ruleReport, error) {
	source, ok := registry.Get(rule.Datasource)
	if !ok {
		return ruleReport{}, fmt.Errorf("%w: %q", datasource.ErrUnknownSource, rule.Datasource)
	}
	engine, err := alert.NewEngine(rule, stdoutNotifier{})
	if err != nil {
		return ruleReport{}, err
	}
	result := ruleReport{
		Rule:        rule.Name,
		Datasource:  rule.Datasource,
		Condition:   rule.Condition.Describe(rule.Condition.Field),
		For:         rule.For.String(),
		Evaluations: 0,
		Instances:   []instanceReport{},
		Events:      []alert.Event{},
	}
	for _, stamp := range frameTimes(frames[rule.Datasource]) {
		query := datasource.Query{
			RefID:  rule.Name,
			Start:  stamp,
			End:    stamp,
			Labels: rule.Match,
		}
		response, err := source.Query(ctx, query)
		if err != nil {
			return result, err
		}
		frame := (*dataframe.DataFrame)(nil)
		if response != nil && response.Frame != nil {
			// An empty window is not an error for the engine: it is no data.
			if err := datasource.Validate(query, response); err != nil && !errors.Is(err, datasource.ErrEmptyFrame) {
				return result, err
			}
			frame = response.Frame
		}
		events, err := engine.Evaluate(ctx, frame, stamp)
		if err != nil {
			return result, err
		}
		result.Evaluations++
		result.Events = append(result.Events, events...)
	}
	for _, instance := range engine.Instances() {
		result.Instances = append(result.Instances, instanceReport{
			Key:    instance.Key,
			State:  string(instance.State),
			Value:  instance.Value,
			Labels: instance.Labels,
		})
	}
	return result, nil
}

// frameTimes returns the distinct timestamps of a frame in order.
func frameTimes(frame *dataframe.DataFrame) []time.Time {
	if frame == nil {
		return nil
	}
	var timeField *dataframe.Field
	for _, field := range frame.Fields {
		if field.Type == dataframe.FieldTypeTime {
			timeField = field
			break
		}
	}
	if timeField == nil {
		return nil
	}
	seen := make(map[time.Time]bool, timeField.Len())
	out := make([]time.Time, 0, timeField.Len())
	for i := 0; i < timeField.Len(); i++ {
		if timeField.IsNull(i) {
			continue
		}
		stamp, err := timeField.Timestamp(i)
		if err != nil || seen[stamp] {
			continue
		}
		seen[stamp] = true
		out = append(out, stamp)
	}
	sort.Slice(out, func(i, j int) bool { return out[i].Before(out[j]) })
	return out
}

// decodeSources decodes the frames file.
func decodeSources(data []byte) ([]sourceFile, error) {
	var file framesFile
	if err := json.Unmarshal(data, &file); err != nil {
		return nil, err
	}
	if len(file.Sources) == 0 {
		return nil, fmt.Errorf("frames file holds no source")
	}
	for i, source := range file.Sources {
		if source.Name == "" {
			return nil, fmt.Errorf("source %d has no name", i)
		}
	}
	return file.Sources, nil
}

// decodeFile reads a file and decodes it with the given decoder.
func decodeFile[T any](path string, decode func([]byte) (T, error)) (T, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		var zero T
		return zero, err
	}
	return decode(data)
}

// printRule writes the ASCII summary of one rule.
func printRule(result ruleReport) {
	fmt.Printf("== rule %q (source %q, condition %s, for %s) ==\n",
		result.Rule, result.Datasource, result.Condition, result.For)
	if len(result.Instances) == 0 {
		fmt.Printf("    no instances\n\n")
		return
	}
	for _, instance := range result.Instances {
		fmt.Printf("    %-32s state=%-8s value=%s\n", instance.Key, instance.State, dataframe.FormatFloat(instance.Value))
	}
	fmt.Printf("    evaluations: %d, events: %d\n\n", result.Evaluations, len(result.Events))
}

// countEvents counts every event of the run.
func countEvents(run report) int {
	total := 0
	for _, rule := range run.Rules {
		total += len(rule.Events)
	}
	return total
}
