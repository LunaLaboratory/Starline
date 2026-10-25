// Package index implements an in-memory inverted index over label sets.
//
// The index maps label name -> label value -> series id. Queries start from
// the smallest posting list and intersect, then verify the surviving series
// against the matchers, because a posting list is only a filter, never the
// answer. Series ids are opaque 64-bit integers; the caller keeps the mapping
// to label sets, and so does the index for verification.
package index

import (
	"sort"

	"lunalabs.projects/software/oss5/prometheusclean/internal/labels"
)

// Index is a read-mostly inverted index. It is not safe for concurrent use.
type Index struct {
	// postings[name][value] holds the ids of every series carrying that pair.
	postings map[string]map[string]map[uint64]struct{}
	// all holds every id ever added (deletions remove the entry).
	all map[uint64]struct{}
	// series holds the label set of every live series.
	series map[uint64]labels.Labels
	// nextID is the id handed out for the next series.
	nextID uint64
}

// New returns an empty index.
func New() *Index {
	return &Index{
		postings: map[string]map[string]map[uint64]struct{}{},
		all:      map[uint64]struct{}{},
		series:   map[uint64]labels.Labels{},
	}
}

// Len returns the number of live series.
func (ix *Index) Len() int { return len(ix.series) }

// Add inserts a label set and returns its series id. Adding the same set twice
// returns the id of the existing series and does not change the index.
func (ix *Index) Add(ls labels.Labels) uint64 {
	id := ix.idOf(ls)
	if id != 0 {
		return id
	}
	ix.nextID++
	id = ix.nextID
	ix.series[id] = ls
	ix.all[id] = struct{}{}
	for _, l := range ls {
		byValue, ok := ix.postings[l.Name]
		if !ok {
			byValue = map[string]map[uint64]struct{}{}
			ix.postings[l.Name] = byValue
		}
		ids, ok := byValue[l.Value]
		if !ok {
			ids = map[uint64]struct{}{}
			byValue[l.Value] = ids
		}
		ids[id] = struct{}{}
	}
	return id
}

// idOf returns the id of a label set, or 0 when it is not indexed. Ids start
// at 1, so 0 can never be a valid series id.
func (ix *Index) idOf(ls labels.Labels) uint64 {
	if len(ls) == 0 {
		return 0
	}
	// Walk the shortest posting list only.
	name := ls[0].Name
	best := len(ix.postings[name][ls[0].Value])
	for _, l := range ls[1:] {
		if n := len(ix.postings[l.Name][l.Value]); n < best {
			name, best = l.Name, n
		}
	}
	value := ls[0].Value
	for _, l := range ls {
		if l.Name == name {
			value = l.Value
			break
		}
	}
	for id := range ix.postings[name][value] {
		if ix.series[id].Equal(ls) {
			return id
		}
	}
	return 0
}

// Delete removes a series and its posting entries.
func (ix *Index) Delete(id uint64) {
	ls, ok := ix.series[id]
	if !ok {
		return
	}
	for _, l := range ls {
		if ids := ix.postings[l.Name][l.Value]; ids != nil {
			delete(ids, id)
			if len(ids) == 0 {
				delete(ix.postings[l.Name], l.Value)
				if len(ix.postings[l.Name]) == 0 {
					delete(ix.postings, l.Name)
				}
			}
		}
	}
	delete(ix.series, id)
	delete(ix.all, id)
}

// Get returns the label set of a series. The bool reports whether the series
// exists.
func (ix *Index) Get(id uint64) (labels.Labels, bool) {
	ls, ok := ix.series[id]
	return ls, ok
}

// LabelNames returns every indexed label name, sorted.
func (ix *Index) LabelNames() []string {
	out := make([]string, 0, len(ix.postings))
	for name := range ix.postings {
		out = append(out, name)
	}
	sort.Strings(out)
	return out
}

