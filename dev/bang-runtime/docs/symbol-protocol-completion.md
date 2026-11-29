# Symbol protocol completion (branch `symbol-protocol-completion`)

Base: `fix/function-hoisting` @ `2cdf30ab`.
Build: `CARGO_TARGET_DIR=E:/starail-target-symbol-protocol-completion` with
`CARGO_BUILD_JOBS=1`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `cargo -j 1`.

## Completed behavior

- **Well-known symbols**: all 15 entries in `WELL_KNOWN_SYMBOLS` keep their stable ids
  (0..14). Constants for every id (`SYMBOL_HAS_INSTANCE` .. `SYMBOL_ASYNC_DISPOSE`) are
  exported from `vm.rs`. `Symbol.iterator`, `Symbol.asyncIterator`, `Symbol.dispose`,
  `Symbol.asyncDispose`, `Symbol.species`, etc. are real `Value::Symbol` values.
- **`Symbol` constructor / prototype descriptors**: `Symbol.prototype` is
  non-writable/non-enumerable/non-configurable; `for` / `keyFor` and prototype methods
  are writable/non-enumerable/configurable; well-known properties on the constructor
  are non-writable/non-enumerable/non-configurable; `@@toStringTag` on the prototype
  is non-writable/non-enumerable/configurable. `Object.keys(Symbol)` is empty.
- **Registry**: `Symbol.for` coerces its key with ToString (Symbol keys throw),
  interns by key and preserves description; `Symbol.keyFor` returns the key only for
  registered symbols (well-known and locally-created symbols return `undefined`).
- **Property-key isolation**: symbol keys are stored in dedicated `symbol_fields` /
  `symbol_accessors` maps for heap objects *and* function objects. Computed symbol
  keys in object literals, methods, accessors, `super` access/assignment, assignment,
  deletion, descriptors and `ownKeys` no longer degrade into `"Symbol(...)"` string
  keys. `[[Set]]` now walks the prototype chain for inherited symbol setters.
- **Protocols**: `Symbol.species` lookups use the real symbol key (with a legacy
  string-key fallback for existing programs); array iterators expose `@@iterator`
  returning themselves; `for await...of` prefers `Symbol.asyncIterator` and falls
  back to `Symbol.iterator`; `@@toPrimitive` is consulted via its symbol key.
- **Enumeration**: `Object.assign` and object spread copy only enumerable own keys,
  read values via `[[Get]]` (getters/traps fire), and route symbol keys through
  `ownKeys` so Proxy traps are honoured.

## Tests

- `crates/starail-engine/tests/symbol.rs`: 17 tests (8 new in this branch).
- `tests/local/symbol_protocol_completion.js`: manual console-output check.

## Known limits (out of scope)

- `using` / `await using` declarations are not parsed; `Symbol.dispose` /
  `Symbol.asyncDispose` are exposed as well-known symbol values and property keys
  only (no automatic resource disposal).
- Legacy `"Symbol(Symbol.species)"` string keys are still accepted for compatibility.
- Three failures observed in the full `--no-fail-fast` run are pre-existing at the
  base commit (verified by stashing this branch's changes):
  `array_conformance::sort_is_stable_coerces_comparator_and_moves_missing_to_end`,
  `intl_conformance::number_format_to_parts_and_resolved_options`, and
  `test262_harness::host_262_create_realm_exposes_intrinsics`.
