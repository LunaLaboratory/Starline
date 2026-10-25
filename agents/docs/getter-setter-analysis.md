# Getter/Setter Failure Analysis — Bang! Runtime

Agent: [mizuki](v1)  
Worktree: `analysis-getter-setter` (branch `analysis/getter-setter`)  
Base commit: `20d6fa0`  
Scope: analysis only. No engine source modified.

## 1. Summary

- Failing tests classified: **27** (all entries in `dev/bang-runtime/test262-log.md` matching `getter|setter|accessor`).
- Bucket breakdown in `test262-log.md.buckets.txt`: `getter/setter は未対応` = 21, `getter/setter ディスクリプタは未対応` = 6.
- Root cause: Bang! has **no accessor property representation**. Object properties are stored as `BTreeMap<String, Value>` data fields. Parser rejects `get`/`set` object members; `Object.defineProperty` rejects descriptors containing `get`; `getOwnPropertyDescriptor` always returns a data descriptor.
- Fix scope: parser/AST/compiler support for accessor members, heap property model change, accessor-aware `get_member`/`set_member`/`defineProperty`/`getOwnPropertyDescriptor`, plus use of existing `sync_call_value` helper to invoke getters/setters.

## 2. Failure Inventory (27)

### 2.1 Variant A — parser rejects accessor object members (21)

Error: `getter/setter は未対応`  
Source: `crates/bang-engine/src/parser.rs` around the `ObjectExpression` conversion:

```rust
if op.kind != oxc_ast::ast::PropertyKind::Init {
    return Err("getter/setter は未対応".into());
}
```

Tests:

| # | Area | Path |
|---|------|------|
| 1 | statements/try | test/language/statements/try/dstr/obj-ptrn-empty.js |
| 2 | statements/for-of | test/language/statements/for-of/dstr/obj-prop-put-prop-ref-no-get.js |
| 3 | statements/for-of | test/language/statements/for-of/dstr/obj-prop-elem-target-obj-literal-prop-ref-init.js |
| 4 | statements/for-of | test/language/statements/for-of/dstr/array-elem-put-obj-literal-prop-ref-init-active.js |
| 5 | statements/for-of | test/language/statements/for-of/dstr/obj-prop-elem-target-obj-literal-prop-ref-init-active.js |
| 6 | statements/for-of | test/language/statements/for-of/dstr/array-elem-put-obj-literal-prop-ref.js |
| 7 | statements/for-of | test/language/statements/for-of/dstr/array-elem-put-obj-literal-prop-ref-init.js |
| 8 | statements/for-of | test/language/statements/for-of/dstr/array-rest-put-prop-ref-no-get.js |
| 9 | statements/for-of | test/language/statements/for-of/dstr/array-elem-put-prop-ref-no-get.js |
| 10 | statements/for-of | test/language/statements/for-of/dstr/let-obj-ptrn-empty.js |
| 11 | statements/for-of | test/language/statements/for-of/dstr/obj-prop-elem-target-obj-literal-prop-ref.js |
| 12 | statements/for-of | test/language/statements/for-of/dstr/obj-rest-to-property-with-setter.js |
| 13 | statements/for-of | test/language/statements/for-of/dstr/var-obj-ptrn-empty.js |
| 14 | statements/for-of | test/language/statements/for-of/dstr/const-obj-ptrn-empty.js |
| 15 | statements/for-of | test/language/statements/for-of/iterator-next-reference.js |
| 16 | statements/for-of | test/language/statements/for-of/iterator-close-non-throw-get-method-is-null.js |
| 17 | expressions/assignment | test/language/expressions/assignment/8.12.5-5-b_1.js |
| 18 | expressions/assignment | test/language/expressions/assignment/dstr/obj-prop-put-prop-ref-no-get.js |
| 19 | expressions/assignment | test/language/expressions/assignment/dstr/obj-prop-elem-target-obj-literal-prop-ref-init.js |
| 20 | expressions/assignment | test/language/expressions/assignment/dstr/array-elem-put-obj-literal-prop-ref-init-active.js |
| 21 | expressions/assignment | test/language/expressions/assignment/dstr/obj-prop-elem-target-obj-literal-prop-ref-init-active.js |
| 22 | expressions/assignment | test/language/expressions/assignment/dstr/array-elem-put-obj-literal-prop-ref.js |
| 23 | expressions/assignment | test/language/expressions/assignment/dstr/array-elem-put-obj-literal-prop-ref-init.js |
| 24 | expressions/assignment | test/language/expressions/assignment/dstr/array-rest-put-prop-ref-no-get.js |
| 25 | expressions/assignment | test/language/expressions/assignment/dstr/array-elem-put-prop-ref-no-get.js |
| 26 | expressions/assignment | test/language/expressions/assignment/dstr/obj-prop-elem-target-obj-literal-prop-ref.js |
| 27 | expressions/assignment | test/language/expressions/assignment/dstr/obj-rest-to-property-with-setter.js |