// LabelValues returns every value of a label name, sorted.
func (ix *Index) LabelValues(name string) []string {
	byValue := ix.postings[name]
	out := make([]string, 0, len(byValue))
	for v := range byValue {
		out = append(out, v)
	}
	sort.Strings(out)
	return out
}

// Select returns the ids of all series matching every matcher, sorted. With no
// matcher every series is returned.
func (ix *Index) Select(matchers ...*labels.Matcher) []uint64 {
	if len(matchers) == 0 {
		return ix.All()
	}
	sets := make([][]uint64, len(matchers))
	for i, m := range matchers {
		sets[i] = ix.candidates(m)
		if len(sets[i]) == 0 {
			return nil
		}
	}
	// Intersect, starting with the smallest set to keep the work down.
	order := make([]int, len(sets))
	for i := range order {
		order[i] = i
	}
	sort.Slice(order, func(a, b int) bool { return len(sets[order[a]]) < len(sets[order[b]]) })
	result := sets[order[0]]
	for _, idx := range order[1:] {
		result = intersect(result, sets[idx])
		if len(result) == 0 {
			return nil
		}
	}
	// Verify: the posting lists filter, they do not decide.
	out := make([]uint64, 0, len(result))
	for _, id := range result {
		if matchesAll(ix.series[id], matchers) {
			out = append(out, id)
		}
	}
	return out
}

// matchesAll reports whether a label set satisfies every matcher. A missing
// label behaves like a label with an empty value, except that ="" only matches
// a label that really exists.
func matchesAll(ls labels.Labels, matchers []*labels.Matcher) bool {
	for _, m := range matchers {
		v, has := ls.Get(m.Name)
		if !has {
			if m.Type == labels.MatchEqual && m.Value == "" {
				return false
			}
			continue
		}
		if !m.Matches(v) {
			return false
		}
	}
	return true
}

// All returns the ids of every live series, sorted.
func (ix *Index) All() []uint64 {
	out := make([]uint64, 0, len(ix.all))
	for id := range ix.all {
		out = append(out, id)
	}
	sort.Slice(out, func(i, j int) bool { return out[i] < out[j] })
	return out
}

// candidates returns the ids that *may* match a single matcher, derived from
// the posting lists only.
func (ix *Index) candidates(m *labels.Matcher) []uint64 {
	byValue := ix.postings[m.Name]
	if byValue == nil {
		// Nobody carries this label name at all.
		switch m.Type {
		case labels.MatchEqual, labels.MatchRegexp:
			return nil
		default:
			return ix.All()
		}
	}
	switch m.Type {
	case labels.MatchEqual:
		ids := byValue[m.Value]
		out := make([]uint64, 0, len(ids))
		for id := range ids {
			out = append(out, id)
		}
		sort.Slice(out, func(i, j int) bool { return out[i] < out[j] })
		return out
	case labels.MatchNotEqual:
		all := ix.All()
		skip := byValue[m.Value]
		out := make([]uint64, 0, len(all))
		for _, id := range all {
			if _, found := skip[id]; !found {
				out = append(out, id)
			}
		}
		return out
	case labels.MatchRegexp, labels.MatchNotRegexp:
		var out []uint64
		for value, ids := range byValue {
			if m.Matches(value) {
				for id := range ids {
					out = append(out, id)
				}
			}
		}
		sort.Slice(out, func(i, j int) bool { return out[i] < out[j] })
		return out
	default:
		return nil
	}
}

// intersect returns the sorted intersection of two sorted slices.
func intersect(a, b []uint64) []uint64 {
	if len(a) == 0 || len(b) == 0 {
		return nil
	}
	out := make([]uint64, 0, len(a))
	i, j := 0, 0
	for i < len(a) && j < len(b) {
		switch {
		case a[i] < b[j]:
			i++
		case a[i] > b[j]:
			j++
		default:
			out = append(out, a[i])
			i++
			j++
		}
	}
	return out
}
