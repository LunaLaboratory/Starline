# RE-9B1: Prototype Chain Foundation Design

## 1. Current State

Bang! runtime has NO prototype chain. Objects are `BTreeMap<String, Value>` (fields). Methods/properties are dispatched via class checks in `get_member_recv` (e.g., `reg_exp_data.contains_key(i)`). Accessors are stored per-object in `cell_accessors`.

## 2. Goal

Introduce `[[Prototype]]` to objects, enabling:
- Own property priority over inherited.
- Prototype chain traversal.
- Accessor getters invoked with original receiver.
- `null` prototype support.

## 3. Design

### 3.1 Storage

Add `proto: Option<u32>` to a new wrapper or store in a side table:
```
proto_table: HashMap<u32, Option<u32>>  // object idx -> prototype idx (None = null)
```
Using a side table avoids modifying GcCell (which affects GC mark).

### 3.2 Prototype Objects

Create prototype objects during VM init:
- `object_prototype: u32` (empty Obj)
- `regexp_prototype: u32` (Obj with accessor entries for source/flags + method entries)

### 3.3 Lookup Algorithm (get_member / get_member_recv)

```
fn get_member_with_proto(&mut self, obj, key) -> Value {
    // 1. Check own properties
    if let Some(v) = self.heap.get_obj(obj).and_then(|m| m.get(key)) { return v; }
    // 2. Check accessors on own
    if let Some(acc) = self.heap.get_accessors(obj).and_then(|m| m.get(key)) {
        if let Some(get) = &acc.get { return self.call_getter(get, obj); }
    }
    // 3. Walk prototype chain
    let mut cur = self.proto_of(obj);
    let mut visited = HashSet::new();
    while let Some(p) = cur {
        if !visited.insert(p) { break; } // cycle guard
        if let Some(v) = self.heap.get_obj(Value::Obj(p)).and_then(|m| m.get(key)) { return v; }
        if let Some(acc) = self.heap.get_accessors(Value::Obj(p)).and_then(|m| m.get(key)) {
            if let Some(get) = &acc.get { return self.call_getter(get, obj); } // receiver = original obj
        }
        cur = self.proto_of(Value::Obj(p));
    }
    Value::Undefined
}
```

### 3.4 RegExp Prototype

`RegExp.prototype` is a special object:
- source → "(?:)"
- flags → ""
- global/ignoreCase/etc. → false
- exec, test, toString → methods
- Its [[Prototype]] is Object.prototype

RegExp instances' [[Prototype]] = RegExp.prototype.

### 3.5 Migration Strategy

1. Phase 1: Add proto_table, set prototypes for RegExp instances only. Keep class-based dispatch as primary (proto is secondary).
2. Phase 2: Move source/flags to RegExp.prototype accessors. Remove from instance fields.
3. Phase 3: Generalize proto lookup to all object types. Remove class-based dispatch gradually.
4. Phase 4: Accessor attribute specification.

### 3.6 Risk Mitigation

- Keep existing class-based dispatch as fallback.
- Only add proto lookup when own property not found.
- Test extensively with existing 275 tests.
- Implement incrementally with builds after each step.