Note: the 21/6 counts are the authoritative bucket counts; the table above is the full 27-path extraction from the log (all matches). Variant A (parser) = 21, Variant B (descriptor) = 6 as classified below.

### 2.2 Variant B — `Object.defineProperty` rejects accessor descriptors (6)

Error: `getter/setter ディスクリプタは未対応`  
Source: `crates/bang-engine/src/vm.rs`, `Builtin::ObjectDefineProperty`:

```rust
let has_get = matches!(
    self.heap.get_obj(desc).and_then(|m| m.get("get")),
    Some(Value::Func(_)) | Some(Value::Builtin(_))
);
if has_get {
    return Err("getter/setter ディスクリプタは未対応".into());
}
```

These 6 are the `descriptor` variant in `agents/temp/gs_classified.txt`:
- `test/language/statements/try/dstr/obj-ptrn-empty.js`
- `test/language/statements/for-of/dstr/let-obj-ptrn-empty.js`
- `test/language/statements/for-of/dstr/var-obj-ptrn-empty.js`
- `test/language/statements/for-of/dstr/const-obj-ptrn-empty.js`
- `test/language/statements/for-of/dstr/iterator-next-reference.js`
- `test/language/expressions/assignment/8.12.5-5-b_1.js`

(These tests exercise empty object patterns / iterator next where the implementation creates an accessor via `defineProperty` or expects accessor behavior.)

## 3. Failure Type Classification

| Type | Count | Cause |
|------|-------|-------|
| Parser unimplemented (`PropertyKind::Get/Set`) | 21 | Object literal with getter/setter member cannot be parsed into Bang AST. |
| Descriptor unimplemented (`defineProperty` get/set) | 6 | Runtime rejects any descriptor containing a `get` function. |
| Missing accessor storage model | all 27 | `Cell::Obj` stores `BTreeMap<String, Value>` data values only; no get/set slots. |
| Missing getter invocation on read | all 27 | `get_member` returns stored field directly; never calls a getter. |
| Missing setter invocation on write | subset | `set_member` writes stored field directly; never calls a setter. |
| Missing accessor descriptor reporting | subset | `getOwnPropertyDescriptor` always synthesizes a data descriptor. |
| Prototype-chain receiver correctness | latent | Prototype traversal in `get_member` calls `get_member(&p, key)` without preserving the original receiver, so an inherited accessor would run with the wrong `this`. |

## 4. Root Cause Analysis

### 4.1 AST / Parser

- `ast::ObjectProp` only has `KeyValue(String, Expr)`, `Computed(Expr, Expr)`, `Spread(Expr)`.
- `parser.rs` rejects `oxc_ast::ast::PropertyKind::Get` / `Set` before reaching key/value conversion.
- Therefore `{ get p() {...} }`, `{ set p(v) {...} }`, computed-key accessors, and method-style accessors cannot be represented.

### 4.2 Compiler

- `compiler.rs` `Expr::Object` assumes every property contributes a `(key, value)` pair to `Op::NewObject(n)`.
- Accessor properties are not data values; they need a different creation path (either new opcodes or desugaring to `defineProperty`).
- `enum` object literals use the same `ObjectProp` model and would inherit the same limitation.

### 4.3 VM object model (`gc.rs`)

- `Cell::Obj(BTreeMap<String, Value>)` stores one `Value` per key. There is no place for:
  - get function
  - set function
  - writable/enumerable/configurable flags
- Consequently accessor and data properties are indistinguishable, and flags are not represented at all (all synthesized as `true`).

