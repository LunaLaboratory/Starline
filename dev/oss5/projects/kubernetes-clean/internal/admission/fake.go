package admission

import (
	"context"
	"sync"
)

// FakeClient is a programmable WebhookClient. It records every request per
// endpoint and answers with canned responses, so tests and examples can
// exercise the whole admission stack without a network.
//
// The zero value answers nothing; set Respond before use.
type FakeClient struct {
	// Respond builds the response for a request. Returning nil makes the
	// client fail as if the endpoint were unreachable.
	Respond func(endpoint string, req *AdmissionReview) *AdmissionReview
	// Err, when set, is returned instead of calling Respond.
	Err error

	mu       sync.Mutex
	requests map[string][]*AdmissionReview
}

// SendReview implements WebhookClient.
func (f *FakeClient) SendReview(_ context.Context, endpoint string, review *AdmissionReview) (*AdmissionReview, error) {
	f.mu.Lock()
	if f.requests == nil {
		f.requests = map[string][]*AdmissionReview{}
	}
	f.requests[endpoint] = append(f.requests[endpoint], review)
	f.mu.Unlock()

	if f.Err != nil {
		return nil, f.Err
	}
	if f.Respond == nil {
		return nil, nil
	}
	return f.Respond(endpoint, review), nil
}

// Requests returns the reviews received at endpoint, oldest first.
func (f *FakeClient) Requests(endpoint string) []*AdmissionReview {
	f.mu.Lock()
	defer f.mu.Unlock()
	out := make([]*AdmissionReview, len(f.requests[endpoint]))
	copy(out, f.requests[endpoint])
	return out
}

// Count returns how many reviews endpoint received.
func (f *FakeClient) Count(endpoint string) int {
	f.mu.Lock()
	defer f.mu.Unlock()
	return len(f.requests[endpoint])
}

// AllowAll is a Respond function that allows every request, echoing the
// request UID as a real webhook must.
func AllowAll(_ string, req *AdmissionReview) *AdmissionReview {
	return &AdmissionReview{
		APIVersion: ReviewVersion,
		Kind:       "AdmissionReview",
		Response:   &AdmissionResponse{UID: req.Request.UID, Allowed: true},
	}
}
