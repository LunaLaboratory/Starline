# RE-10F: Native Symbol Foundation Design

## 1. Current State

Bang! runtime uses `String` as property keys everywhere:
- `BTreeMap<String, Value>` for object fields
- `HashMap<String, Accessor>` for accessors
- Property lookup by string name

Well-known symbols are emulated as string keys like `"Symbol(Symbol.match)"`.

## 2. Goal

Introduce `Symbol` as a primitive value type, distinct from strings, with:
- Unique identity (two symbols with same description are different)
- Well-known symbols (Symbol.match, etc.) as singletons
- PropertyKey = String | Symbol (distinct types)
- Symbol-keyed properties stored separately from string-keyed

## 3. PropertyKey Abstraction

```rust
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PropertyKey {
    String(String),
    Symbol(u32),
}
```

Physical storage remains two maps (string + symbol), but all lookup/set/delete/descriptor/enumeration goes through PropertyKey.

## 4. Value Enum

Add `Value::Symbol(u32)` where u32 is a symbol ID. Well-known symbols have fixed IDs.

## 5. Symbol Storage (Heap)

```rust
pub struct SymbolData {
    pub description: Option<String>,
    pub is_well_known: bool,
}
```

Heap stores `Vec<Option<SymbolData>>` indexed by symbol ID.

## 6. Well-Known Symbols

Fixed IDs 0..N for well-known. `Symbol.match` returns `Value::Symbol(0)`.

Well-known symbols are VM singletons, never GC'd.

## 7. Symbol Boundaries

| Feature | Requirement |
|---------|-------------|
| `Symbol()` | Callable only. `new Symbol()` → TypeError |
| Identity | Same description → different Symbol |
| `Symbol.match` | VM singleton |
| `Symbol.for()` / `Symbol.keyFor()` | Phase 2 (optional) |
| `String(symbol)` | Allowed |
| `"" + symbol` | TypeError (implicit conversion) |
| `typeof symbol` | `"symbol"` |
| `Symbol().description` | `undefined` |
| `Symbol("").description` | `""` |

## 8. Symbol Enumeration Rules

- `Object.keys()` → string keys only
- `Object.getOwnPropertySymbols()` → symbol keys only
- `Reflect.ownKeys()` → all keys (strings + symbols)
- `Object.getOwnPropertyDescriptor` → works with symbol keys
- `Object.defineProperty` → works with symbol keys
- `delete` → works with symbol keys

## 9. Implementation Phases

| Phase | Content | Completion |
|-------|---------|------------|
| 10F-1 | Symbol primitive / heap storage | identity, description, GC |
| 10F-2 | Symbol constructor / prototype | `Symbol()`, `typeof`, conversion rules |
| 10F-3 | PropertyKey abstraction | String/Symbol logical separation |
| 10F-4 | Symbol property storage | get/set/delete |
| 10F-5 | Descriptor / enumeration | Object API |
| 10F-6 | Well-known Symbol | singleton + constructor property |
| 10F-7 | RegExp/String protocol | Native Symbol dispatch |
| 10F-8 | Test262 | Symbol/RegExp tests |

## 10. GC Considerations

- Regular Symbols: GC-managed. Symbol IDs can be reused after collection (with care).
- Well-known Symbols: VM singletons, never collected.
- Global Symbol Registry (Symbol.for): registered symbols persist.
- Symbol ID reuse must avoid conflicts with stale references.

## 11. Migration Strategy

Phase 1: Add Value::Symbol + heap storage. Implement Symbol() constructor.
Phase 2: Add PropertyKey abstraction (logical, not physical).
Phase 3: Add symbol-keyed property storage to ObjCell.
Phase 4: Update get_member/set_member/delete for Symbol keys.
Phase 5: Descriptor/enumeration Object API for Symbol keys.
Phase 6: Well-known symbols as singletons + constructor properties.
Phase 7: Migrate RegExp/String protocol from string emulation to Native Symbol.
Phase 8: Test262.

Do NOT change all string keys to PropertyKey at once. Use PropertyKey as the logical interface while keeping physical storage as two maps.