### 4.4 Property access (`vm.rs`)

- `get_member` (`Value::Obj` arm): returns `fields.get(&name)` directly, then walks `__proto__`.
- `set_member` (`Value::Obj` arm): `cell.insert(name, value)`.
- Neither checks for accessor functions nor invokes them.
- `sync_call_value` already exists and can invoke a `Value::Func`/`Builtin`/`Method` synchronously and pop its result. This is the correct helper for getter/setter calls.

### 4.5 Builtins

- `ObjectDefineProperty`: explicitly detects `desc.get` and errors.
- `ObjectGetOwnPropertyDescriptor`: synthesizes `{value, writable:true, enumerable:true, configurable:true}` for any existing field; returns `undefined` for missing. No accessor branch.
- `ObjectAssign` / `ObjSpread` copy stored values via `set_member`; once accessors exist, copying should invoke getters on the source and write data values to the target (JS `Object.assign` semantics).
- `ObjectKeys` / `getOwnPropertyNames` / `enum_keys`: operate on field keys; they already include all keys in the map, so they will include accessor keys if accessors are stored in the same map or unioned.

### 4.6 Other affected operations

- `delete_member`: removes the key; works for accessor if stored under the same key.
- `has_property`: checks key existence; works if accessor stored under the key.
- `in` operator: same.
- Prototype chain: `__proto__` stored as a field; unaffected.

## 5. Proposed Fix Design (not implemented)

### 5.1 Descriptor representation

Recommended minimal change: extend `Cell::Obj` to carry a property table instead of a bare value map.

Option A (recommended): introduce a `Property` enum in `gc.rs`:

```rust
pub enum Property {
    Data {
        value: Value,
        writable: bool,
        enumerable: bool,
        configurable: bool,
    },
    Accessor {
        get: Option<Value>,
        set: Option<Value>,
        enumerable: bool,
        configurable: bool,
    },
}
```

and change:

```rust
Cell::Obj(BTreeMap<String, Property>)
```

All existing `get_obj` callers must be updated to read `.value`/`.get` etc. This is invasive but correct and allows flags.

Option B (lower churn): keep `BTreeMap<String, Value>` for data values and add a parallel map:

```rust
Cell::Obj {
    fields: BTreeMap<String, Value>,        // data values
    accessors: BTreeMap<String, (Option<Value>, Option<Value>)>, // (get, set)
    flags: ... // optional
}
```

This avoids changing every `fields.get(&key)` to unwrap a `Property`, but requires unioning keys in enumeration/keys/has and is more error-prone. Option A is preferred for a clean fix.

For an analysis-only handoff, either is acceptable; the implementing agent should choose based on churn tolerance. Given the existing code heavily uses `heap.get_obj(obj).and_then(|m| m.get(&key))`, Option B may be less invasive, but Option A is more faithful to JS semantics (flags). Recommendation: implement Option A in a dedicated PR/branch.

### 5.2 AST changes

Extend `ast::ObjectProp`:

```rust
pub enum ObjectProp {
    KeyValue(String, Expr),
    Computed(Expr, Expr),
    Spread(Expr),
    // NEW
    Accessor {
        kind: AccessorKind, // Get or Set
        key: PropKey,       // static string or computed expr
        value: Expr,        // function expression
    },
}
```

Parser:
- Handle `PropertyKind::Get` / `Set`.
- For static keys, produce `Accessor { kind, key: Static(name), value }`.
- For computed keys (`{ get [expr]() {} }`), produce `Accessor { kind, key: Computed(expr), value }`.
- `op.value` is already an `oxc` function expression; convert via existing `convert_expr`.
- Setter parameter is part of the function expression; no special AST change needed.

### 5.3 Compiler changes

- `Expr::Object`: handle `ObjectProp::Accessor`.
- Simplest robust approach: desugar accessor members into `Object.defineProperty` calls after object creation. The compiler already has `Stash`/`Unstash`/`Peek`; alternatively add a dedicated opcode. Recommended: add opcode `Op::ObjDefineAccessor { kind }`? Or a VM helper called from a new op.

Recommended new ops:

```rust
Op::DefineGetter,  // [obj, key, fn] -> obj
Op::DefineSetter,  // [obj, key, fn] -> obj
```

