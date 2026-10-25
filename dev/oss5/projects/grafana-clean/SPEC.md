# SPEC - grafana-clean

This document records what the implementation does, why it does it that way and
where its boundaries are. It is the reference for reviewers and for the next
person who has to change this code.

## 1. Provenance and independence

Upstream Grafana is AGPL-3.0-only. Combining AGPL code into a product makes that
product a derivative work under sections 4 and 5, and offering a modified
version over a network triggers the source provision duty of section 13. This
project exists to avoid that exposure for the concepts it re-implements.

- Inputs used: public documentation, the published behaviour of a query and
  alerting pipeline, and the license analysis in
  `projects/software/oss5/reports/GRA-A1-analysis.md` (sections 3.2 ngalert, 3.3 accesscontrol
  and the clean-room candidate list).
- **No code was taken from upstream.** No file was read for transcription, and
  no identifier, algorithm or data structure was copied from Grafana, from the
  Apache-2.0 `packages/grafana-data` npm package or from any other artifact.
- Every concept was re-designed against its public semantics. The result is
  smaller, dependency free and Apache-2.0, so downstream users never inherit
  AGPL obligations from this code.
- Concretely: `Field`, `DataFrame`, `Aggregation`, `Scope`, `Permission`, `Role`,
  `Evaluator`, `State`, `Condition`, `Rule`, `Engine`, `Event`, `Query`,
  `DataSource` and `MemorySource` are all original names created here.

The Apache-2.0 packages that upstream publishes (for example
`packages/grafana-data`) could be consumed directly under their own license.
That path was not chosen here because the goal was a Go implementation of the
*concepts* for embedding, with no npm dependency and no license audit trail.

## 2. Scope

Implemented, and tested:

| Area | Included |
| --- | --- |
| DataFrame | four field types, missing values, coercion, row append, stable sort, group by with six aggregations, JSON |
| RBAC | `kind:attribute:identifier` scopes, three level wildcards, grants and denies per role, registry, evaluator |
| Alert | five states, `for` grace period, threshold conditions with six comparators, six reducers, gap and error policies, events, notifier interface |
| Data source | `DataSource` interface, in-memory source, query, response validation, registry |

Deliberately not implemented (see README for the full non-goal list):

- Any expression pipeline (reduce/math/resample/threshold DAG nodes).
- Persistence, state history, annotation and label stores.
- Scheduling, timers, retries, jitter, backtesting.
- Dashboards, panels, field configuration and display options.
- HTTP, gRPC, plugins, transports, authentication.
- Regex or negative label matchers, multi-tenant hierarchies.

## 3. Design decisions

### 3.1 One module, four internal packages, no dependencies

The module path is `example.com/grafana-clean` and every package is under
`internal/`, so the API surface is exactly what this repository uses. The
standard library only rule keeps `go.mod` to two lines, removes supply-chain
audit work and makes vendoring trivial. It also forces the honest choices: for
example, sorting is `sort.SliceStable` rather than a fast sort dependency.

### 3.2 Values are `any` with a canonical storage form

`Field.Values` is `[]any` so that a frame can be built from heterogeneous input
(JSON decoding, CSV rows, hand-made fixtures) without losing the ability to hold
nulls. Each field type has exactly one canonical Go form, applied by
`dataframe.NewField`, `dataframe.Coerce` and the JSON decoder:

| Field type | Canonical Go form |
| --- | --- |
| `number` | `float64` |
| `string` | `string` |
| `bool` | `bool` |
| `time` | `time.Time` |

Accessors (`Number`, `Text`, `Logical`, `Timestamp`) are forgiving rather than
strict: they read the canonical form and, when the field was built by hand, they
coerce the value with the same rules `Coerce` uses. A value that cannot be read
returns an error wrapping `ErrNotConvertible`; a null returns `ErrMissingValue`;
an out of range index returns `ErrIndexOutOfRange`. Forgiving accessors were
chosen over strict ones because the alternative is silent zero values, which is
the worse failure mode for an alerting system, and any hand-built frame is
validated by `NewDataFrame` anyway.

### 3.3 A null is a null, and NaN is a null

There is one missing representation: a `nil` entry in `Values`. Coercion maps
"obviously missing" inputs onto it: `nil`, a `float64` NaN, and a string that is
empty or `nan` (case insensitive, after trimming ASCII whitespace). Numbers are
therefore never silently wrong: a blank cell in a CSV becomes null, not 0.

