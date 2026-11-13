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

## 3. Design

### 3.1 Value Enum

Add `Value::Symbol(u32)` where u32 is a symbol ID. Well-known symbols have fixed IDs.

```rust
pub enum Value {
    // ... existing
    Symbol(u32),  // symbol ID
}
```

### 3.2 Symbol Storage

```rust
pub struct SymbolData {
    pub description: Option<String>,
    pub is_well_known: bool,
    pub well_known_id: Option<WellKnownSymbol>,
}
```

Heap stores `Vec<Option<SymbolData>>` indexed by symbol ID.

### 3.3 Well-Known Symbols

```rust
pub enum WellKnownSymbol {
    Match, MatchAll, Search, Replace, Split,
    Iterator, AsyncIterator, HasInstance, IsConcatSpreadable,
    Species, ToPrimitive, ToStringTag, Unscopables,
}
```

Fixed IDs 0..N for well-known. `Symbol.match` returns `Value::Symbol(0)`.

### 3.4 PropertyKey

For now, keep `String` as the primary key type. Symbol-keyed properties stored in a separate map:
```rust
pub struct ObjCell {
    pub fields: BTreeMap<String, Value>,      // string keys
    pub symbol_fields: BTreeMap<u32, Value>,   // symbol keys (by symbol ID)
    pub accessors: BTreeMap<String, Accessor>,  // string accessors
    pub symbol_accessors: BTreeMap<u32, Accessor>, // symbol accessors
}
```

### 3.5 Migration Strategy

Phase 1: Add Value::Symbol and heap storage. Implement Symbol() constructor and Symbol.match etc.
Phase 2: Add symbol-keyed property storage to ObjCell.
Phase 3: Update get_member/set_member to handle Symbol keys.
Phase 4: Migrate well-known symbol string keys ("Symbol(Symbol.match)") to actual Symbol keys.
Phase 5: Update RegExp/String protocol to use Symbol keys.

### 3.6 Well-Known Symbol Singletons

Well-known symbols are created at VM init and stored in a registry:
```rust
pub well_known_symbols: HashMap<WellKnownSymbol, u32>  // maps to symbol ID
```

`Symbol.match` property on Symbol constructor returns the singleton.

## 4. Scope

This is a large change. Phase 1 (Symbol primitive) is the foundation. Full migration to Symbol property keys is a separate effort.

## 5. Implementation Order

1. Add Value::Symbol variant + heap storage
2. Implement Symbol() constructor and Symbol.match etc. as globals
3. Implement Symbol.prototype.toString, description, etc.
4. Add symbol-keyed property storage
5. Update get_member/set_member for Symbol keys
6. Migrate RegExp/String protocol
7. Test262
