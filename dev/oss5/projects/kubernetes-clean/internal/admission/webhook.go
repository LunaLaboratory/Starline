package admission

import (
	"bytes"
	"context"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"net/http"
	"strings"
	"sync/atomic"
	"time"
)

// ReviewVersion is the admission.k8s.io version spoken by this package.
const ReviewVersion = "admission.k8s.io/v1"

// PatchTypeJSONPatch is the patch type of RFC 6902 responses.
const PatchTypeJSONPatch = "JSONPatch"

// AdmissionReview is the request/response envelope of an admission
// webhook. Field names follow the public admission.k8s.io/v1 schema.
type AdmissionReview struct {
	APIVersion string             `json:"apiVersion,omitempty"`
	Kind       string             `json:"kind,omitempty"`
	Request    *AdmissionRequest  `json:"request,omitempty"`
	Response   *AdmissionResponse `json:"response,omitempty"`
}

// AdmissionRequest is the "request" member of a review.
type AdmissionRequest struct {
	UID       string               `json:"uid"`
	Kind      GroupVersionKind     `json:"kind"`
	Resource  GroupVersionResource `json:"resource"`
	Name      string               `json:"name,omitempty"`
	Namespace string               `json:"namespace,omitempty"`
	Operation Operation            `json:"operation"`
	UserInfo  UserInfo             `json:"userInfo"`
	Object    map[string]any       `json:"object,omitempty"`
	OldObject map[string]any       `json:"oldObject,omitempty"`
}

// GroupVersionKind identifies the kind being admitted.
type GroupVersionKind struct {
	Group   string `json:"group"`
	Version string `json:"version"`
	Kind    string `json:"kind"`
}

// GroupVersionResource identifies the resource being admitted.
type GroupVersionResource struct {
	Group    string `json:"group"`
	Version  string `json:"version"`
	Resource string `json:"resource"`
}

// UserInfo is the authenticated sender of the request.
type UserInfo struct {
	Username string   `json:"username"`
	Groups   []string `json:"groups,omitempty"`
}

// AdmissionResponse is the "response" member of a review.
type AdmissionResponse struct {
	UID     string `json:"uid"`
	Allowed bool   `json:"allowed"`
	// Patch is a base64-encoded RFC 6902 JSON Patch (mutating webhooks).
	Patch     string `json:"patch,omitempty"`
	PatchType string `json:"patchType,omitempty"`
	// Reason explains a rejection and is safe to surface to clients.
	Reason string `json:"reason,omitempty"`
}

// NewRequest builds an AdmissionReview request from attributes.
func NewRequest(uid string, a Attributes) *AdmissionReview {
	return &AdmissionReview{
		APIVersion: ReviewVersion,
		Kind:       "AdmissionReview",
		Request: &AdmissionRequest{
			UID: uid,
			Kind: GroupVersionKind{
				Group:   a.APIGroup,
				Version: a.APIVersion,
				Kind:    a.Kind,
			},
			Resource: GroupVersionResource{
				Group:    a.APIGroup,
				Version:  a.APIVersion,
				Resource: a.Resource,
			},
			Name:      a.Name,
			Namespace: a.Namespace,
			Operation: a.Operation,
			UserInfo:  UserInfo{Username: a.User},
			Object:    a.Object,
			OldObject: a.OldObject,
		},
	}
}

// WebhookClient delivers one AdmissionReview to a remote endpoint and
// returns the response. Implementations must enforce their own timeouts;
// context cancellation must abort in-flight calls.
type WebhookClient interface {
	SendReview(ctx context.Context, endpoint string, review *AdmissionReview) (*AdmissionReview, error)
}

// HTTPClient POSTs reviews as JSON over HTTP(S).
type HTTPClient struct {
	// Timeout bounds each request.
	Timeout time.Duration
	// Client is the underlying HTTP client. When nil a default client is
	// used with the configured Timeout.
	Client *http.Client
}

// NewHTTPClient returns a WebhookClient that POSTs JSON with a per-request
// timeout.
func NewHTTPClient(timeout time.Duration) WebhookClient {
	return &HTTPClient{
		Timeout: timeout,
		Client:  &http.Client{Timeout: timeout},
	}
}

// SendReview implements WebhookClient.
func (c *HTTPClient) SendReview(ctx context.Context, endpoint string, review *AdmissionReview) (*AdmissionReview, error) {
	body, err := json.Marshal(review)
	if err != nil {
		return nil, fmt.Errorf("admission: marshal review: %w", err)
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, endpoint, bytes.NewReader(body))
	if err != nil {
		return nil, fmt.Errorf("admission: build request: %w", err)
	}
	req.Header.Set("Content-Type", "application/json")
	client := c.Client
	if client == nil {
		client = &http.Client{Timeout: c.Timeout}
	}
	resp, err := client.Do(req)
	if err != nil {
		return nil, fmt.Errorf("admission: post review: %w", err)
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("admission: webhook status %d", resp.StatusCode)
	}
	var out AdmissionReview
	if err := json.NewDecoder(resp.Body).Decode(&out); err != nil {
		return nil, fmt.Errorf("admission: decode review: %w", err)
	}
	return &out, nil
}

// FailurePolicy decides what happens when a webhook cannot be reached.
type FailurePolicy string

// Failure policies.
const (
	// FailurePolicyFail rejects the request when the webhook errors.
	FailurePolicyFail FailurePolicy = "Fail"
	// FailurePolicyIgnore lets the request through when the webhook
	// errors.
	FailurePolicyIgnore FailurePolicy = "Ignore"
)

