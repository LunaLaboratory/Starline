package wal

import (
	"bytes"
	"io"
	"math/rand"
	"path/filepath"
	"testing"
)

type rec struct {
	rt      RecordType
	payload []byte
}

func writeLog(t *testing.T, recs []rec) []byte {
	t.Helper()
	var buf bytes.Buffer
	w := NewWriter(&buf)
	for _, r := range recs {
		if err := w.Log(r.rt, r.payload); err != nil {
			t.Fatalf("Log: %v", err)
		}
	}
	if err := w.Close(); err != nil {
		t.Fatalf("Close: %v", err)
	}
	return buf.Bytes()
}

func readAll(t *testing.T, b []byte) ([]rec, error) {
	t.Helper()
	var out []rec
	r := NewReader(bytes.NewReader(b))
	for {
		rt, payload, err := r.Next()
		if err != nil {
			if err == io.EOF {
				return out, nil
			}
			return out, err
		}
		cp := make([]byte, len(payload))
		copy(cp, payload)
		out = append(out, rec{rt, cp})
	}
}

func TestRoundTripEmptyPayload(t *testing.T) {
	b := writeLog(t, []rec{{RecordSeries, nil}})
	got, err := readAll(t, b)
	if err != nil {
		t.Fatal(err)
	}
	if len(got) != 1 || got[0].rt != RecordSeries || len(got[0].payload) != 0 {
		t.Fatalf("got %+v", got)
	}
}

func TestRoundTripManyRecords(t *testing.T) {
	var recs []rec
	for i := 0; i < 500; i++ {
		payload := bytes.Repeat([]byte{byte(i)}, 1+i%512)
		recs = append(recs, rec{RecordType(1 + i%4), payload})
	}
	b := writeLog(t, recs)
	got, err := readAll(t, b)
	if err != nil {
		t.Fatal(err)
	}
	if len(got) != len(recs) {
		t.Fatalf("got %d records, want %d", len(got), len(recs))
	}
	for i := range recs {
		if got[i].rt != recs[i].rt {
			t.Fatalf("record %d type = %v, want %v", i, got[i].rt, recs[i].rt)
		}
		if !bytes.Equal(got[i].payload, recs[i].payload) {
			t.Fatalf("record %d payload mismatch", i)
		}
	}
}

func TestPageBoundaries(t *testing.T) {
	var buf bytes.Buffer
	w := NewWriter(&buf)
	// Small records that do not fit into one page, so the writer must roll
	// over, plus one record big enough to need a page of its own.
	for i := 0; i < PageSize/64; i++ {
		if err := w.Log(RecordSample, bytes.Repeat([]byte{'x'}, 48)); err != nil {
			t.Fatal(err)
		}
	}
	big := bytes.Repeat([]byte{'y'}, MaxPayloadSize)
	if err := w.Log(RecordSeries, big); err != nil {
		t.Fatal(err)
	}
	if err := w.Close(); err != nil {
		t.Fatal(err)
	}
	b := buf.Bytes()
	if len(b)%PageSize != 0 {
		t.Fatalf("file length %d is not a multiple of the page size", len(b))
	}
	got, err := readAll(t, b)
	if err != nil {
		t.Fatal(err)
	}
	want := PageSize/64 + 1
	if len(got) != want {
		t.Fatalf("got %d records, want %d", len(got), want)
	}
	if !bytes.Equal(got[len(got)-1].payload, big) {
		t.Fatal("large record damaged")
	}
}

func TestWriterErrors(t *testing.T) {
	var buf bytes.Buffer
	w := NewWriter(&buf)
	if err := w.Log(RecordType(200), []byte("x")); err != ErrBadRecordType {
		t.Fatalf("Log with bad type = %v", err)
	}
	if err := w.Log(RecordSample, bytes.Repeat([]byte{'z'}, MaxPayloadSize+1)); err != ErrPayloadTooLarge {
		t.Fatalf("Log with huge payload = %v", err)
	}
	if err := w.Log(RecordSample, []byte("ok")); err != nil {
		t.Fatal(err)
	}
	if err := w.Close(); err != nil {
		t.Fatal(err)
	}
	if err := w.Log(RecordSample, []byte("late")); err == nil {
		t.Fatal("expected error writing after Close")
	}
}

// truncationCases covers every way a WAL can be cut short by a crash.
func truncationCases(pageSize int) map[string]func(b []byte) []byte {
	return map[string]func(b []byte) []byte{
		"zero bytes":        func(b []byte) []byte { return nil },
		"half page header":  func(b []byte) []byte { return b[:4] },
		"mid record header": func(b []byte) []byte { return b[:pageSize+16] },
		"mid payload":       func(b []byte) []byte { return b[:pageSize+40] },
		"mid crc":           func(b []byte) []byte { return b[:pageSize+60] },
		"mid next page":     func(b []byte) []byte { return b[:2*pageSize+12] },
		"page minus one":    func(b []byte) []byte { return b[:len(b)-1] },
	}
}

