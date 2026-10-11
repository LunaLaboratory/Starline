# STATUS

Prototype status for `grafana-clean`. Updated as the work happens; newest entries
at the top.

## Snapshot

| Item | Value |
| --- | --- |
| State | prototype, complete against its own scope |
| Go | 1.27 (toolchain go1.27.0 windows/amd64 verified) |
| Dependencies | none (standard library only) |
| `go build ./...` | pass |
| `go vet ./...` | pass |
| `gofmt -l .` | clean |
| `go test ./...` | pass (all four internal packages) |
| `go test -race ./...` | not run: this environment has no C toolchain, so cgo is unavailable |
| License | Apache-2.0 |
| Task | GRA-B1 (OSS5 Wave 2 clean-room rewrite) |

## Verified

- DataFrame: coercion table for all four target types with boundary inputs,
  JSON round trips, missing value handling, stable null-last sorting, group by
  with six aggregations and deterministic group ordering, atomic row append,
  validation order.
- RBAC: scope grammar and matching table, wildcards at every level, deny
  precedence inside a role and across roles, unknown role assignment, decision
  table over viewer/editor/admin.
- Alert: full state machine, exact `for` boundary, `for == 0`, all gap and error
  policies, stale series, per label set instances, event recording, notifier
  delivery and error propagation.
- Data source: inclusive window queries, label filtering, response validation
  table, registry, frame copy semantics, cancelled context.
- CLI: `go run ./examples/alerteval` replays `testdata/frames.json` through the
  four rules in `testdata/rules.json` and emits seven events across
  `pending -> alerting -> resolved -> nodata` transitions; `-out` writes a JSON
  report.

## Not verified (no attempt made)

- Caching or benchmarks; nothing is warmed, so there is nothing to report.
- Go versions other than 1.27.0. Only the 1.27 language version is declared.
- API backward compatibility. This is a prototype.
- Any Grafana interop beyond documented behaviour.

## Known gaps

- No field configuration registry (no display, units or overrides).
- No alert evaluation timeout or panic recovery.
- No retention policy for instances; `Engine` accumulates them.
- No expression pipeline, only direct threshold comparison.
- No persistence, HTTP, transports, scheduling or authentication.

## Next steps when scope grows

1. Decide whether to add a `FieldConfig`/display registry; the frame model is
   ready for it but it is not needed by the engine.
2. If the frames ever grow past memory, introduce a chunked source first and
   keep `DataFrame` as the in-memory unit.
3. If notifications are needed, implement `Notifier` in a consumer project:
   the interface is the contract, this package deliberately ships no transport.
4. Keep the license posture: new code here stays Apache-2.0 and independent.
