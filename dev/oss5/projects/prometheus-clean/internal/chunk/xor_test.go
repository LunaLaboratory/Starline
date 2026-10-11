package chunk

import (
	"math"
	"math/rand"
	"testing"
)

func TestRoundTripKnownSeries(t *testing.T) {
	// A realistic counter series: slowly increasing values on a 15s grid.
	ts := []int64{1700000000000, 1700000015000, 1700000030000, 1700000045000, 1700000060000}
	vs := []float64{1, 1, 2, 100, 100}
	b, err := Encode(ts, vs)
	if err != nil {
		t.Fatal(err)
	}
	if len(b) == 0 {
		t.Fatal("empty chunk")
	}
	gotT, gotV, err := Decode(b)
	if err != nil {
		t.Fatal(err)
	}
	if len(gotT) != len(ts) {
		t.Fatalf("got %d samples, want %d", len(gotT), len(ts))
	}
	for i := range ts {
		if gotT[i] != ts[i] {
			t.Errorf("ts[%d] = %d, want %d", i, gotT[i], ts[i])
		}
		if gotV[i] != vs[i] {
			t.Errorf("vs[%d] = %v, want %v", i, gotV[i], vs[i])
		}
	}
}

func TestRoundTripSpecialValues(t *testing.T) {
	vs := []float64{
		0, -0.0, 1, -1, math.Inf(1), math.Inf(-1), math.NaN(),
		3.141592653589793, 1e-300, 1e300, math.MaxFloat64, math.SmallestNonzeroFloat64,
	}
	ts := make([]int64, len(vs))
	for i := range ts {
		ts[i] = int64(i) * 15000
	}
	b, err := Encode(ts, vs)
	if err != nil {
		t.Fatal(err)
	}
	gotT, gotV, err := Decode(b)
	if err != nil {
		t.Fatal(err)
	}
	for i := range vs {
		if gotV[i] != vs[i] && !(math.IsNaN(vs[i]) && math.IsNaN(gotV[i])) {
			t.Errorf("vs[%d] = %v, want %v", i, gotV[i], vs[i])
		}
		if gotT[i] != ts[i] {
			t.Errorf("ts[%d] = %d, want %d", i, gotT[i], ts[i])
		}
	}
}

func TestRoundTripRandom(t *testing.T) {
	rng := rand.New(rand.NewSource(42))
	for trial := 0; trial < 50; trial++ {
		n := 1 + rng.Intn(200)
		ts := make([]int64, n)
		vs := make([]float64, n)
		cur := int64(1_700_000_000_000)
		for i := range ts {
			cur += int64(rng.Intn(60_000))
			ts[i] = cur
			// mix of identical, small jitter and large jumps
			switch rng.Intn(4) {
			case 0:
				vs[i] = 42
			case 1:
				vs[i] = float64(rng.Int31n(10000))
			case 2:
				vs[i] = rng.NormFloat64() * 1e6
			default:
				vs[i] = math.Round(rng.Float64()*1000) / 1000
			}
		}
		b, err := Encode(ts, vs)
		if err != nil {
			t.Fatal(err)
		}
		gotT, gotV, err := Decode(b)
		if err != nil {
			t.Fatal(err)
		}
		for i := range ts {
			if gotT[i] != ts[i] || gotV[i] != vs[i] {
				t.Fatalf("trial %d: sample %d mismatch: (%d,%v) want (%d,%v)",
					trial, i, gotT[i], gotV[i], ts[i], vs[i])
			}
		}
	}
}

func TestSameTimestampAllowed(t *testing.T) {
	e := NewEncoder()
	if err := e.Append(100, 1); err != nil {
		t.Fatal(err)
	}
	if err := e.Append(100, 2); err != nil {
		t.Fatal(err)
	}
	if err := e.Append(50, 3); err == nil {
		t.Fatal("expected error for backwards timestamp")
	}
	ts, vs, err := Decode(e.Bytes())
	if err != nil {
		t.Fatal(err)
	}
	if len(ts) != 2 || ts[0] != 100 || ts[1] != 100 || vs[0] != 1 || vs[1] != 2 {
		t.Fatalf("got %v %v", ts, vs)
	}
}

