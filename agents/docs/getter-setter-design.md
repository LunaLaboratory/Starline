# Getter/Setter Detailed Design — Bang! Runtime

Agent: [yuzuki](v1)
Worktree: `fix-getter-setter` (branch `fix/getter-setter`)
Base commit: `4726726`
Scope: design only. No engine source modified.
Source analysis: `analysis/getter-setter:agents/docs/getter-setter-analysis.md`.

## 0. Goals and constraints

- Support JS accessor (getter/setter) properties in object literals and via `Object.defineProperty`, with correct `this` binding on prototype chains.
- Keep GC sound: no leaks of getter/setter functions.
- Design-only deliverable: this document plus a markdown test plan. No changes to `parser.rs`, `ast.rs`, `compiler.rs`, `vm.rs`, `gc.rs`.
- Preserve existing 177 cargo tests and Test262 baseline. Avoid regressions by documenting default-flag and strict-mode choices.

## 1. Final property model — Option A (confirmed)

### 1.1 Decision

**Adopt Option A**: introduce a `Property` enum in `gc.rs` and change `Cell::Obj` to store `BTreeMap<String, Property>`.

Rationale:
- JS semantics distinguish data vs accessor descriptors; flags (`writable`, `enumerable`, `configurable`) are part of the property, not the value. Option A models this directly.
- A single map means enumeration/keys/has/delete operate on one key space; no unioning of parallel maps (Option B's main foot-gun).
- `getOwnPropertyDescriptor` can faithfully report data vs accessor and flags.
- Option B's lower churn is outweighed by error-prone union logic and inability to represent flags per property without a third map.
- The codebase centralizes object field access via `heap.get_obj` / `heap.cell_mut_obj`; updating those two helpers plus `alloc_obj` and `mark_value` covers most call sites mechanically.

### 1.2 Final enum

```rust
// gc.rs
#[derive(Debug, Clone, PartialEq)]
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

Notes:
- `PartialEq` derives through `Value` (already PartialEq). `Rc<FuncData>` equality is pointer equality; acceptable.
- No `writable` on Accessor (spec: accessor descriptors have no `writable`).
- Flags are stored per property, not on the object.

Helper methods recommended on `Property`:

```rust
impl Property {
    pub fn is_data(&self) -> bool { matches!(self, Property::Data { .. }) }
    pub fn is_accessor(&self) -> bool { matches!(self, Property::Accessor { .. }) }
    pub fn data_value(&self) -> Option<&Value> {
        match self { Property::Data { value, .. } => Some(value), _ => None }
    }
}
```

### 1.3 Cell change

```rust
enum Cell {
    Str(String),
    Obj(BTreeMap<String, Property>),   // CHANGED
    Arr(Vec<Value>),
    Func(Rc<FuncData>),
}
```

Heap API signatures:

```rust
pub fn alloc_obj(&mut self, fields: BTreeMap<String, Property>) -> Value;
pub fn cell_mut_obj(&mut self, idx: u32) -> Option<&mut BTreeMap<String, Property>>;
pub fn get_obj(&self, v: &Value) -> Option<&BTreeMap<String, Property>>;
```

### 1.4 Construction sites that must change

- `Op::NewObject` in `vm.rs`: builds map from flat pairs; wrap each value as `Property::Data { value, writable:true, enumerable:true, configurable:true }` to preserve current default-true behavior for object literals (see §7).
- `ObjectAssign`, `ObjSpread`: use `get_member`/`set_member`; reading now yields `Property` and must extract `.value` for data / invoke getter for accessor. With accessor-aware `get_member`, these need no direct map construction beyond reading keys.
- `ObjectGetOwnPropertyDescriptor`: match on `Property`.
- Any object constructor creating via `alloc_obj`: update.

### 1.5 GC mark traversal (GC root)

`mark_value` must traverse every `Value` reachable from a `Property`:

```rust
Cell::Obj(props) => {
    for prop in props.values() {
        match prop {
            Property::Data { value, .. } => self.mark_value(value),
            Property::Accessor { get, set, .. } => {
                if let Some(g) = get { self.mark_value(g); }
                if let Some(s) = set { self.mark_value(s); }
            }
        }
    }
}
```

`__proto__` is now stored as `Property::Data { value: proto, ... }`; traversal above covers it. No separate handling needed.

Sweep unchanged (cell-level). GC root set unchanged: VM stack, frames, globals, built-in protos. Accessor functions reachable only through properties are now marked via the traversal above, fixing a latent leak risk once accessors exist.

## 2. get_member / set_member algorithm with receiver threading

### 2.1 Signature change

`get_member` is currently `&self`. Because accessor invocation needs `&mut self` (sync_call_value), and receiver threading requires passing receiver, change to:

```rust
fn get_member(&mut self, obj: &Value, key: &Value, receiver: &Value) -> Result<Value, String>
```

For top-level member access (`Expr::Member`), receiver = obj. For prototype traversal, pass the **original receiver** down. For `Arr`/`Str`/`Func` branches, receiver is unused but accepted for uniformity.

All callers updated: pass `obj` (or the appropriate receiver) as the third argument. Call sites inside `sync_call_value`/iterators that call `get_member(&v, &key)` become `get_member(&v, &key, &v)`.

`set_member` already takes `obj: Value` by value; keep signature:

```rust
fn set_member(&mut self, obj: Value, key: Value, value: Value) -> Result<(), String>
```

but internally thread `receiver = obj.clone()` initially.

### 2.2 get_member pseudocode (Obj arm)

```
fn get_member(obj, key, receiver):
  name = key_to_string(key)
  if obj is Arr: ... (existing, unchanged; receiver unused)
  if obj is Obj:
    fields = heap.get_obj(obj)
    // generator builtins (existing)
    if name == "next" and fields has __gen: return Method(GeneratorNext, obj)
    if name == "return" and fields has __gen: return Method(GeneratorReturn, obj)

    // OWN property
    if let Some(prop) = fields.get(name):
        match prop:
            Data { value, .. } => return Ok(value.clone())
            Accessor { get, .. } => {
                if let Some(g) = get:
                    return sync_call_value(g.clone(), receiver.clone(), vec![])
                else:
                    return Ok(Undefined)
            }

    // prototype chain — pass original receiver
    if let Some(p) = fields.get("__proto__") and p is Data { value }:
        if heap.get_obj(p) is Some:
            v = get_member(p, key, receiver)   // receiver preserved
            if v != Undefined: return Ok(v)

    return Ok(Undefined)
  if obj is Str/Func: ... (existing)
```

Key correctness point: when an inherited accessor is found, `get_member` is called recursively with the same `receiver`, so the getter's `this` is the original object, not the prototype.

### 2.3 set_member full algorithm (spec-compliant, sloppy mode)

```
fn set_member(receiver_obj, key, value):
  name = key_to_string(key)
  receiver = receiver_obj.clone()

  // own property
  if let Some(prop) = heap.get_obj(receiver).get(name) (mutable borrow ended before calls):
      match prop:
        Data { writable, .. }:
            if writable: set own value = value
            return Ok(())   // sloppy: non-writable is silent no-op
        Accessor { set: Some(s), .. }:
            sync_call_value(s, receiver, vec![value])?; discard
            return Ok(())
        Accessor { set: None, .. }:
            return Ok(())   // sloppy no-op
      (end match)

  // walk prototype chain
  cur = receiver.__proto__ (if Data value)
  found_setter = None
  found_nonwritable = false
  while cur is object:
      if cur has own property name:
          match prop:
            Accessor { set: Some(s), .. } => { found_setter = Some(s); break }
            Accessor { set: None, .. } => { break } // no setter; stop
            Data { writable: false, .. } => { found_nonwritable = true; break }
            Data { writable: true, .. } => { break } // writable data in proto -> create own
          break
      cur = cur.__proto__
  if found_setter: sync_call_value(found_setter, receiver, vec![value])?; return Ok(())
  if found_nonwritable: return Ok(()) // sloppy no-op
  // (accessor without setter already handled as break -> no setter -> fall through? spec no-op)
  // create own data property
  receiver.fields.insert(name, Data { value, writable:true, enumerable:true, configurable:true })
  return Ok(())
```

Notes:
- Borrow checker: fetch setter clone before calling sync_call_value to avoid holding mutable borrow across VM reentrancy.
- In sloppy mode, non-writable and accessor-without-setter assignments are silent no-ops. Engine has no strict-mode tracking, so this is the documented default (see §6).

### 2.4 delete_member / has_property / enum_keys / in

- `delete_member`: remove key from map. Works for accessor (removes whole property). Unchanged logically. Keep current return `Bool(true)`.
- `has_property`: check key presence in the object's map; for prototype chain walk `__proto__`. Current implementation should be updated to check key presence in `Property` map (same as before, since keys unchanged). No behavioral change.
- `enum_keys`: collect keys from map filtered by `!starts_with("__")`. Accessor keys included automatically. Unchanged.
- `in` operator: uses `has_property`. Unchanged.

## 3. AST changes

Extend `ast::ObjectProp`:

```rust
pub enum ObjectProp {
    KeyValue(String, Expr),
    Computed(Expr, Expr),
    Spread(Expr),
    // NEW
    Accessor {
        kind: AccessorKind,   // Get or Set
        key: PropKey,         // Static(String) or Computed(Expr)
        value: Expr,          // function expression
    },
}

pub enum AccessorKind { Get, Set }

pub enum PropKey {
    Static(String),
    Computed(Expr),
}
```

Alternative simpler: keep `KeyValue`/`Computed` shape and add `AccessorGet(String/Expr, Expr)` and `AccessorSet(...)`. But a unified `Accessor { kind, key, value }` is cleaner and matches compiler needs. The implementing agent may choose either; this doc recommends unified.

Parser:
- Handle `PropertyKind::Get` / `Set`.
- For static keys, produce `Accessor { kind, key: Static(name), value }`.
- For computed keys (`{ get [expr]() {} }`), produce `Accessor { kind, key: Computed(expr), value }`.
- `op.value` is already an oxc function expression; convert via existing `convert_expr`.
- Setter parameter is part of the function expression; no special AST change needed.
- Method shorthand (`{ foo() {} }`) stays `KeyValue("foo", FunctionExpr)` via existing path (already Init kind with function value); no change.

## 4. Compiler changes

- `Expr::Object`: handle `ObjectProp::Accessor`.
- No-spread path: accessor cannot be folded into `NewObject(n)` flat pairs (which assume data key/value). Options:
  (a) Desugar: create object with data props via `NewObject`, then for each accessor emit `Peek` (obj), key, fn, and a new op `ObjDefAccessor { kind }`.
  (b) Use `ObjSet`-style post-creation for all props when any accessor present.
- Recommended: add opcode `Op::ObjDefAccessor { kind: AccessorKind }` with stack `[obj, key, fn] -> [obj]` (obj duplicated via Peek), and in VM call `define_accessor(obj, key, kind, fn)`. This mirrors `ObjSet`.
- Spread path: after `NewObject(0)`, for accessor emit `Peek`? Actually ObjSet path pops nothing for obj (uses last). For accessor: compile key expr, compile fn expr, then `Op::ObjDefAccessor { kind }` which reads top three: fn, key, obj (obj from stack last? Need define). To avoid confusion, define `ObjDefAccessor` to pop fn, key, and peek obj? Simpler: make it pop fn and key, and use `stack.last()` as obj (like ObjSet pops value/key and uses last obj). So sequence:
  ```
  // obj already on stack (last)
  <key expr>
  <fn expr>
  Op::ObjDefAccessor { kind }   // pops fn,key; mutates last (obj); pushes nothing
  ```
  This mirrors `ObjSet` (which pops value,key and mutates last). Good.
- For no-spread with accessors: either convert whole object to spread-style (NewObject(0) + per-prop ObjSet/ObjDefAccessor/ObjSpread), or handle accessor specially. Simplest robust: if any accessor present, use spread-style path for all props. Recommended: in compiler, if `props` contains Accessor, force spread-style path. This reuses existing ObjSet/ObjSpread machinery and adds ObjDefAccessor.

VM `define_accessor` (internal helper, not builtin):

```
fn define_accessor(obj, key, kind, fnval):
  name = key_to_string(key)
  idx = obj index
  cell = heap.cell_mut_obj(idx).unwrap()
  // get or create property
  let prop = cell.entry(name).or_insert_with(|| Accessor { get:None, set:None, enumerable:false, configurable:false })
  match prop:
    Accessor { .. } => { set get/set according to kind; keep flags (default false for defineProperty, but for object literal default true,true — see §4.1) }
    Data { .. } => { ??? redefinition from data to accessor. JS allows if configurable. For minimal: replace with Accessor { get/set, enumerable: data.enumerable, configurable: data.configurable } }
  // flags for object-literal accessor: enumerable:true, configurable:true (per spec object literal accessor defaults)
```

Flag defaults differ by creation path:
- Object literal accessor: `enumerable: true, configurable: true` (spec).
- `Object.defineProperty` accessor: `enumerable: false, configurable: false` unless specified (spec).
- `define_accessor` needs a parameter `from_literal: bool` or separate helper. Recommended: compiler path calls `define_accessor(obj, key, kind, fn, /*literal*/ true)` with flags true,true; `defineProperty` builtin calls with flags from descriptor (default false,false).

Implement as two helpers or a flags argument.

## 5. defineProperty descriptor parsing and validation

### 5.1 Signature

Builtin `ObjectDefineProperty(target, key, desc)`.

### 5.2 Algorithm

```
target = args[0]; key = args[1]; desc = args[2]
key_str = to_js_string(key)
if target not object: throw TypeError (or return? current returns error). Keep current behavior: error.
if desc not object: error.

// detect accessor descriptor
has_get = desc.get is Func/Builtin
has_set = desc.get is Func/Builtin
has_value = desc has "value" key
has_writable = desc has "writable" key

if (has_get or has_set) and (has_value or has_writable):
    throw TypeError "Invalid property descriptor"

// flags
enumerable = desc.get("enumerable") if present else <default>
configurable = desc.get("configurable") if present else <default>
// data
writable = desc.get("writable") if present else <default>

if has_get or has_set:
    // accessor descriptor
    get_fn = desc.get("get") if Func/Builtin else None (if present but not function -> TypeError; for minimal, accept only function/undefined)
    set_fn = desc.get("set") similarly
    // redefine existing property if present
    cell = heap.cell_mut_obj(target_idx)
    entry = cell.entry(key_str)
    match entry:
        Occupied(prop):
            // spec: if configurable false, cannot change kind etc. Minimal: overwrite.
            *prop = Accessor { get: get_fn, set: set_fn, enumerable, configurable }
        Vacant:
            insert Accessor { get: get_fn, set: set_fn, enumerable, configurable }
else:
    // data descriptor
    value = desc.get("value") if present else (existing value if redefining else Undefined)
    // spec defaults false; see §7 for Bang's choice
    cell.entry(key_str).or_insert(Data{value:Undefined, writable, enumerable, configurable})
    if present value: set value
    if present writable: set writable
    if present enumerable: set enumerable
    if present configurable: set configurable
    // if descriptor empty ({}): spec no-op? Minimal: apply defaults false -> may wipe. To avoid surprising breakage, if no recognized keys, leave existing. But current code always writes value (Undefined). Keep current-ish: if "value" present update value; flags update only if present; if property absent create with provided or default-true? See §7.
return target
```

### 5.3 Validation rules (documented)

- `get`/`set` must be functions or undefined; non-function throws TypeError.
- Cannot mix `get`/`set` with `value`/`writable` → TypeError.
- `writable` only meaningful for data; ignored/invalid for accessor (if provided with accessor → TypeError per mix rule).
- Redefinition of non-configurable property: spec throws; minimal implementation may overwrite (documented limitation). Recommend at least: if existing property configurable==false and descriptor tries to change enumerable/configurable/writable or kind → throw TypeError. Optional for first pass.

### 5.4 getOwnPropertyDescriptor output shape

```
if property is Data:
  return object {
    value: <value>,
    writable: <bool>,
    enumerable: <bool>,
    configurable: <bool>,
  }
if property is Accessor:
  return object {
    get: <fn or undefined>,
    set: <fn or undefined>,
    enumerable: <bool>,
    configurable: <bool>,
  }
if absent: return Undefined
```

Include `get`/`set` keys even if None as `Undefined` (spec includes them). For test compatibility, include both.

## 6. ObjectAssign / ObjSpread behavior

- `ObjectAssign(target, ...sources)`: current iterates source fields and calls `set_member(target, key, value)`. With accessor support, reading source fields must invoke getters. Current code does `fields = heap.get_obj(src).clone()` then `set_member(target, key, v)` where `v` is the stored `Value` (for data) — for accessor properties, stored value is now a `Property`, not a `Value`. So update:
  - Iterate source keys.
  - For each key, `v = get_member(src, key, src)` (this invokes getter with src as receiver).
  - `set_member(target, key, v)` (this invokes target setter if accessor, else creates data).
- `ObjSpread` in VM: currently `fields = heap.get_obj(src).cloned()` then `set_member(obj, key, v)`. Same fix: for each key call `get_member(src, key_str, src)` instead of reading raw stored value. Or iterate keys and use get_member.
- Enumeration of accessor keys: included automatically since keys are in the map.

## 7. Strict mode handling

Engine has no strict-mode tracking (no `'use strict'` handling; sloppy default everywhere). Document:
- Setter assignment to non-writable / accessor-without-setter / non-extensible: sloppy no-op (silent), never throws. This matches the engine's existing sloppy default for other operations.
- `delete` of non-configurable: sloppy returns true (current behavior). Keep.
- No strict-mode TypeError throws. If strict mode is added later, gate these no-ops behind a strict flag and throw TypeError instead.

## 8. Default descriptor flags decision

Current behavior:
- Object literals: no flags stored (all synthesized as true in getOwnPropertyDescriptor).
- `defineProperty`: current code ignores flags entirely and always reports true; writes value.

Spec behavior:
- Object literal data property: `{writable:true, enumerable:true, configurable:true}`.
- Object literal accessor: `{enumerable:true, configurable:true}`.
- `defineProperty` omitted flags: `false` for all.

Recommendation: **Hybrid to avoid regressions**:
- Object literals: store `writable:true, enumerable:true, configurable:true` for data; `enumerable:true, configurable:true` for accessors. Matches both spec and current synthesized truthy behavior.
- `defineProperty`: preserve current default-true for omitted flags (i.e., if flag omitted, default to `true`) for the initial implementation, because changing to spec-default-false would break existing tests that call `defineProperty({value})` and expect writable/enumerable/configurable true (current getOwnPropertyDescriptor synthesizes true). Document as deviation; schedule a follow-up to switch to spec defaults with test updates.

Rationale: The 27 target tests and existing cargo tests expect truthy flags in several places; flipping defaults risks broad regressions. A separate task can align to spec defaults once accessor tests are green.

## 9. Prototype-chain receiver correctness

- `get_member` must accept and propagate `receiver` (§2.1) so inherited accessors run with the original object as `this`.
- `set_member` uses receiver for setter invocation (§2.3).
- All `get_member` call sites in VM (member access, iterators, for-of, destructuring) pass the object itself as receiver unless a specific receiver is in scope (none currently). For computed member assignment `o[p] = v`, receiver = o.

## 10. Implementation touch surface (for implementer)

- `gc.rs`: `Cell`, `Property`, `alloc_obj`, `cell_mut_obj`, `get_obj`, `mark_value` (~60 lines).
- `ast.rs`: `ObjectProp` + `AccessorKind`/`PropKey` (~15 lines).
- `parser.rs`: ObjectExpression conversion (~20 lines).
- `compiler.rs`: `Expr::Object` + new `Op::ObjDefAccessor` handling (~25 lines).
- `vm.rs`: `Op` enum + dispatch, `get_member` signature (23 callers), `set_member`, `defineProperty`/`getOwnPropertyDescriptor` builtins, `ObjectAssign`/`ObjSpread` (~180 lines).
- Tests: run test262 subset for 27 tests; add unit tests per test plan.

## 11. Open questions

1. Strict mode: engine has none; document sloppy default. If strict mode is added later, revisit no-op behavior.
2. Default flags: recommend default-true for defineProperty initially (§8). Implementer may choose spec-default-false if willing to update tests.
3. Redefinition of non-configurable properties: minimal implementation overwrites; spec throws. Decide whether to implement configurability enforcement in first pass.
4. Object literal method shorthand and accessor interaction with `enum` object literals: compiler's enum object path uses same `ObjectProp`; must handle Accessor there too.
5. `Object.freeze`/`seal`: currently no-ops; not in scope.
6. `get`/`set` as computed keys with accessor kind: parser must handle `op.kind` for computed-key properties. Design covers via `PropKey::Computed`.
7. Whether to add `Op::ObjDefAccessor` or desugar to `Object.defineProperty` calls. Dedicated op recommended for simplicity; desugaring avoids VM changes but requires global builtin lookup machinery. Implementer's choice; dedicated op is cleaner.

## 12. Agent log / commits

Design-only change set: this document plus test plan plus agent registration. No engine source touched.
```

Now create test plan markdown.<|end|><|start|>start to=shell<|channel|>analysis <|constrain|>xml<|message|><rfl:parameter name="command">
cd "D:\Workspace\worktree\fix-getter-setter"; (Get-Content agents/docs/getter-setter-design.md | Measure-Object -Line).Lines