# SM-7B Strict Runtime Semantics Audit (Agent B)

Scope: read-only audit of Bang engine (`dev/bang-runtime`) strict runtime
semantics. No engine source (`vm.rs`/`compiler.rs`/`gc.rs`/`parser.rs`) was
modified. Commit scope: docs only.

## 1. Directive Prologue detection (DP-01~05)

Implementation sites:
- `parser.rs::detect_strict` / `detect_strict_program` (lines ~1349-1368).
- `parser.rs` top-level and function body conversion call `detect_strict(&body)`.

Observed behavior:
- Scans leading statements; stops at the first non-`Expression(Expr::String("use strict"))`.
- Any leading `"use strict"` expression statement marks the function/program strict.
- Class methods / generators / arrow functions are converted through the same path.

Spec comparison:
- Matches ES2022 directive prologue recognition for the `"use strict"` directive:
  only a leading sequence of string-literal expression statements counts, and
  the first non-directive statement terminates the prologue.
- Gaps:
  - Only exact `"use strict"` is recognized; other directive strings (e.g.
    `"use asm"`) are harmless but not modeled. Acceptable for strict audit.
  - Escape-equivalent string literals are compared by decoded value in the
    parser's converted `Stmt::Expression(Expr::String(...))`, so
    `"\u0075se strict"` should decode to `"use strict"` and be recognized.
    Not explicitly covered by unit tests.
  - Empty statements / comments between directives: parser keeps them as
    statements, so an empty statement before `"use strict"` terminates the
    prologue. This matches spec (only expression statements count).

Verdict: PASS with minor test-coverage gaps.

## 2. Strictness propagation (CT-01~08)

Implementation sites:
- `compiler.rs`: `ENCLOSING_STRICT` cell; `compile_function_body` sets it from
  the function's `is_strict`.
- `vm.rs::MakeFunction`: `is_strict: is_strict || self.frames[fi].is_strict`.
- `vm.rs` frames carry `is_strict`, inherited by closures.
- `parser.rs`: class methods default to `is_strict: true`.

Observed behavior:
- A nested function inherits strictness from its enclosing function even without
  its own directive.
- Class methods are strict by default.
- Arrow functions inherit strictness via the same `MakeFunction` path.
- `ENCLOSING_STRICT` is used for Annex B block-function gating, not for
  reclassifying already-parsed functions.

Spec comparison:
- Matches ES2022: strictness is lexical and propagates to nested function code.
- Gaps:
  - Direct/indirect `eval` strictness propagation is not fully modeled
    (`EvalDirectHint` exists but eval code paths are limited). Not in scope of
    this audit but noted.
  - Module code is implicitly strict; bang does not distinguish module vs
    script at top level. Low priority.

Verdict: PASS for function/class/arrow propagation; eval/module gaps noted.

## 3. `this` binding in strict functions

Implementation sites:
- `vm.rs` call path (non-arrow, non-generator): `this_val = Undefined` when
  `data.is_strict`, else global for null/undefined.
- `do_call_with_this` (`f.call`/`f.apply`): strict functions take `this` as-is
  (no global substitution); sloppy converts null/undefined to global.
- Arrow functions capture lexical `this` via frame.

Spec comparison:
- Matches: strict functions do not coerce `this` to the global object; `this`
  is `undefined` for direct calls and is passed through for `.call`/`.apply`.
- Gaps: none observed. Arrow lexical this is handled.

Verdict: PASS.

## 4. Undeclared assignment ReferenceError

Implementation sites:
- `vm.rs::set_mutable_binding`: undeclared name returns
  `ReferenceError:'{name}' is not defined` when `strict == true`.
- `StoreVar` handler calls `set_mutable_binding(name, v, strict)` and converts
  the error to a thrown `ReferenceError`.

Spec comparison:
- Matches: assigning to an undeclared identifier in strict mode throws
  `ReferenceError`.
- Sloppy mode creates a binding (implemented).
- Gaps: none observed.

Verdict: PASS.

## 5. Readonly property assignment TypeError

Implementation sites:
- `vm.rs::set_member` / `set_member_on_base`: own accessor with no setter
  throws `TypeError` in strict mode only; otherwise no-op.
- Data properties on objects are always inserted (`cell.insert`) with no
  writable/readonly attribute tracking.

Spec comparison:
- Accessor-without-setter case matches.
- Gaps:
  - Plain data properties have no `[[Writable]]` attribute in the object model,
    so assignment to a non-writable data property (e.g. built-in readonly
    properties, `Object.defineProperty(..., {writable:false})`) never throws and
    silently overwrites. This is a real gap for Test262 Property Assignment.
  - `set_member`/`set_member_on_base` discard the `Result` of `sync_call_value`
    for setters (`let _ = ...`), so a throwing setter (including
    `%ThrowTypeError%`) may not surface. See item 8.
  - Array `length` assignment returns an error unconditionally.

