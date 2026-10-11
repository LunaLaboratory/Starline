package admission

import (
	"encoding/base64"
	"encoding/json"
	"errors"
	"strings"
	"testing"
)

const testEndpoint = "https://webhook.example.com/admit"

func b64(s string) string {
	return base64.StdEncoding.EncodeToString([]byte(s))
}

func newMutatingWebhook(client WebhookClient) MutatingWebhook {
	return MutatingWebhook{WebhookBase: WebhookBase{
		Name:          "test-mutator",
		Endpoint:      testEndpoint,
		FailurePolicy: FailurePolicyFail,
		Client:        client,
		Rules: []Rule{{
			APIGroups: []string{"apps"},
			Resources: []string{"deployments"},
			Verbs:     []string{"CREATE"},
			Scope:     "Namespaced",
		}},
	}}
}

func TestMutatingWebhookPatchesObject(t *testing.T) {
	fake := &FakeClient{Respond: func(endpoint string, req *AdmissionReview) *AdmissionReview {
		return &AdmissionReview{
			APIVersion: ReviewVersion,
			Kind:       "AdmissionReview",
			Response: &AdmissionResponse{
				UID:       req.Request.UID,
				Allowed:   true,
				Patch:     b64(`[{"op":"add","path":"/metadata/labels","value":{"owned":"webhook"}}]`),
				PatchType: PatchTypeJSONPatch,
			},
		}
	}}
	w := newMutatingWebhook(fake)
	attrs := testAttrs()
	out, err := w.Admit(attrs)
	if err != nil {
		t.Fatalf("Admit: %v", err)
	}
	meta := out.Object["metadata"].(map[string]any)
	labels, ok := meta["labels"].(map[string]any)
	if !ok || labels["owned"] != "webhook" {
		t.Fatalf("patch was not applied: %+v", meta)
	}
	// The original attributes must stay untouched (defensive copy).
	if _, ok := attrs.Object["metadata"].(map[string]any)["labels"]; ok {
		t.Error("input object must not be mutated")
	}
	if fake.Count(testEndpoint) != 1 {
		t.Errorf("fake saw %d requests, want 1", fake.Count(testEndpoint))
	}
	got := fake.Requests(testEndpoint)[0].Request
	if got.Resource.Resource != "deployments" || got.Operation != Create ||
		got.Namespace != "default" || got.UserInfo.Username != "alice" {
		t.Errorf("request payload wrong: %+v", got)
	}
	if got.Kind.Group != "apps" || got.Kind.Kind != "Deployment" {
		t.Errorf("request kind wrong: %+v", got.Kind)
	}
}

func TestMutatingWebhookRuleMismatchSkips(t *testing.T) {
	fake := &FakeClient{Respond: AllowAll}
	w := newMutatingWebhook(fake)

	attrs := testAttrs()
	attrs.Resource = "pods" // rule only matches deployments
	if _, err := w.Admit(attrs); err != nil {
		t.Fatalf("Admit: %v", err)
	}
	if fake.Count(testEndpoint) != 0 {
		t.Error("webhook must not be called when no rule matches")
	}

	attrs = testAttrs()
	attrs.Operation = Delete // rule only matches CREATE
	if w.Handles(Delete) {
		if _, err := w.Admit(attrs); err != nil {
			t.Fatalf("Admit: %v", err)
		}
	}
	if fake.Count(testEndpoint) != 0 {
		t.Error("webhook must not be called for DELETE")
	}

	attrs = testAttrs()
	attrs.Namespace = "" // Namespaced rule
	if _, err := w.Admit(attrs); err != nil {
		t.Fatalf("Admit: %v", err)
	}
	if fake.Count(testEndpoint) != 0 {
		t.Error("webhook must not be called for cluster scope")
	}

	attrs = testAttrs()
	attrs.APIGroup = "batch" // rule only matches apps
	if _, err := w.Admit(attrs); err != nil {
		t.Fatalf("Admit: %v", err)
	}
	if fake.Count(testEndpoint) != 0 {
		t.Error("webhook must not be called for another apiGroup")
	}
}

func TestMutatingWebhookRejects(t *testing.T) {
	fake := &FakeClient{Respond: func(endpoint string, req *AdmissionReview) *AdmissionReview {
		return &AdmissionReview{Response: &AdmissionResponse{
			UID:     req.Request.UID,
			Allowed: false,
			Reason:  "image not allowed",
		}}
	}}
	w := newMutatingWebhook(fake)
	_, err := w.Admit(testAttrs())
	if err == nil {
		t.Fatal("expected rejection")
	}
	if !IsDenied(err) || !strings.Contains(err.Error(), "image not allowed") {
		t.Errorf("unexpected error: %v", err)
	}
}