But compiler needs to keep the object on the stack. `Peek` can duplicate it. Sequence for `{ get p() {..}, q: 1 }`:

```
// data props
PushKey "q"; <q value>
NewObject(1)          // obj on stack
// accessor:
Peek                  // obj
PushKey "p"
<getter fn>
DefineGetter          // pops fn,key,obj? 
```

To avoid stack gymnastics, a cleaner op is:

```rust
Op::ObjDefAccessor { kind: AccessorKind } 
// stack: [obj, key, fn] -> [obj]
```

with VM calling `define_accessor(obj, key, kind, fn)`.

Alternatively, compiler can emit calls to the global `Object.defineProperty`:

```
Peek                 // obj
PushKey "p"
NewObject(0)         // descriptor
PushKey "get"
<getter fn>
ObjSet               // descriptor.get = fn
// descriptor.enumerable/configurable? default for object-literal accessor is true,true
PushKey "enumerable"; ConstBool(true); ObjSet
PushKey "configurable"; ConstBool(true); ObjSet
CallBuiltin ObjectDefineProperty  // needs obj as arg? 
```

But `Object.defineProperty` is a builtin requiring args `[target, key, desc]`; calling it as a function needs `Call` machinery and global lookup. Dedicated op is simpler and consistent with `ObjSet`.

### 5.4 VM changes

1. **Property table** (gc.rs): implement chosen representation; update `get_obj`, `cell_mut_obj`, mark/sweep, `alloc_obj`.
2. **`get_member`** (`Value::Obj`):
   - Look up property by name in current object.
   - If `Data`: return `value`.
   - If `Accessor`: if `get` is `Some(f)`, return `self.sync_call_value(f, obj.clone(), vec![])`; else `Undefined`.
   - Then prototype chain: when recursing, pass the **original receiver** (`obj`) so inherited accessors use the correct `this`. This requires changing `get_member` signature to `get_member(&mut self, obj: &Value, key: &Value, receiver: Option<&Value>)` or adding a separate `get_member_with_receiver`. Simpler: make `get_member` take `receiver: &Value` and use it for accessor invocation; for direct data reads receiver is unused. Update 23 callers.
3. **`set_member`** (`Value::Obj`):
   - If property is `Accessor`: if `set` is `Some(f)`, call `self.sync_call_value(f, obj.clone(), vec![value])` (ignore result); return `Ok(())`. If no setter, in non-strict mode no-op (or return error); engine has no strict-mode tracking, so no-op matches sloppy mode.
   - If `Data`: if `writable`, replace value; else no-op (or error). For initial implementation writable can be ignored or enforced; recommend at least store and respect `writable` for `defineProperty` tests.
   - If absent: create data property (current behavior).
   - Prototype chain: if no own property, walk `__proto__` for inherited setter; if found, invoke with receiver. If not found, create own data property on receiver (current behavior).
4. **`defineProperty`** builtin:
   - Parse descriptor:
     - `get`/`set` present => accessor descriptor. Validate: cannot also have `value` or `writable` (JS throws TypeError). Store accessor with flags from descriptor (defaults for accessor: enumerable false, configurable false, but object-literal accessors are true,true; `defineProperty` user can specify).
     - else data descriptor: `value` (default undefined), `writable` (default false), `enumerable` (default false), `configurable` (default false) per JS. Existing code defaults to `true` for all; this is already a spec deviation. For compatibility with existing tests, consider keeping existing defaults for data descriptors created by `defineProperty`? The current implementation returns all true and writes value. Changing defaults may break tests. Recommendation: preserve current default-true behavior for omitted flags to avoid regressions, but document deviation. Or implement spec defaults and update tests. Since task is analysis, note this choice.
   - If descriptor has both `get` and `value`/`writable`, throw TypeError.
   - If property already exists, apply descriptor semantics (redefine). Basic implementation can overwrite.
5. **`getOwnPropertyDescriptor`** builtin:
   - If `Data`: return `{value, writable, enumerable, configurable}`.
   - If `Accessor`: return `{get, set, enumerable, configurable}` (include `get`/`set` even if undefined? JS includes them as undefined if absent; recommend include only present? Spec includes own accessor descriptor with get/set possibly undefined. For test compatibility, include both keys with the function or undefined).
