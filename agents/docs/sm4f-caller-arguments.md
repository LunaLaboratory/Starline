# SM-4F Strict Function `caller` / `arguments` Constraints

Scope: research document only. No engine source changes. Target runtime: Bang!
(`dev/bang-runtime`), ES2022-ish. This document catalogs the ECMAScript strict-mode
restrictions on `Function.prototype` / function-object `caller` and `arguments`
access, the Bang engine's current state, and the implementation work required.

## 1. Spec requirements

### 1.1 Strict functions must not expose `caller` / `arguments`

- A function object created in strict mode has an internal `[[Strict]]` slot set
  to `true`. Such functions are forbidden from exposing their caller or their
  `arguments` object through the legacy `caller` / `arguments` properties.
- Reading `f.caller` or `f.arguments` on a strict function must throw a
  `TypeError`.
- Writing `f.caller = ...` or `f.arguments = ...` on a strict function must also
  throw a `TypeError`.
- The standard mechanism (ECMA-262, Function Objects / Annex B.3.6
  "Additional Properties of Function Objects") is to define **own accessor
  properties** named `"caller"` and `"arguments"` on the strict function object
  whose `[[Get]]` and `[[Set]]` are the intrinsic `%ThrowTypeError%`.
- Attributes of these own accessors:
  - `[[Enumerable]]: false`
  - `[[Configurable]]: true`
  - `[[Writable]]: false` (accessors have no writable flag; get/set are
    `%ThrowTypeError%`)
- All strict functions share the **same** `%ThrowTypeError%` intrinsic as the
  getter and setter, so descriptor equality checks such as
  `Object.getOwnPropertyDescriptor(f, "caller").get ===
  Object.getOwnPropertyDescriptor(g, "arguments").get` must hold, and both must
  be `%ThrowTypeError%`.

### 1.2 `%ThrowTypeError%` intrinsic

- `%ThrowTypeError%` is an intrinsic function object (a built-in that, when
  called, unconditionally throws a `TypeError`).
- Its `[[Prototype]]` is `%Function.prototype%`.
- Its `name` is `"ThrowTypeError"` in most engines (spec does not require a
  particular `name`, but Test262 / engines commonly expect the shared intrinsic).
- It is reused for several "throwing" accessors: strict function `caller` /
  `arguments`, and (in implementations) immutable binding accessors, etc.
- Because it is a real function value, tests can compare accessor descriptors
  by identity (`===`) and can call the accessor to observe the thrown
  `TypeError`.

### 1.3 Sloppy (non-strict) functions: legacy exposure (Annex B)

- For non-strict, non-arrow, non-bound functions, Annex B.3.6 permits (but does
  not require) implementations to expose `caller` and `arguments` as accessor
  properties.
- Their getters return the calling function (or `null`/`undefined` at top level)
  and the `arguments` object, respectively; setters are `%ThrowTypeError%` or
  no-op depending on implementation.
- This is legacy, deprecated, non-standard-ish behavior and is **not** required
  for SM-4F. SM-4F only requires the strict side to throw.
- Arrow functions and bound functions never expose `caller` / `arguments` (they
  are not "functions" in the Annex B sense); accessing them yields `undefined`
  or throws depending on engine. Bang currently returns `undefined` for unknown
  function properties, which is acceptable for the non-strict default until a
  separate Annex B task is taken.

### 1.4 `Function.prototype.caller` / `Function.prototype.arguments`

- `Function.prototype` itself carries accessor properties `caller` and
  `arguments` whose get/set are `%ThrowTypeError%` in many implementations, so
  that inherited access on arbitrary objects throws rather than silently
  returning `undefined`.
- Bang currently has no `Function.prototype` object in `builtin_protos` (only
  `Object`, `Array`, `Error`, ...). This is a secondary item; the primary
  SM-4F requirement is the **own** accessor on strict function objects, which is
  what `built-ins/ThrowTypeError` tests exercise.

### 1.5 Observable Test262 expectations

- `built-ins/ThrowTypeError` (14 use-strict files) and `built-ins/Function`
  (75 use-strict files) cover:
  - Strict function `caller` / `arguments` accessors are `%ThrowTypeError%`.
  - Getting/setting them throws `TypeError`.
  - The intrinsic is shared across all strict functions and accessor sites.
  - Descriptor attributes (`enumerable: false`, `configurable: true`).

## 2. Current implementation state (Bang engine)

- Strictness tracking already exists (SM-1/SM-2):
  - `FuncData.is_strict: bool` in `gc.rs`, propagated in `MakeFunction`
    (`is_strict || frame.is_strict`), stored on frames, inherited by closures.
  - Class methods default to strict.
- Function objects (`Value::Func`) expose a fixed set of properties in
  `get_member_recv` (`vm.rs`): `name`, `length`, `prototype`, `__proto__`,
  `call`, `apply`. Unknown names fall through to `func_accessors`, then
  `func_props`, then `undefined`.
- `func_accessors: HashMap<u32, BTreeMap<String, Accessor>>` already supports
  per-function accessor properties with `get`/`set`/`enumerable`/`configurable`
  fields (`gc.rs::Accessor`). `set_member` for `Value::Func` already invokes a
  setter if present (and returns silently when absent).
- There is **no** `%ThrowTypeError%` intrinsic / `Builtin` variant. Nothing in
  the engine throws a `TypeError` purely because an accessor was invoked.
