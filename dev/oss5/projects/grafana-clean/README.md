# grafana-clean

An original, clean-room Go implementation of the four Grafana concepts that a
dashboard and alerting platform cannot do without: a typed columnar frame model,
a role based permission evaluator, an alerting state machine and a data source
abstraction.

- Language: **Go 1.27** (standard library only, no third-party dependencies)
- License: **Apache-2.0**, see [LICENSE](LICENSE)

## Independent implementation

**This project is not derived from Grafana and contains no Grafana code.**

Upstream Grafana (`github.com/grafana/grafana`) is licensed
**AGPL-3.0-only**. Its copyleft (sections 4, 5 and especially 13, the network
use clause) applies to derivative works that are statically linked, embedded or
otherwise combined into a single program. To keep the result compatible with
proprietary and permissively licensed products, this project was written from
the ground up:

- Only **public concepts and documented behaviour** were used as input, chiefly
  the analysis in `projects/software/oss5/reports/GRA-A1-analysis.md` (its sections "3.3 RBAC",
  "3.2 ngalert" and "9. Clean-room rewrite candidates").
- No source file, function body, comment block or data structure was copied,
  translated or mechanically derived from the upstream repository, the Apache-2.0
  `packages/grafana-data` npm package, or any other Grafana artifact.
- Every identifier, test vector and algorithm here was written for this
  repository. Where a behaviour is described in public documentation, it is
  re-implemented against the documented semantics, not against the source.
- Our own code is licensed **Apache-2.0** so that downstream users are not
  exposed to AGPL obligations. Anyone who wants the upstream project should use
  the upstream project, which is a complete product and not a library.

The pillars above are the reason this code exists at all: it is small enough to
read in an afternoon, it has no dependencies, and it can be embedded in any
project without license negotiation.

## What is here

| Package | What it gives you |
| --- | --- |
| `internal/dataframe` | `DataFrame` = named `Field`s of typed values (`number`, `string`, `bool`, `time`), nulls, row append, sort, group by aggregations and JSON |
| `internal/rbac` | `kind:attribute:identifier` scopes with wildcards, roles as grant/deny pairs, and an `Evaluator` with `Can` / `CanAction` |
| `internal/alert` | The `Normal/Pending/Alerting/NoData/Error` state machine, `for` grace period, gap policies and a `Notifier` interface |
| `internal/datasource` | The `DataSource` interface (`Query` -> `DataFrame`), an in-memory source and response validation (time window, label matchers, row limit) |
| `examples/alerteval` | A CLI that reads rules and a fixture frame, replays them and prints instances and events |

The data model, the permission model and the alert conditions are deliberately
small. They are meant to be the foundation of a bespoke monitoring or reporting
tool, not a drop-in Grafana replacement.

## Requirements

- Go 1.27 or newer (`go.mod` requires `go 1.27`).
- Nothing else. The module has no dependencies outside the standard library.

## Build and test

```console
$ go build ./...
$ go vet ./...
$ go test ./...
```

`go test -race ./...` is not used: this environment has no C toolchain, so cgo
cannot be enabled for the race detector. Run it in an environment that has gcc
if you change anything that could share a goroutine.

The tests are table driven and cover:

- field conversion tables (normal, abnormal and boundary inputs for every
  target type, including `""`, `"nan"`, `"1e400"` and out of range values),
- RBAC decision tables (wildcards at every level, deny precedence, unknown and
  unassigned roles, malformed scopes),
- alert transition tables (`Normal -> Pending -> Alerting -> Normal`, exact
  `for` boundaries, `NoData`, every gap and error policy, stale series),
- data source queries and the validation of their responses.

## Using it as a library

```go
host, err := dataframe.NewField("host", dataframe.FieldTypeString, "web-1", "web-2")
if err != nil {
    return err
}
value, err := dataframe.NewField("value", dataframe.FieldTypeNumber, 0.35, 0.91)
if err != nil {
    return err
}
frame, err := dataframe.NewDataFrame("cpu", host, value)
if err != nil {
    return err
}

rows, err := frame.GroupBy([]string{"host"}, []dataframe.Aggregation{
    {Func: dataframe.AggMax, Field: "value", As: "peak"},
})
if err != nil {
    return err
}
```