func TestFailurePolicyFailVsIgnore(t *testing.T) {
	fake := &FakeClient{Respond: AllowAll}

	w := newMutatingWebhook(fake)
	w.FailurePolicy = FailurePolicyFail
	fake.Err = errors.New("connection refused")
	if _, err := w.Admit(testAttrs()); err == nil {
		t.Error("Fail policy must surface the transport error")
	}

	w.FailurePolicy = FailurePolicyIgnore
	out, err := w.Admit(testAttrs())
	if err != nil {
		t.Errorf("Ignore policy must let the request through, got %v", err)
	}
	if len(out.Object) == 0 {
		t.Error("Ignore policy must return the original object")
	}

	fake.Err = nil // validation path
	v := ValidatingWebhook{WebhookBase: w.WebhookBase}
	v.FailurePolicy = FailurePolicyFail
	fake.Err = errors.New("connection refused")
	if err := v.Validate(testAttrs()); err == nil {
		t.Error("Fail policy must surface the transport error (validate)")
	}
	fake.Err = nil
	v.FailurePolicy = FailurePolicyIgnore
	if err := v.Validate(testAttrs()); err != nil {
		t.Errorf("Ignore policy must pass, got %v", err)
	}
}

func TestWebhookUIDMismatch(t *testing.T) {
	fake := &FakeClient{Respond: func(endpoint string, req *AdmissionReview) *AdmissionReview {
		return &AdmissionReview{Response: &AdmissionResponse{UID: "other", Allowed: true}}
	}}
	w := newMutatingWebhook(fake)
	if _, err := w.Admit(testAttrs()); err == nil {
		t.Error("uid mismatch must be an error")
	}
}

func TestWebhookNoResponse(t *testing.T) {
	fake := &FakeClient{Respond: AllowAll}
	fake.Respond = func(string, *AdmissionReview) *AdmissionReview { return nil }
	w := newMutatingWebhook(fake)
	if _, err := w.Admit(testAttrs()); err == nil {
		t.Error("missing response must be an error")
	}
}

func TestWebhookNilClient(t *testing.T) {
	w := newMutatingWebhook(nil)
	if _, err := w.Admit(testAttrs()); err == nil {
		t.Error("nil client must fail under Fail policy")
	}
	w.FailurePolicy = FailurePolicyIgnore
	if _, err := w.Admit(testAttrs()); err != nil {
		t.Errorf("nil client under Ignore policy: %v", err)
	}
}
func TestValidatingWebhook(t *testing.T) {
	deny := &FakeClient{Respond: func(endpoint string, req *AdmissionReview) *AdmissionReview {
		return &AdmissionReview{Response: &AdmissionResponse{
			UID:     req.Request.UID,
			Allowed: req.Request.Namespace != "forbidden",
			Reason:  "namespace is forbidden",
		}}
	}}
	v := ValidatingWebhook{WebhookBase: WebhookBase{
		Name:          "test-validator",
		Endpoint:      testEndpoint,
		FailurePolicy: FailurePolicyFail,
		Client:        deny,
		Rules:         []Rule{{APIGroups: []string{"*"}, Resources: []string{"*"}, Verbs: []string{"*"}, Scope: "*"}},
	}}
	if err := v.Validate(testAttrs()); err != nil {
		t.Fatalf("Validate default ns: %v", err)
	}
	attrs := testAttrs()
	attrs.Namespace = "forbidden"
	err := v.Validate(attrs)
	if err == nil || !IsDenied(err) {
		t.Fatalf("forbidden namespace must be denied, got %v", err)
	}
}

func TestNewRequestShape(t *testing.T) {
	review := NewRequest("uid-1", testAttrs())
	if review.APIVersion != ReviewVersion || review.Kind != "AdmissionReview" {
		t.Errorf("envelope wrong: %+v", review)
	}
	blob, err := json.Marshal(review)
	if err != nil {
		t.Fatal(err)
	}
	// The JSON shape must use the documented field names.
	for _, want := range []string{`"apiVersion":"admission.k8s.io/v1"`, `"kind":"AdmissionReview"`,
		`"resource":"deployments"`, `"operation":"CREATE"`, `"username":"alice"`} {
		if !strings.Contains(string(blob), want) {
			t.Errorf("marshaled review missing %s: %s", want, blob)
		}
	}
}