`NaN` in a *number* field additionally behaves as null in every conversion, so a
frame never carries a half missing value that sorts unpredictably. Only
`+Inf` and `-Inf` are preserved, serialised as `"+Inf"` and `"-Inf"` in JSON so
that they survive a round trip.

### 3.4 Numbers to strings never lose integer precision

`FormatFloat` prints integral values that fit an `int64` as plain digits, so
`1700000000000` does not become `1.7e+12`. Everything else uses the shortest
form that round trips (`strconv.FormatFloat(f, 'g', -1, 64)`).

### 3.5 Time interpretation is explicit

Numeric timestamps are Unix **milliseconds**, which is the convention of the
query APIs this model is shaped after. Strings are parsed with
`time.RFC3339Nano`, then `time.RFC3339`, then date, date+time and SQL layouts.
Nothing is locale dependent and every parsed time is normalised to UTC.

### 3.6 Sort puts nulls last and is stable

`DataFrame.SortBy` orders missing values last in both directions and is stable,
so a second sort by the same key cannot reorder equal keys. Sorting rewrites
only the presentation order of the frame; row identity is the index, not a
primary key.

### 3.7 Group by is deterministic

`GroupBy` emits groups ordered by the group key rendered from the key columns in
the requested order, so the output is reproducible without an `ORDER BY`.
Aggregations:

| Func | Result | Missing values |
| --- | --- | --- |
| `sum`, `avg`, `min`, `max` | `number` | skipped; all missing -> null |
| `count` | `number` | counts non-null values only |
| `last` | input type | returns the last value as is |

A non numeric column in a numeric aggregation is an error, never a zero.

## 4. RBAC semantics

### 4.1 Scope grammar

A scope is `kind:attribute:identifier`:

```
scope      := "*" | kind [ ":" attribute [ ":" identifier ] ]
kind       := 1*chars without ':'
attribute  := 1*chars without ':'
identifier := 1*chars, may itself contain ':'
```

- `"*"` is the full wildcard: kind, attribute and identifier all match.
- A wildcard in the attribute position makes the identifier a wildcard too, so
  `"dashboards:*"` covers `"dashboards:read"` **and** `"dashboards:uid:abc"`.
  This is the one place where a segment implies the next one: writing a
  wildcard means "everything under here".
- `"dashboards:uid:*"` keeps the attribute and wildcards only the identifier.
- Everything after the second colon belongs to the identifier, so
  `"dashboards:uid:folder:child"` has the identifier `"folder:child"`. That is
  what makes identifiers of the `resource:id` form expressible without escaping.
- Segments must not be empty. `""`, `":"`, `"a::b"` and `"a: "` are rejected with
  an error wrapping `ErrInvalidScope`.
- `"dashboards"` (a bare kind) has an empty attribute and identifier, and only
  ever matches an equally bare request.

### 4.2 Matching

`Scope.Covers(want)` returns true when every level of the granted scope matches
the requested level, exactly or by wildcard. Matching is prefix shaped, so a
narrow grant never satisfies a wide request:

| Grant | Request | Result |
| --- | --- | --- |
| `"*"` | anything | true |
| `"dashboards:*"` | `"dashboards:read"` | true |
| `"dashboards:*"` | `"dashboards:uid:9"` | true |
| `"dashboards:read"` | `"dashboards:read"` | true |
| `"dashboards:read"` | `"dashboards:write"` | false |
| `"dashboards:read"` | `"dashboards:uid:9"` | false (identifier mismatch) |
| `"dashboards:uid:9"` | `"dashboards:read"` | false (attribute mismatch) |
| `"folders:*"` | `"dashboards:read"` | false |

### 4.3 Actions and permissions

A `Permission` is an `Action` plus a scope. An action is a free-form string;
`read`, `write`, `delete` and `admin` are convenience constants, and `"*"` is a
wildcard action. A permission covers a request when

1. its action equals the requested action, or is `"*"`, **and**
2. its scope covers the requested scope.

The two entry points differ in where the action comes from:

- `Evaluator.Can("datasources:read")` takes the action from the attribute
  slot of the scope. That matches the way resource level scopes are written.
- `Evaluator.CanAction("write", "dashboards:uid:9")` takes the action
  separately, which is what instance level checks need: an instance scope names
  a resource and an identifier, not an action.

`Evaluator.Allows` is the same decision with the parse error surfaced.

### 4.4 Deny precedence

**A denial wins over a grant, and only within the role that carries it.**

Each denial has to *cover* the requested scope, exactly like a grant. Therefore:

