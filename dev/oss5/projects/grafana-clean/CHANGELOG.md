# CHANGELOG

All notable changes to `grafana-clean`. Newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.0] - 2026-10-12

First working prototype. Created for OSS5 task GRA-B1 as a clean-room,
Apache-2.0 re-implementation of the Grafana concepts identified in
`projects/software/oss5/reports/GRA-A1-analysis.md`. Contains no code derived from upstream
Grafana (AGPL-3.0-only).

### Added

- `internal/dataframe`
  - `Field` with `number`, `string`, `bool` and `time` types, labels, nulls and
    typed accessors (`Number`, `Text`, `Logical`, `Timestamp`).
  - `DataFrame` with row count, field lookup, `Value`, `Row`, `Clone`,
    `Validate`, `AppendRow`, `AppendRows`, stable null-last `SortBy` and
    `GroupBy` with `sum`, `avg`, `min`, `max`, `count` and `last`.
  - Coercion helpers `Coerce`, `AsNumber`, `AsText`, `AsBool`, `AsTime` and
    `FormatFloat`, with a documented missing-value and boundary rule set.
  - JSON encoding and decoding for frames and fields, including quoted `NaN`,
    `+Inf` and `-Inf`.
- `internal/rbac`
  - `Scope` parsing and matching for `kind:attribute:identifier` with three
    level wildcards, `Permission`, `Role` with grants and denies, the `RBAC`
    registry and an `Evaluator` with `Can`, `CanAction` and `Allows`.
  - Standard `viewer`, `editor` and `admin` roles.
- `internal/alert`
  - States `normal`, `pending`, `alerting`, `nodata`, `error` with firing
    semantics.
  - `Condition` with six comparators and six reducers, `Rule` with a `for`
    grace period, label selection, gap and error policies, and JSON support
    with duration strings.
  - `Engine` with `Evaluate`, `EvaluateError`, instance bookkeeping, event
    history and reset.
  - `Event` and the `Notifier` interface (interface only, no transports).
- `internal/datasource`
  - `DataSource` interface, `MemorySource`, `Registry` and `Validate` for time
    window, label matchers and row limits.
- `examples/alerteval`
  - A CLI that reads rules and frames from JSON, replays the timestamps of each
    frame through every rule, prints events and instances and can write a JSON
    report with `-out`.
- `testdata/rules.json` and `testdata/frames.json` fixtures.
- `README.md`, `SPEC.md`, `STATUS.md`, `CHANGELOG.md` and the Apache-2.0
  `LICENSE`.

### Tests

- Field conversion tables (normal, abnormal and boundary cases), row operations,
  group by, JSON round trips and rejection cases.
- Scope grammar and matching tables, RBAC decision tables over the standard
  roles, deny precedence and registry behaviour.
- Alert transition tables including `Normal -> Pending -> Alerting -> Normal`,
  exact `for` boundaries, `NoData`, every gap and error policy, stale series and
  notifier behaviour.
- Data source query, filter, validation and registry tables.

## Notes for maintainers

- This project is intentionally independent of upstream Grafana. Keep it that
  way: any change pulled from upstream must be re-implemented, never pasted.
- Common files in the parent repository (`CHANGELOG.md`, logs, reports) are
  append-only; this project keeps its own CHANGELOG.