```go
registry, _ := rbac.NewRBAC(rbac.DefaultRoles()...)
evaluator := rbac.NewEvaluator(registry)
_ = evaluator.Assign("editor")
allowed := evaluator.Can("dashboards:write")           // true
allowed = evaluator.Can("datasources:delete")           // false, editor denies deletes
allowed = evaluator.CanAction("write", "dashboards:uid:9") // instance level check
```

```go
rule := alert.Rule{
    Name: "cpu-high",
    Condition: alert.Condition{
        Field:      "value",
        Reducer:    alert.ReduceLast,
        Comparator: alert.CmpGT, // or gt, gte, lt, lte, eq, ne
        Threshold:  0.8,
    },
    For: time.Minute,
}
engine, err := alert.NewEngine(rule, myNotifier)
if err != nil {
    return err
}
events, err := engine.Evaluate(ctx, frame, time.Now().UTC())
```

## The example CLI

`examples/alerteval` ties the pieces together. It reads
`testdata/rules.json` and `testdata/frames.json`, builds an in-memory data source
per frame, replays the distinct timestamps of the frame and evaluates every rule:

```console
$ go run ./examples/alerteval
grafana-clean alert evaluation
rules:  testdata/rules.json
frames: testdata/frames.json

    event: fired cpu-high-web-1 instance="host=web-1,severity=page,team=infra"
           state=pending->alerting value=0.93 at=2026-10-11T09:03:00Z
...
```

`-out report.json` writes the same run as JSON, which is handy for golden-file
tests.

## Limits

Read this before you plan work on top of it.

1. **Prototype grade.** The API is stable enough for experiments and for
   spawning a real implementation, but it is not battle hardened, not
   benchmarked and has no compatibility promise.
2. **Frames are in memory.** No persistence, no streaming, no chunked
   evaluation. A frame is held entirely in `[]any`.
3. **Alerts are evaluated step by step, not scheduled.** There is no clock, no
   timer and no jitter: the caller drives the engine with a frame and a
   timestamp, exactly like `Engine.Evaluate` shows.
4. **The alert reducer set is small**: last, avg, min, max, sum, count. There is
   no expression pipeline (upstream `pkg/expr` reduce/math/resample nodes).
5. **Only equality label matchers.** No regex or negative matching in queries.
6. **No transports.** The `Notifier` interface is defined but the project ships
   no webhook, mail or chat implementation; the example prints to stdout.
7. **No TLS, no HTTP, no auth.** There is no server, no token handling and no
   secret management.
8. **RBAC is a single, flat evaluator.** There is no organisation hierarchy, no
   team inheritance, no resource resolvers and no storage.

## Non-goals

These are deliberately absent and are not planned for this repository:

- Panels, dashboards, schema migration or any visual layer.
- Data source proxies, plugin hosts, gRPC or the Grafana plugin protocol.
- The expression / query language DAG.
- Storage backends, databases, migrations, caching.
- Multi-tenancy, SAML/OAuth/LDAP, secret storage.
- Horizontal scaling, scheduling, high availability.

If you need those, start from the upstream Grafana (AGPL-3.0-only) or design a
service boundary around it; do not grow them here, because this project exists
precisely to stay small, readable and permissively licensed.

## Layout

```
go.mod                     module example.com/grafana-clean, Go 1.27
LICENSE                    Apache-2.0
SPEC.md                    design decisions, semantics, algorithms
STATUS.md                  what is verified and what is not
CHANGELOG.md               what changed, newest first
internal/dataframe/        Field, DataFrame, coercion, sort, group by, JSON
internal/rbac/             scopes, permissions, roles, registry, evaluator
internal/alert/            states, conditions, rules, engine, events, notifier
internal/datasource/       DataSource, MemorySource, Registry, Validate
examples/alerteval/        the CLI that replays a fixture
testdata/                  rules.json and frames.json for the CLI
```

## License

Apache-2.0. See [LICENSE](LICENSE). Upstream Grafana is AGPL-3.0-only; this
project shares no code with it.