// Rule is a webhook interception rule. Empty lists never match. Verbs are
// compared case-insensitively against CREATE/UPDATE/DELETE.
type Rule struct {
	APIGroups []string
	Resources []string
	Verbs     []string
	// Scope is "*", "Namespaced" or "Cluster".
	Scope string
}

func (r Rule) matches(a Attributes) bool {
	return listMatches(r.APIGroups, a.APIGroup) &&
		listMatches(r.Resources, a.Resource) &&
		verbsMatch(r.Verbs, a.Operation) &&
		scopeMatches(r.Scope, a.Namespace)
}

func scopeMatches(scope, namespace string) bool {
	switch strings.ToLower(scope) {
	case "", "*":
		return true
	case "namespaced":
		return namespace != ""
	case "cluster":
		return namespace == ""
	}
	return false
}

func listMatches(list []string, want string) bool {
	if len(list) == 0 {
		return false
	}
	for _, v := range list {
		if v == "*" || v == want {
			return true
		}
	}
	return false
}

func verbsMatch(list []string, op Operation) bool {
	for _, v := range list {
		if v == "*" || strings.EqualFold(v, string(op)) {
			return true
		}
	}
	return false
}

// WebhookBase holds the configuration shared by mutating and validating
// webhooks.
type WebhookBase struct {
	// Name is used in error messages.
	Name string
	// Endpoint is the absolute URL of the webhook service.
	Endpoint string
	// Rules decide which requests reach the webhook. Empty = never.
	Rules []Rule
	// FailurePolicy governs unreachable-webhook behavior.
	FailurePolicy FailurePolicy
	// Client delivers the review. Required.
	Client WebhookClient
}

func (w WebhookBase) matches(a Attributes) bool {
	for _, r := range w.Rules {
		if r.matches(a) {
			return true
		}
	}
	return false
}

// call sends the review and applies the failure policy. It returns
// (response, error). A nil response with a nil error means "ignore this
// request" (no rule matched, or ignored failure).
func (w WebhookBase) call(a Attributes) (*AdmissionResponse, error) {
	if !w.matches(a) {
		return nil, nil
	}
	if w.Client == nil {
		if w.FailurePolicy == FailurePolicyIgnore {
			return nil, nil
		}
		return nil, errNilClient
	}
	review := NewRequest(newUID(), a)
	resp, err := w.Client.SendReview(withContext(a).Ctx, w.Endpoint, review)
	if err != nil {
		if w.FailurePolicy == FailurePolicyIgnore {
			return nil, nil
		}
		return nil, fmt.Errorf("admission: webhook %q: %w", w.Name, err)
	}
	if resp == nil || resp.Response == nil {
		return nil, fmt.Errorf("admission: webhook %q returned no response", w.Name)
	}
	if resp.Response.UID != review.Request.UID {
		return nil, fmt.Errorf("admission: webhook %q response uid %q != request uid %q",
			w.Name, resp.Response.UID, review.Request.UID)
	}
	return resp.Response, nil
}

// MutatingWebhook calls a remote mutating webhook and applies its patch.
type MutatingWebhook struct {
	WebhookBase
}

// Handles implements MutationInterface. Verb-level matching happens here;
// the full rule match (group/resource/scope) happens in call.
func (w MutatingWebhook) Handles(op Operation) bool {
	for _, r := range w.Rules {
		if verbsMatch(r.Verbs, op) {
			return true
		}
	}
	return false
}

// Admit implements MutationInterface.
func (w MutatingWebhook) Admit(a Attributes) (Attributes, error) {
	resp, err := w.call(a)
	if err != nil {
		return a, err
	}
	if resp == nil {
		return a, nil
	}
	if !resp.Allowed {
		return a, Deny(fmt.Sprintf("webhook %q rejected: %s", w.Name, resp.Reason))
	}
	if resp.Patch == "" {
		return a, nil
	}
	patch, err := base64.StdEncoding.DecodeString(resp.Patch)
	if err != nil {
		return a, fmt.Errorf("admission: webhook %q: bad patch encoding: %w", w.Name, err)
	}
	if resp.PatchType != "" && resp.PatchType != PatchTypeJSONPatch {
		return a, fmt.Errorf("admission: webhook %q: unsupported patchType %q", w.Name, resp.PatchType)
	}
	obj := a.Object
	if obj == nil {
		obj = map[string]any{}
	}
	patched, _, err := ApplyJSONPatch(obj, patch)
	if err != nil {
		return a, fmt.Errorf("admission: webhook %q: %w", w.Name, err)
	}
	a.Object = patched
	return a, nil
}

// ValidatingWebhook calls a remote validating webhook.
type ValidatingWebhook struct {
	WebhookBase
}

// Handles implements ValidationInterface.
func (w ValidatingWebhook) Handles(op Operation) bool {
	for _, r := range w.Rules {
		if verbsMatch(r.Verbs, op) {
			return true
		}
	}
	return false
}

// Validate implements ValidationInterface.
func (w ValidatingWebhook) Validate(a Attributes) error {
	resp, err := w.call(a)
	if err != nil {
		return err
	}
	if resp == nil || resp.Allowed {
		return nil
	}
	return Deny(fmt.Sprintf("webhook %q rejected: %s", w.Name, resp.Reason))
}

// uidCounter generates request UIDs without pulling in a UUID package.
var uidCounter atomic.Uint64

func newUID() string {
	return fmt.Sprintf("kub-%08d", uidCounter.Add(1))
}
