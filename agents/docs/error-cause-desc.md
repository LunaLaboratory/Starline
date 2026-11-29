# error-cause-desc report ([hibiki](agents/list/hibiki.md) v1)

- Worktree: `D:/Workspace/worktree/error-cause-desc`, branch `error-cause-desc`, based on `fix/function-hoisting` @ `0ff2a43c`.
- Changed: `dev/bang-runtime/crates/starail-engine/src/vm.rs`, `tests/error_cause_desc.rs`.
- Verified: `cargo test` all green (330 unit + 156 integration = 486 passed / 0 failed).
  `cargo clippy --all-targets` exit 0, 120 warnings (all pre-existing; none in new code).
  Build used `CARGO_TARGET_DIR` on C: with `CARGO_INCREMENTAL=0`; scratch dirs removed afterwards.

## What changed

1. `Error` instances now install own `message`, `name`, and `stack` through
   `define_error_prop`, i.e. `{ writable: true, enumerable: false, configurable: true }`
   instead of plain (enumerable) BTreeMap entries.
2. `options.cause` and `AggregateError.errors` are installed with the same
   non-enumerable descriptor (previously enumerable). `cause` is only installed
   when the options object actually provides one, as before.
3. `stack` is a new own string property: first line matches `Error.prototype.toString`
   (`Name: message`, or just `Name` when the message is empty), followed by up to
   eight `\n    at <anonymous>` frame lines taken from the innermost VM frames.
4. `Error.prototype` gets non-enumerable `name` ("Error"), `message` (""), and
   `toString`; each `NativeError.prototype` gets non-enumerable `name` /
   `message`, and every error prototype gets a non-enumerable `constructor`.
5. `Builtin::ErrorToString` now uses `error_to_string`, which follows ES2022
   19.2.3.4: `Get` for `name`/`message` (so inherited values and accessors work),
   undefined name -> "Error", undefined message -> "", and the four
   name/message empty/non-empty cases. Calling it on a non-object throws TypeError.
6. `to_js_string` uses the same four-case formatting for objects that own a
   `message` property (used by `String(e)`, template literals, uncaught messages).
7. `enum_keys` (the `for...in` key source) now filters by `[[Enumerable]]`,
   closing the gap noted in `descriptor-flags.md` limitation 3 for this path.

## Exact limits / non-goals

1. `stack` frame lines are `<anonymous>` placeholders. The VM does not record
   source positions, and frame-to-function-name mapping is not implemented.
2. The stack is captured when the error object is created (`make_error`), not
   lazily on first access, and it is capped at eight frames.
3. `Error.prototype.toString` rejects non-object receivers via a JS TypeError,
   but `Error.prototype.toString.call` is not usable because `.call` is not
   exposed on raw `Builtin` values (pre-existing engine limitation).
4. `to_js_string` still identifies "error-like" objects by an own `message`
   property, so a plain `{message: ...}` object also stringifies as `Name: message`.
   Only objects with such a property take that path.
5. `Object.values` / `Object.entries` and `JSON.stringify` still enumerate
   non-enumerable properties (pre-existing `descriptor-flags` limitation).
6. Constructor own properties (`Error.length`, `Error.name`, `prototype`) keep
   their existing enumerable defaults; only prototypes and instances were changed.
7. `options.cause` lookup still reads only own fields of an `options` object
   (no prototype-chain `Get`), matching the previous implementation.