- A role that grants `read` on `"dashboards:*"` and denies `read` on
  `"dashboards:uid:secret"` allows read on every dashboard except that one.
- A role that denies `"dashboards:*"` removes every dashboard permission of
  that role.
- Role A granting and role B denying the same permission leaves it **granted**.
  Roles are self describing policy statements, so a subject with many roles
  cannot be surprised by an unrelated role's refusal. A deployment that needs a
  global block adds the deny to the roles that would otherwise grant it (or
  gives the subject only roles that deny).

This is a design decision, documented here because it is the single most
surprising choice in the package. `Role.Allows` and the evaluator tests lock it
in.

### 4.5 Registry and evaluator

`RBAC` is a name to role registry that rejects duplicate names, invalid roles and
unknown lookups. `Evaluator` holds the set of assigned role names and resolves
them through the registry; an unknown name is rejected at assignment time
(`ErrUnknownRole`) and no role of a rejected call is applied, so a typo cannot
silently grant half a role set. An evaluator without a registry denies
everything.

## 5. Alert semantics

### 5.1 States

| State | Meaning | Fires? |
| --- | --- | --- |
| `normal` | the condition is false, or the frame is absent under a "normal" gap policy | no |
| `pending` | the condition is true but for less than `for` | no |
| `alerting` | the condition has been true for at least `for` | yes |
| `nodata` | the frame gave no usable value under an "alerting" gap policy | yes |
| `error` | the condition could not be evaluated under an "alerting" error policy | yes |

`recovering` exists upstream as a "was firing, will keep firing" state. It is
**not** modelled here: it is a display concern of a `keepFiringFor` window that
this engine does not implement, and its absence does not change any decision
the engine makes. This is the reason `ParseState("recovering")` fails.

### 5.2 One instance per label set

An instance is identified by the labels of the frame row merged over the labels
of the rule, rendered as a stable `name=value` list sorted by name. Row labels
win over rule labels, so a series can override a rule label. A frame with no
label column and a rule with no labels produces exactly one instance.

The value column is `Condition.Field` when set, otherwise the first `number`
field, otherwise the first `string` field whose values all read as numbers. A
value that cannot be read as a number fails the evaluation with an error rather
than being silently skipped.

### 5.3 Transition table

Let `true` mean "the reduced value satisfies the comparison". Every time the
engine runs, each instance moves to exactly one target state:

| Current | Input | Target |
| --- | --- | --- |
| any | `true`, elapsed since `pending` `< for` | `pending` |
| any | `true`, elapsed `>= for` | `alerting` |
| any | `false` | `normal` |
| any | no value (null row, absent row, empty frame) | per `noData` policy |
| any | condition not evaluable | per `error` policy |

Details that the tests pin down:

- Entering `pending` records the entry time; the clock is the `now` argument of
  `Evaluate`, never the wall clock, so replays are reproducible.
- `for == 0` fires on the first matching evaluation: the grace period is zero,
  so `now - since >= 0` holds immediately.
- The boundary is inclusive: exactly `for` elapsed fires.
- A self transition (`alerting` -> `alerting`) emits no event. This is what
  keeps a flapping instance from re-notifying while it stays firing.

### 5.4 Events

An event is recorded **only when the firing-ness of an instance changes**:
entering `alerting`, `nodata` or `error` from a non firing state records
`fired`; leaving firing for `normal` or `pending` records `resolved`.
`alerting -> nodata` records nothing: the instance is still firing, the reason
changed. Events carry the rule, the instance key, its labels, both states, the
value, the time and a human readable reason, and are handed to the `Notifier`
interface (nil disables delivery; a notifier error is returned to the caller).

Gap policies, applied to no data and, separately, to evaluation errors:

- `alerting` (the default): move to `nodata` / `error`, which notifies.
- `normal`: move to `normal`, which resolves a firing instance.
- `keep_last`: leave the state untouched. Used deliberately by the example rule
  `memory-low`, where a missing scrape must not hide a firing alert.

## 6. Data source semantics

A `Query` is an inclusive time window plus equality label matchers:

- `Start` and `End` are **inclusive**. A point query (`Start == End`) selects
  exactly the rows at that instant, which is how the example replays a series.
- `Labels` are equality matchers. Every name must be a field of the frame; a
  matcher on a field that does not exist can never be satisfied and is reported
  by the validation as a mismatch.
- `MaxRows`, when positive, caps the rows of a single response.
- An inverted range is `ErrInvalidRange`, a negative limit is
  `ErrNegativeLimit`.

