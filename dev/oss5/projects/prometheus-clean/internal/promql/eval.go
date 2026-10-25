package promql

import (
	"fmt"
	"math"
	"sort"
	"time"

	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
	"lunalabs.projects/software/oss5/prometheusclean/internal/tsdb"
)

// DefaultLookback is how far back an instant selector looks for a sample.
const DefaultLookback = 5 * time.Minute

// Sample is one evaluation result point.
type Sample struct {
	Metric labels.Labels
	T      int64
	V      float64
}

// Vector is an instant vector: one point per matching series.
type Vector []Sample

// Type implements the Value interface.
func (Vector) Type() string { return "vector" }

// Scalar is a plain number.
type Scalar struct{ V float64 }

// Type implements the Value interface.
func (Scalar) Type() string { return "scalar" }

// Value is an evaluation result: either a Vector or a Scalar.
type Value interface {
	Type() string
}

// Storage is the query source. A *tsdb.Head satisfies it.
type Storage interface {
	Select(matchers ...*labels.Matcher) []tsdb.Series
}

// Engine evaluates expressions against a storage. A zero Engine is usable.
type Engine struct {
	// Lookback bounds how far back an instant selector searches.
	Lookback time.Duration
}

// Eval evaluates expr at the instant ts.
func (e *Engine) Eval(expr Expr, storage Storage, ts int64) (Value, error) {
	lb := e.Lookback
	if lb <= 0 {
		lb = DefaultLookback
	}
	c := &evalContext{storage: storage, ts: ts, lookback: lb}
	v, err := eval(expr, c)
	if err != nil {
		return nil, err
	}
	return v, nil
}

// EvaluateExpr is a shortcut for Engine{}.Eval.
func EvaluateExpr(expr Expr, storage Storage, ts int64) (Value, error) {
	return (&Engine{}).Eval(expr, storage, ts)
}

type evalContext struct {
	storage  Storage
	ts       int64
	lookback time.Duration
}

func eval(e Expr, c *evalContext) (Value, error) {
	switch ex := e.(type) {
	case *NumberLiteral:
		return Scalar{V: ex.Value}, nil
	case *VectorSelector:
		if ex.Window > 0 {
			// A bare range selector is not an answer by itself.
			return nil, fmt.Errorf("promql: range selector %s needs a function such as rate()", ex)
		}
		return instantVector(ex, c)
	case *Call:
		return evalCall(ex, c)
	case *Binary:
		return evalBinary(ex, c)
	case *Aggregation:
		return evalAggregation(ex, c)
	default:
		return nil, fmt.Errorf("promql: unsupported expression %T", e)
	}
}

// instantVector resolves a selector to the newest sample of every matching
// series within the lookback window.
func instantVector(vs *VectorSelector, c *evalContext) (Value, error) {
	series := c.storage.Select(vs.Matchers...)
	out := make(Vector, 0, len(series))
	oldest := c.ts - c.lookback.Milliseconds()
	for _, s := range series {
		bestT, bestV, ok := int64(0), float64(0), false
		it := s.Iterator()
		for {
			t, v, more := it.Next()
			if !more {
				break
			}
			// Keep the newest sample that is not in the future.
			if t <= c.ts && t >= oldest && t >= bestT {
				bestT, bestV, ok = t, v, true
			}
		}
		if ok {
			out = append(out, Sample{Metric: s.Labels(), T: bestT, V: bestV})
		}
	}
	return out, nil
}

// rangeSamples collects the samples of a series inside (ts-window, ts].
func rangeSamples(s tsdb.Series, ts int64, window time.Duration) []Sample {
	from := ts - window.Milliseconds()
	var out []Sample
	it := s.Iterator()
	for {
		t, v, ok := it.Next()
		if !ok {
			break
		}
		if t > from && t <= ts {
			out = append(out, Sample{Metric: s.Labels(), T: t, V: v})
		}
	}
	return out
}

func evalCall(call *Call, c *evalContext) (Value, error) {
	switch call.Func {
	case "rate":
		return evalRate(call.Args[0].(*VectorSelector), c)
	default:
		return nil, fmt.Errorf("promql: unknown function %s()", call.Func)
	}
}

// evalRate implements rate(x[window]) as the per-second increase of a counter
// series, with counter resets subtracted. A series needs at least two samples
// in the window to produce a value; anything else yields NaN.
func evalRate(vs *VectorSelector, c *evalContext) (Value, error) {
	series := c.storage.Select(vs.Matchers...)
	out := make(Vector, 0, len(series))
	for _, s := range series {
		pts := rangeSamples(s, c.ts, vs.Window)
		if len(pts) < 2 {
			continue
		}
		var increase float64
		for i := 1; i < len(pts); i++ {
			delta := pts[i].V - pts[i-1].V
			if delta < 0 {
				// Counter reset: the increase is the value right after.
				delta = pts[i].V
			}
			increase += delta
		}
		seconds := float64(pts[len(pts)-1].T-pts[0].T) / 1000
		var rate float64
		if seconds > 0 {
			rate = increase / seconds
		} else {
			rate = math.NaN()
		}
		out = append(out, Sample{Metric: dropMetricName(s.Labels()), T: c.ts, V: rate})
	}
	return out, nil
}

// dropMetricName removes __name__, the way Prometheus does when a function
// returns a vector.
func dropMetricName(ls labels.Labels) labels.Labels {
	out := make(labels.Labels, 0, len(ls))
	for _, l := range ls {
		if l.Name == "__name__" {
			continue
		}
		out = append(out, l)
	}
	return out
}