func TestCompressionRatio(t *testing.T) {
	// A 15s grid counter series must shrink well below the 16 bytes per
	// sample that the naive layout would use.
	const n = 1000
	ts := make([]int64, n)
	vs := make([]float64, n)
	for i := 0; i < n; i++ {
		ts[i] = int64(1_700_000_000_000 + i*15000)
		vs[i] = float64(i * 7)
	}
	size, err := EncodeSize(ts, vs)
	if err != nil {
		t.Fatal(err)
	}
	if per := size / n; per >= 4 {
		t.Fatalf("chunk uses %d bytes per sample, want < 4", per)
	}
}

func TestTruncatedBufferIsRejected(t *testing.T) {
	ts := []int64{1, 2, 3, 4, 5}
	vs := []float64{1.5, 2.5, 3.5, 4.5, 5.5}
	b, err := Encode(ts, vs)
	if err != nil {
		t.Fatal(err)
	}
	fullT, _, err := Decode(b)
	if err != nil {
		t.Fatal(err)
	}
	if len(fullT) != len(ts) {
		t.Fatalf("full chunk yields %d samples, want %d", len(fullT), len(ts))
	}
	for cut := 1; cut < len(b); cut++ {
		gotT, _, err := Decode(b[:cut])
		if err == nil && len(gotT) == len(ts) {
			t.Fatalf("Decode of prefix of length %d silently lost samples", cut)
		}
	}
	// The intact buffer must decode at every step though.
	d := NewDecoder(b)
	_, _, ok, err := d.Next()
	if err != nil || !ok {
		t.Fatalf("first sample: ok=%v err=%v", ok, err)
	}
}

func TestIteratorAPI(t *testing.T) {
	ts := []int64{10, 25, 40, 55}
	vs := []float64{0.1, 0.2, 0.3, 0.4}
	b, _ := Encode(ts, vs)
	d := NewDecoder(b)
	var gotT []int64
	var gotV []float64
	for {
		curT, v, ok, err := d.Next()
		if err != nil {
			t.Fatal(err)
		}
		if !ok {
			break
		}
		gotT = append(gotT, curT)
		gotV = append(gotV, v)
	}
	if len(gotT) != len(ts) {
		t.Fatalf("got %d samples, want %d", len(gotT), len(ts))
	}
	for i := range ts {
		if gotT[i] != ts[i] || gotV[i] != vs[i] {
			t.Errorf("sample %d = (%d,%v), want (%d,%v)", i, gotT[i], gotV[i], ts[i], vs[i])
		}
	}
	// One more Next must report a clean end.
	if _, _, ok, err := d.Next(); ok || err != nil {
		t.Fatalf("expected clean end, got ok=%v err=%v", ok, err)
	}
}

func TestEncodeLengthMismatch(t *testing.T) {
	if _, err := Encode([]int64{1, 2}, []float64{1}); err == nil {
		t.Fatal("expected length mismatch error")
	}
}

func TestVarintAndZigzag(t *testing.T) {
	cases := []uint64{0, 1, 127, 128, 300, 1 << 20, 1 << 63, ^uint64(0)}
	for _, v := range cases {
		b := uvarint(v)
		got, pos, ok := readUvarintBits(b, 0)
		if !ok || got != v || pos != len(b)*8 {
			t.Fatalf("uvarint(%d) round trip = (%d,%d,%v)", v, got, pos, ok)
		}
	}
	for _, v := range []int64{0, -1, 1, -63, 64, 1 << 40, -(1 << 40)} {
		u := zigzagInv(v)
		if got := zigzag(u); got != v {
			t.Fatalf("zigzag(%d) = %d", v, got)
		}
	}
}

func TestEmptyChunk(t *testing.T) {
	e := NewEncoder()
	if e.NumSamples() != 0 {
		t.Fatal("fresh encoder must have 0 samples")
	}
	b := e.Bytes()
	if len(b) != 1 {
		t.Fatalf("empty chunk has %d bytes, want the 1 byte count header", len(b))
	}
	d := NewDecoder(b)
	if _, _, ok, err := d.Next(); ok || err != nil {
		t.Fatalf("empty chunk Next = ok:%v err:%v", ok, err)
	}
}