Verdict: PARTIAL. Accessor case ok; data-property writability not modeled.

## 6. Strict delete runtime behavior

Implementation sites:
- `Op::DeleteVar`: existing binding in strict mode throws `SyntaxError` at
  runtime (should be an early parse error per spec, but runtime throw is
  observable).
- `delete_member`: non-configurable accessor/data property throws `TypeError`
  in strict mode; returns `false` in sloppy mode.
- `Value::Func` is not handled by `delete_member` (falls through to `_ => Ok(true)`).

Spec comparison:
- Property delete on non-configurable throws `TypeError` in strict mode: matches.
- Unqualified identifier delete in strict mode is a `SyntaxError` early error;
  bang raises it at runtime. Observable result is an error, but phase differs
  (Test262 parse-phase negative tests may not catch it). Minor.
- Gaps:
  - Deleting a property from a function object (`Value::Func`) is not handled:
    `delete_member` returns `true` without removing from `func_props` /
    `func_accessors`. So `delete strictFn.caller` (non-configurable accessor)
    incorrectly reports success and leaves the accessor in place.
  - Prototype-chain delete and inherited accessor delete are not fully handled.

Verdict: PARTIAL. Object case ok; function-object and prototype gaps.

## 7. Arguments non-linkage

Implementation sites:
- `bind_params`: stores `arguments` array in env.
- `StoreVar`: updates `arguments[idx]` from param only when the current frame
  is sloppy (`!strict`).
- `Arr` assignment in strict-ish paths does not sync back to params.

Spec comparison:
- In strict mode, the arguments object is unmapped: mutating a parameter does
  not update `arguments[i]` and vice versa. Implementation skips the sync in
  strict mode, so non-linkage holds for the common path.
- Gaps:
  - The arguments object created for strict functions is still a plain array
    with the same elements; spec's strict arguments object also lacks `callee`.
    Bang does not set `callee` in either mode, so this is consistent but not
    spec-complete.
  - Mapped-arguments logic keys off `frame.is_strict`, which is correct for
    direct calls; `.call`/`.apply` path also sets `is_strict` from `data`.
    Verified.

Verdict: PASS for non-linkage; `callee` property not modeled (pre-existing).

## 8. `caller` / `arguments` ThrowTypeError

Implementation sites:
- `gc.rs::Builtin::ThrowTypeError`; `vm.rs` handles it in call dispatch
  (`throw_error("TypeError", "ThrowTypeError")`).
- `MakeFunction`: strict functions get own `caller` and `arguments` accessors
  with get/set = `ThrowTypeError`, `enumerable=false`, `configurable=true`.
- `getOwnPropertyDescriptor`: reads `func_accessors` for functions and returns
  accessor descriptor.
- `get_member_recv`: invokes accessor getter via `sync_call_value`.

Spec comparison:
- Strict function `f.caller` / `f.arguments` throw `TypeError`: matches via
  accessor.
- Shared intrinsic identity: `Value::Builtin(Builtin::ThrowTypeError)` is
  reused, so descriptor `.get === .set` and cross-function equality holds.
- Descriptor attributes: `enumerable:false`, `configurable:true`: matches.
- Gaps:
  - Setter results are discarded (`let _ = self.sync_call_value(...)` in
    `set_member`, `set_member_on_base`, and the Func branch), so
    `f.caller = x` in strict mode may not throw even though the setter is
    `%ThrowTypeError%`. This is a concrete gap.
  - Sloppy functions do not get the accessors and return `undefined`, which is
    acceptable per SM-4F (legacy exposure deferred).
  - `Function.prototype` is not modeled, so inherited `caller`/`arguments`
    accessors are absent; direct access on non-function objects returns
    `undefined` instead of throwing. Secondary.

Verdict: PARTIAL. Getter path works; setter propagation gap.

## Summary of gaps (priority order)

1. Setter result propagation in `set_member` / `set_member_on_base` / Func
   branch discards `%ThrowTypeError%` (items 5, 8).
2. No writable attribute on data properties; readonly assignment does not throw
   (item 5).
3. `delete_member` does not handle `Value::Func`, so function-property delete
   is incorrect (item 6).
4. Strict delete of unqualified identifier is a runtime `SyntaxError` rather
   than a parse-time early error (item 6, minor).
5. `Function.prototype` not modeled; inherited throw accessors absent (item 8,
   secondary).
6. Direct/indirect eval strictness and module implicit strict not modeled
   (items 2, minor).

## Recommended follow-up (SM-7C/D)

- Fix setter propagation (`_ =` -> `?`).
- Add a minimal property-attribute model (`writable`/`configurable`/
  `enumerable`) or at least track non-writable built-ins.
- Extend `delete_member` to handle `Value::Func` via `func_props`/
  `func_accessors`.
- Add unit tests for DP-01~05 and CT-01~08 cases (currently no explicit
  tests with those IDs).
- Close eval/module strictness gaps if Test262 eval-code failures persist.