func evalBinary(b *Binary, c *evalContext) (Value, error) {
	lhs, err := eval(b.LHS, c)
	if err != nil {
		return nil, err
	}
	rhs, err := eval(b.RHS, c)
	if err != nil {
		return nil, err
	}
	lv, lIsVector := lhs.(Vector)
	rv, rIsVector := rhs.(Vector)
	switch {
	case lIsVector && rIsVector:
		return vectorBinary(b.Op, lv, rv)
	case lIsVector:
		sc, ok := rhs.(Scalar)
		if !ok {
			return nil, fmt.Errorf("promql: bad scalar operand for %s", b.Op)
		}
		return vectorScalar(b.Op, lv, sc.V, true), nil
	case rIsVector:
		sc, ok := lhs.(Scalar)
		if !ok {
			return nil, fmt.Errorf("promql: bad scalar operand for %s", b.Op)
		}
		return vectorScalar(b.Op, rv, sc.V, false), nil
	default:
		l, _ := lhs.(Scalar)
		r, _ := rhs.(Scalar)
		return Scalar{V: scalarOp(b.Op, l.V, r.V)}, nil
	}
}

// vectorScalar applies an operation between a vector and a scalar. When
// scalarLeft is true the scalar is the left operand, as in `2 * up`.
func vectorScalar(op string, v Vector, scalar float64, scalarLeft bool) Vector {
	out := make(Vector, 0, len(v))
	for _, s := range v {
		var val float64
		if scalarLeft {
			val = scalarOp(op, scalar, s.V)
		} else {
			val = scalarOp(op, s.V, scalar)
		}
		out = append(out, Sample{Metric: s.Metric, T: s.T, V: val})
	}
	return out
}

// vectorBinary matches the two sides on identical label sets (with __name__
// dropped) and applies the operation element-wise. This is the "one to one"
// vector matching of Prometheus; the two sided matching operators are not
// implemented.
func vectorBinary(op string, lhs, rhs Vector) (Value, error) {
	scale := func(v Vector) map[uint64]Sample {
		m := make(map[uint64]Sample, len(v))
		for _, s := range v {
			m[sampleKey(s)] = s
		}
		return m
	}
	left := scale(lhs)
	out := make(Vector, 0, len(lhs))
	for _, r := range rhs {
		l, ok := left[sampleKey(r)]
		if !ok {
			continue
		}
		out = append(out, Sample{
			Metric: r.Metric,
			T:      r.T,
			V:      scalarOp(op, l.V, r.V),
		})
	}
	return out, nil
}

// sampleKey is the hash of a sample's label set.
func sampleKey(s Sample) uint64 { return s.Metric.WithoutEmpty().Hash() }

func scalarOp(op string, a, b float64) float64 {
	switch op {
	case "+":
		return a + b
	case "-":
		return a - b
	case "*":
		return a * b
	case "/":
		return a / b
	}
	return math.NaN()
}

func evalAggregation(agg *Aggregation, c *evalContext) (Value, error) {
	v, err := eval(agg.Expr, c)
	if err != nil {
		return nil, err
	}
	var vec Vector
	switch t := v.(type) {
	case Vector:
		vec = t
	case Scalar:
		vec = Vector{{Metric: labels.Labels{}, T: c.ts, V: t.V}}
	default:
		return nil, fmt.Errorf("promql: %s() needs a vector", agg.Func)
	}
	type group struct {
		labels labels.Labels
		values []float64
	}
	groups := map[uint64]*group{}
	for _, s := range vec {
		projected := groupLabels(agg, s.Metric)
		key := projected.WithoutEmpty().Hash()
		g, ok := groups[key]
		if ok {
			g.values = append(g.values, s.V)
			continue
		}
		groups[key] = &group{labels: projected, values: []float64{s.V}}
	}
	out := make(Vector, 0, len(groups))
	for _, g := range groups {
		out = append(out, Sample{
			Metric: g.labels,
			T:      c.ts,
			V:      aggregateValues(agg.Func, g.values),
		})
	}
	sort.Slice(out, func(i, j int) bool { return out[i].Metric.Hash() < out[j].Metric.Hash() })
	return out, nil
}

// groupingKey hashes the labels a sample is grouped by.
func groupingKey(agg *Aggregation, ls labels.Labels) uint64 {
	if len(agg.Grouping) == 0 {
		return 0
	}
	keep := map[string]bool{}
	for _, name := range agg.Grouping {
		keep[name] = true
	}
	projected := make(labels.Labels, 0, len(ls))
	for _, l := range ls {
		if l.Name == "__name__" {
			continue
		}
		if (agg.By && keep[l.Name]) || (!agg.By && !keep[l.Name]) {
			projected = append(projected, l)
		}
	}
	return projected.WithoutEmpty().Hash()
}

// groupLabels returns the label set of an aggregation group.
func groupLabels(agg *Aggregation, ls labels.Labels) labels.Labels {
	keep := map[string]bool{}
	for _, name := range agg.Grouping {
		keep[name] = true
	}
	out := make(labels.Labels, 0, len(ls))
	for _, l := range ls {
		if l.Name == "__name__" {
			continue
		}
		if (agg.By && keep[l.Name]) || (!agg.By && !keep[l.Name]) {
			out = append(out, l)
		}
	}
	return out
}

func aggregateValues(funcName string, values []float64) float64 {
	if len(values) == 0 {
		return math.NaN()
	}
	switch funcName {
	case "sum":
		var sum float64
		for _, v := range values {
			sum += v
		}
		return sum
	case "avg":
		var sum float64
		for _, v := range values {
			sum += v
		}
		return sum / float64(len(values))
	case "min":
		best := values[0]
		for _, v := range values[1:] {
			if v < best {
				best = v
			}
		}
		return best
	case "max":
		best := values[0]
		for _, v := range values[1:] {
			if v > best {
				best = v
			}
		}
		return best
	case "count":
		return float64(len(values))
	}
	return math.NaN()
}