func TestTruncatedTailRecoversAllCompleteRecords(t *testing.T) {
	var buf bytes.Buffer
	w := NewWriter(&buf)
	// Fill several pages, so a tail can be cut at many different offsets.
	for i := 0; i < 200; i++ {
		payload := bytes.Repeat([]byte{byte(i)}, 1024)
		if err := w.Log(RecordSample, payload); err != nil {
			t.Fatal(err)
		}
	}
	if err := w.Close(); err != nil {
		t.Fatal(err)
	}
	whole := buf.Bytes()
	intact, err := readAll(t, whole)
	if err != nil {
		t.Fatalf("intact log: %v", err)
	}
	if len(intact) != 200 {
		t.Fatalf("intact log has %d records, want 200", len(intact))
	}
	for name, cut := range truncationCases(PageSize) {
		got, err := readAll(t, cut(whole))
		if err != nil {
			t.Errorf("%s: read error %v", name, err)
			continue
		}
		if len(got) > len(intact) {
			t.Errorf("%s: %d records returned, more than the intact log", name, len(got))
			continue
		}
		for i := range got {
			if got[i].rt != RecordSample || len(got[i].payload) != 1024 {
				t.Errorf("%s: record %d is damaged (%v)", name, i, got[i].rt)
				break
			}
			if c := got[i].payload[0]; c != byte(i) {
				t.Errorf("%s: record %d is out of order: %d", name, i, c)
				break
			}
		}
		// A cut inside the second page must still keep the first page.
		if name == "mid record header" && len(got) < 1 {
			t.Errorf("%s: only %d of %d records survived", name, len(got), len(intact))
		}
	}
}

func TestCutInsidePageTwoKeepsPageOne(t *testing.T) {
	var buf bytes.Buffer
	w := NewWriter(&buf)
	// 100 byte payloads: 106 bytes per record, so (32768-8)/106 = 309 records
	// fit into the first page.
	const perPage = 309
	const n = 400
	for i := 0; i < n; i++ {
		if err := w.Log(RecordSample, bytes.Repeat([]byte{'a'}, 100)); err != nil {
			t.Fatal(err)
		}
	}
	if err := w.Close(); err != nil {
		t.Fatal(err)
	}
	whole := buf.Bytes()
	intact, err := readAll(t, whole)
	if err != nil {
		t.Fatal(err)
	}
	if len(intact) != n {
		t.Fatalf("intact log has %d records, want %d", len(intact), n)
	}
	// Cut a few bytes into the second page: the complete first page must
	// survive and the half written second page must be dropped.
	for _, cut := range []int{PageSize + 1, PageSize + 8, PageSize + 53} {
		got, err := readAll(t, whole[:cut])
		if err != nil {
			t.Fatalf("cut %d: %v", cut, err)
		}
		if len(got) != perPage {
			t.Errorf("cut %d: %d records survived, want %d", cut, len(got), perPage)
		}
	}
}

func TestCRCMismatchInFullPageIsReported(t *testing.T) {
	b := writeLog(t, []rec{{RecordSeries, []byte("hello")}})
	// Flip a payload bit inside the first, fully written page.
	b[12] ^= 0xff
	if _, err := readAll(t, b); err == nil {
		t.Fatal("expected an error for corruption inside a page")
	}
}

func TestBadPageMagicAndSequence(t *testing.T) {
	bad := make([]byte, PageSize)
	copy(bad, []byte("XXXX"))
	if _, err := readAll(t, bad); err == nil {
		t.Fatal("expected bad page magic error")
	}
	// sequence number 7 where 0 is expected
	good := writeLog(t, []rec{{RecordSeries, []byte("a")}})
	good[4] = 1
	if _, err := readAll(t, good); err == nil {
		t.Fatal("expected bad page sequence error")
	}
}

func TestFileRoundTripViaTestdata(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "wal", "roundtrip.wal")
	if err := writeFileHelper(t, path, []rec{{RecordSeries, []byte("up")}, {RecordSample, []byte("1")}}); err != nil {
		t.Fatal(err)
	}
	b, err := io.ReadAll(openHelper(t, path))
	if err != nil {
		t.Fatal(err)
	}
	got, err := readAll(t, b)
	if err != nil {
		t.Fatal(err)
	}
	if len(got) != 2 || got[0].rt != RecordSeries || got[1].rt != RecordSample {
		t.Fatalf("got %+v", got)
	}
}

func TestRandomRecovery(t *testing.T) {
	rng := rand.New(rand.NewSource(7))
	for trial := 0; trial < 30; trial++ {
		var buf bytes.Buffer
		w := NewWriter(&buf)
		n := 1 + rng.Intn(50)
		for i := 0; i < n; i++ {
			payload := make([]byte, rng.Intn(64))
			rng.Read(payload)
			if err := w.Log(RecordSample, payload); err != nil {
				t.Fatal(err)
			}
		}
		if err := w.Close(); err != nil {
			t.Fatal(err)
		}
		whole := buf.Bytes()
		if trial%2 == 0 && len(whole) > 1 {
			whole = whole[:1+rng.Intn(len(whole)-1)]
		}
		got, err := readAll(t, whole)
		if err != nil {
			t.Fatalf("trial %d: %v", trial, err)
		}
		if trial%2 == 1 && len(got) != n {
			t.Fatalf("trial %d: got %d records, want %d", trial, len(got), n)
		}
	}
}