`MemorySource` filters a frame it owns at construction time (it clones the frame,
so the caller cannot mutate the fixture afterwards), which is what makes it safe
as a test double.

`Validate(query, response)` is the contract a real client would apply:

1. the query itself is usable;
2. the response holds a frame;
3. the frame is internally consistent (`DataFrame.Validate`);
4. it has at least one row (`ErrEmptyFrame`);
5. the row count is within `MaxRows` (`ErrTooManyRows`);
6. every row satisfies every label matcher (`ErrLabelMismatch`);
7. every timestamp is inside the window (`ErrTimeOutOfRange`).

Ordering matters for the caller: the cheapest structural checks run first so a
broken frame reports as a broken frame, not as a range violation.

`Registry` maps names to sources and offers `Query`, which runs the source and
validates the answer in one call. A frame with no rows is an error for
`Validate`, but the example treats it as no data and lets the engine apply its
gap policy, which is why it special-cases `ErrEmptyFrame`.

## 7. Concurrency

The engine, evaluator and frames are **not** safe for concurrent use. An engine is
meant to be driven by one scheduler goroutine; the notifier it calls may of
course do whatever it needs concurrently on its own side. If a caller needs
parallel rule evaluation, one engine per rule is the natural unit, and `Engine`
holds no shared mutable state between rules because each engine owns its own
instance map.

`Frame` and `Field` are plain data. `DataFrame.Clone` and `Field.Clone` are deep
copies, and `Engine.Instance` returns a clone, so no caller can reach into the
engine's bookkeeping through a returned value.

## 8. Errors and API shape

- Sentinel errors are exported and compared with `errors.Is`, never by string.
- Errors carry context with `%w` wrapping: the field name, the row index, the
  scope string or the rule name, so a failure in a 200 row frame is actionable
  from the message alone.
- Constructors validate eagerly and completely: `NewField`, `NewDataFrame`,
  `NewPermission`, `Role.Validate`, `Rule.Validate`, `NewMemorySource` and
  `NewEngine` all reject unusable input instead of failing later at evaluation
  time.
- Partial mutation is avoided: `DataFrame.AppendRow` coerces every value before
  appending anything, so a rejected row leaves the frame untouched.

## 9. Testing strategy

Testing is table driven, one table per behaviour family, because the interesting
part of this project is the *rules* rather than the plumbing:

- **Field conversion** (`field_test.go`): normal, abnormal and boundary inputs
  per target type. Boundaries deliberately include `""`, `"   "`, `"NAN"`,
  `"1e400"`, `math.NaN()`, `math.Inf`, `uint8` overflow range, and a
  `time.Time` on the wrong side.
- **Frame operations** (`dataframe_test.go`, `groupby_test.go`): validation
  order, null-last stable sorting, deterministic group ordering, all-missing
  aggregations, arity and rejection paths.
- **JSON** (`json_test.go`): round trips including quoted `NaN` and `Inf`, and
  rejection of the eight malformed frame shapes.
- **RBAC** (`rbac_test.go`, `evaluator_test.go`): the scope grammar, the
  matching table, deny precedence inside and across roles, wildcard actions,
  duplicate registration, unknown roles, and a full decision table over the
  standard roles.
- **Alert** (`alert_test.go`, `engine_test.go`, `engine2_test.go`): comparator
  and reducer tables, the nine step transition sequence, exact `for` boundary
  and `for == 0`, every gap and error policy, stale series, per label set
  instance keys, label precedence, value column selection, notifier delivery and
  error propagation, rule JSON round trips.
- **Data source** (`datasource_test.go`): inclusive window, label filtering,
  cancelled context, frame copy semantics, the validation table and registry
  behaviour.

`go vet` and `gofmt` are clean on every file. The race detector needs cgo, so it
is not run in the environment this project was built in (no C toolchain);
nothing here shares a goroutine except the notifier a caller provides.

## 10. Known gaps

- Field labels are metadata only. There is no field configuration registry, no
  display processor and no unit conversion, so a field cannot render itself.
- The alert engine has no evaluation timeout and no panic recovery; a custom
  `Condition` cannot be plugged in to supply one.
- `Engine` retains every instance forever. A long running deployment needs a
  retention policy for instance keys.
- The RBAC evaluator resolves a role by name on every check. A hot path would
  want a pre-resolved permission set per subject.
- `GroupBy` keys are compared as rendered strings; two distinct values that
  render identically (for example `1.0` and `1` in a `number` column) share a
  group, which is intended for `number` but worth knowing for `bool`.