- There is **no** special-casing of `caller` / `arguments` on `Value::Func`,
  and no accessor entries are created when a strict function is instantiated.
  Therefore `strictFn.caller` and `strictFn.arguments` currently evaluate to
  `undefined`, and assignment silently stores a `func_props` entry. This is the
  gap SM-4F addresses.
- `Function.prototype` is not modeled, so inherited `caller`/`arguments`
  accessors on the prototype are absent (returns `undefined`).

## 3. What needs to change

1. Add a `%ThrowTypeError%` intrinsic that is callable and throws `TypeError`.
2. Make strict function instantiation attach own `caller` and `arguments`
   accessor properties whose get and set are that intrinsic, with
   `enumerable = false`, `configurable = true`.
3. Ensure `get_member` / `set_member` actually invoke those accessors and
   propagate the thrown `TypeError` (currently `set_member` discards the
   `Result` of `sync_call_value`; this must be propagated for the setter to be
   observable).
4. (Secondary) Optionally add the same accessors to a `Function.prototype`
   object so inherited access throws; requires introducing `Function.prototype`
   into `builtin_protos`, which is a larger change and is not needed for the
   core ThrowTypeError tests.
5. Keep sloppy functions unchanged for now: they continue to return `undefined`
   for `caller`/`arguments` until a separate Annex B task implements legacy
  exposure. Do not accidentally make sloppy functions throw.

## 4. Implementation approach

### 4.1 Add `Builtin::ThrowTypeError`

- Extend the `Builtin` enum with a `ThrowTypeError` variant.
- In the call dispatch (`do_call` / `sync_call_value` and any method-call path),
  handle `Value::Builtin(Builtin::ThrowTypeError)` by calling
  `self.throw_error("TypeError", <message>)` and returning early, so invoking the
  intrinsic throws instead of producing a value.
- Reuse a single canonical value, e.g. `Value::Builtin(Builtin::ThrowTypeError)`,
  everywhere so identity comparisons (`===`) succeed. Do not allocate per-site
  closures.

### 4.2 Attach accessors in `MakeFunction`

- In the `Op::MakeFunction` handler, after `self.heap.alloc_func(data)` and
  before/after setting up `prototype`, check `data.is_strict`.
- If strict, register accessors:

  ```rust
  if data.is_strict {
      let throw = Value::Builtin(Builtin::ThrowTypeError);
      let accs = self.func_accessors.entry(heap_idx(&v)).or_default();
      for name in ["caller", "arguments"] {
          accs.insert(name.to_string(), Accessor {
              get: Some(throw.clone()),
              set: Some(throw.clone()),
              enumerable: false,
              configurable: true,
          });
      }
  }
  ```

- Because `func_accessors` is keyed by heap index and `Accessor` is `Clone`,
  the same intrinsic value is stored for every site, preserving identity.
- Non-strict functions get no entries, preserving current `undefined` behavior.

### 4.3 Ensure accessor invocation propagates errors

- `get_member_recv` for `Value::Func` already calls the getter via
  `sync_call_value` when an entry exists in `func_accessors`. Once the getter is
  `ThrowTypeError`, this path throws `TypeError` as desired. Verify the
  `?` propagation is intact (it is, in the shown code).
- `set_member` for `Value::Func` currently does
  `let _ = self.sync_call_value(...);` and then `return Ok(());`. Change this
  to propagate the result:

  ```rust
  if let Some(set_fn) = &acc.set {
      self.sync_call_value(set_fn.clone(), obj.clone(), vec![value])?;
      return Ok(());
  }
  ```

  so a throwing setter surfaces the `TypeError`.

### 4.4 `getOwnPropertyDescriptor` / enumeration

- If Bang exposes `Object.getOwnPropertyDescriptor`, ensure it reads
  `func_accessors` for `Value::Func` and returns the accessor descriptor with
  `get`/`set` set to the intrinsic, `enumerable: false`, `configurable: true`,
  and no `value`/`writable`. The existing descriptor code path for objects
  (`heap.get_accessors`) should be extended to consult `func_accessors` for
  functions; otherwise tests comparing descriptors will see `undefined`.
- Enumeration (`for-in`, `Object.keys`) must continue to skip non-enumerable
  `caller`/`arguments`; the `enumerable: false` flag plus existing enumeration
  filtering should handle this, but verify.

### 4.5 Tests to add (future, not in this doc task)

- `strictFn.caller` throws `TypeError`; `strictFn.arguments` throws `TypeError`.
- Setting them throws `TypeError`.
- Descriptor `.get === .set` and equals the shared intrinsic; descriptor
  attributes as above.
- Sloppy functions are unaffected (no throw from this mechanism).
- Arrow / bound functions (if supported) are unaffected.

## 5. References

- ECMA-262: Function Objects, `%ThrowTypeError%`, Annex B.3.6
  "Additional Properties of Function Objects".
- `agents/docs/sm-test262-classification.md` section 3.B (runtime strict
  semantics: `caller`/`arguments` access on strict functions).
- `agents/docs/strict-sloppy-audit.md` section 3 (missing strict-mode
  `caller`/`arguments` restriction).
- `agents/docs/sm3-early-errors.md` section 3.10 (runtime strict errors
  including `caller`/`arguments`).
- Bang engine: `dev/bang-runtime/crates/bang-engine/src/vm.rs`
  (`get_member_recv` Func case, `set_member` Func case, `MakeFunction` handler),
  `dev/bang-runtime/crates/bang-engine/src/gc.rs` (`Accessor`, `FuncData`).