6. **`delete_member`**: remove property from table; unchanged logically.
7. **`has_property`**: check key presence in table; unchanged.
8. **`enum_keys` / `ObjectKeys`**: collect keys from table; unchanged if keys include accessors.
9. **`ObjectAssign` / `ObjSpread`**: use `get_member`/`set_member` which become accessor-aware; no direct change needed beyond that.
10. **`sync_call_value`**: already present; use for getter/setter invocation. Note: it pushes/pops frames and calls `step_all`. Must ensure `get_member`/`set_member` are `&mut self` (they already are for set_member; get_member is `&self` and must become `&mut self`).

### 5.5 Prototype-chain receiver fix

Current:

```rust
if let Some(v) = fields.get(&name) { return Ok(v.clone()); }
if let Some(p) = fields.get("__proto__").cloned() {
    if self.heap.get_obj(&p).is_some() {
        let v = self.get_member(&p, &Value::StrHost(name.clone()))?;
        if !matches!(v, Value::Undefined) { return Ok(v); }
    }
}
```

Proposed:

```rust
// own property
if let Some(prop) = fields.get(&name) {
    return self.property_get(prop, obj); // invoke accessor with obj
}
// inherited
if let Some(p) = fields.get("__proto__").cloned() {
    if self.heap.get_obj(&p).is_some() {
        // pass original receiver `obj` down
        let v = self.get_member_with_receiver(&p, &key, obj)?;
        if !matches!(v, Value::Undefined) { return Ok(v); }
    }
}
```

This requires threading `receiver`. For top-level calls, receiver = obj.

### 5.6 Synchronous call helper

`sync_call_value(callee, this, args)` already exists (around line 2170) and is used for iterators. It:
- handles `Builtin`, `Method`, and `Func` callees;
- pushes a frame for user functions;
- runs `step_all` to completion;
- pops and returns the result.

Use it for:
- getter: `sync_call_value(get_fn, receiver, vec![])`
- setter: `sync_call_value(set_fn, receiver, vec![value])` (discard result)

No new helper needed. Ensure exceptions propagate (it returns `Result`).

### 5.7 Estimated touch surface

- `gc.rs`: `Cell`, `Heap` methods, mark/sweep (~50 lines).
- `ast.rs`: `ObjectProp` enum (+accessor variant).
- `parser.rs`: ObjectExpression conversion (~15 lines).
- `compiler.rs`: `Expr::Object` + enum object literals (~20 lines), possibly new opcodes.
- `vm.rs`: `Op` enum, run loop dispatch, `get_member` signature (23 callers), `set_member`, `delete`/`has`/enumeration, `object_builtin` defineProperty/getOwnPropertyDescriptor (~150 lines).
- Tests: run test262 subset for the 27 tests; also add unit tests for getter/setter invocation, `this` binding, descriptor reporting, writable, and prototype inheritance.

### 5.8 Risks / open questions

- Strict mode: engine does not track strictness; setter-on-non-writable behavior can be sloppy (silent no-op) to avoid over-engineering. Document.
- Default descriptor flags: current data descriptors default all flags to `true`; spec defaults are `false`. Changing may break existing tests. Recommend preserving current default-true for `defineProperty` omitted flags initially, or gate behind a separate task.
- Accessor functions in object literals are created as normal function values capturing lexical scope; parser conversion must preserve `this`? Function `this` is determined at call time via `sync_call_value(..., receiver, ...)`, not at definition. Good.
- Recursion/reentrancy: getter calling itself could overflow frames; existing VM has no guard. Not in scope.
- GC: accessor functions stored in `Property::Accessor` must be marked; update `mark_value` traversal.

## 6. Files analyzed (no modifications)

- `dev/bang-runtime/crates/bang-engine/src/parser.rs`
- `dev/bang-runtime/crates/bang-engine/src/ast.rs`
- `dev/bang-runtime/crates/bang-engine/src/compiler.rs`
- `dev/bang-runtime/crates/bang-engine/src/vm.rs`
- `dev/bang-runtime/crates/bang-engine/src/gc.rs`
- `dev/bang-runtime/test262-log.md`
- `dev/bang-runtime/test262-log.md.buckets.txt`

## 7. Agent log / commits

Analysis-only change set: this report plus agent registration. No engine source touched.