# Date / time conformance (branch `date-time-conformance`)

## Scope

Implements the global `Date` builtin in Rust (no host ABI, no ICU/tz database):

- `Date(...)` call form returns the current time as a string; `new Date(...)`,
  `Reflect.construct(Date, ...)` and subclass `super()` produce a Date object
  with an internal `[[DateValue]]` (`Vm::date_values`, epoch ms as `f64`; NaN =
  Invalid Date).
- Constructor overloads: no args (now), one number (time clip), one string
  (`Date.parse`), one Date (copy), and 2..=7 numeric components
  (`Date.UTC`-style MakeDay/MakeTime with the 0..99 -> 1900 year remap).
- Statics: `Date.now()`, `Date.parse(s)`, `Date.UTC(y, m, ...)`.
- Prototype: `get*/getUTC*` (FullYear/Month/Date/Day/Hours/Minutes/Seconds/
  Milliseconds), `getTimezoneOffset`, `set*/setUTC*`, `getTime`, `valueOf`,
  `toISOString`, `toString`, `toUTCString`/`toGMTString`, `toDateString`,
  `toTimeString`, `toLocale*String`, `toJSON`, `constructor`.

## Design

- `src/date.rs` (new) owns all pure date math: Hinnant civil-from-days and its
  inverse, `TimeClip`, ISO-8601 parsing (with timezone offsets) plus a few
  legacy forms, and the four string formats. Component arithmetic normalises
  out-of-range fields like the spec's `MakeDay`/`MakeTime`.
- `Builtin::{DateCtor, DateNow, DateParse, DateUTC, DateMethod(u8)}` in `gc.rs`.
  `DateMethod` is in `needs_receiver()`, so a method call supplies the receiver
  through `invoke_method` -> `call_method` -> `date_method`.
- `do_new_with` special-cases the Date constructor so `new Date` returns an
  object while `Date()` returns a string. `newTarget.prototype` is honoured for
  `instanceof` with subclasses.
- `to_js_string` renders Date objects with `Date.prototype.toString`, so
  `String(d)` and template interpolation match the spec.

## Host timezone

The runtime has no tz data, so the host is treated as UTC: `getTimezoneOffset()`
is always `0` and the `get*` / `getUTC*` (and `set*` / `setUTC*`) families agree.
String output uses `GMT+0000 (Coordinated Universal Time)`.

## Incidental fixes required to keep the suite green

- `typeof` now reports `"function"` for callable builtin objects (those with an
  internal `__call`), covering `Date`, `Number`, `Array`, `Object`, `WeakMap`,
  `Intl.NumberFormat`, etc. Three existing expectations were updated.
- `Vm::gc()` now marks `exception`, `caught_stack` and `last_uncaught` as roots.
  Without this, an extra two allocations at startup shifted the automatic GC
  trigger into a `try/catch` and the caught error object was collected while
  still reachable (`es2022_array_reduce_methods` regression).

## Tests

`tests/date.rs` — 8 integration tests (constructor call/construct, string
conversions, local+UTC getters, local setters, UTC setters, `parse`/`UTC`,
invalid dates and prototype shape, normalisation and copies). `src/date.rs`
also has 3 unit tests. Full suite green with low-memory settings:

```
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo test -j 1
```

Result: 384 unit + all integration tests passed.

## Canonical baseline regression (`crash31-13`)

The canonical suite (`910 passed / 13 failed`, 2026-11-30) reported all eight
`tests/date.rs` tests as failures. The failure outputs had the same shape:
setter calls logged their own arguments, getters/logged results were `undefined`
or empty strings, and `Date()`/`Date.parse` results were unaffected. Root cause
was **receiver binding**, not the date arithmetic: `install_date_builtins`
stores each prototype method as a bare `Builtin::DateMethod(code)` value, while
the merged VM resolves receiver-bound methods explicitly in
`Vm::get_member_recv` (there is no generic `needs_receiver()` hook). Unbound
`Value::Builtin` values fall through to the Host ABI (`host.call`), so
`d.getTime()` etc. called the host with the method arguments and returned
`undefined`.

Fix: `get_member_recv` now wraps `Builtin::DateMethod` found in the prototype
chain in `Value::Method(code, receiver)` before returning it, so dispatch goes
through `invoke_method` -> `call_method` -> `date_method`. This keeps the
original receiver across prototype-chain lookups and mirrors how Array, Map,
Set, TypedArray, Intl, etc. methods are bound.

Deterministic ES2022 behaviour remains unchanged in `src/date.rs`: integer
`MakeDay`/`MakeTime` normalisation, `TimeClip` at ±8.64e15 ms, the 0..99 year
remap, NaN for invalid dates, and UTC-as-host (offset 0, local == UTC).

### Additional tests

`tests/date.rs` gains:

- `date_methods_keep_their_receiver` — detached `getTime`/`toISOString`/
  `getUTCDate` still read the original `[[DateValue]]` (regression guard for
  the canonical failure).
- `es2022_deterministic_edges` — `TimeClip` bounds, leap-day and day-zero
  normalisation, negative extended years, `Date.UTC` month overflow and the
  UTC host invariant.

Run (via `crash30_cargo_slot.sh`, unique target):

```
CARGO_TARGET_DIR=/mnt/e/starail-target-crash31-13-date-canonical \
  cargo test --manifest-path dev/bang-runtime/crates/starail-engine/Cargo.toml -j 1 --test date
```

## Conversion / coercion-order fixes (`haku30-16`)

- `Date(value)` converts a single argument with `ToPrimitive` using the
  *default* hint (custom `@@toPrimitive` observes `"default"`), matching the
  Date constructor rather than ordinary number coercion's `"number"` hint.
- `Date.UTC()` with no arguments is `NaN` (required year coerced from
  `undefined`); with one or two arguments the missing day defaults to `1`,
  matching the multi-argument Date constructor.
- `Date.prototype.*` now coerces only the arguments each method consumes, in
  spec order: getters/string conversions coerce none, setters coerce their
  documented arity, a missing first argument is `ToNumber(undefined)`, and
  missing later arguments reuse the current components without coercion.
  Superfluous arguments (and their `valueOf` side effects) are ignored.
- The `[[DateValue]]` brand check is consolidated in `require_date_this` and
  runs before any argument coercion, rejecting non-Date receivers while
  preserving detached-method and explicit `.call` receivers.
- `TimeClip` bounds/fractional truncation are covered through constructor and
  `setTime`; the integer truncation and `-0` -> `+0` behaviour is unchanged.

New regressions in `tests/date.rs`: `argument_coercion_order_and_arity`,
`constructor_conversion_hint_and_utc_year`, `date_receiver_brand_check`,
`timeclip_fractional_and_setter_bounds` (date suite 14/14 green).

