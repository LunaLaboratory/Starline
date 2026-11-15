# RE-10F-4B Iterator Lookup Audit

## Symbol(Symbol.xxx) String Key Usage

| Line | Context | Usage |
|------|---------|-------|
| 779 | Symbol object creation | `symbol_obj.insert("iterator", Value::StrHost("Symbol(Symbol.iterator)"))` — well-known symbol as string |
| 2260 | for-of destructuring | `let sym_key = Value::StrHost("Symbol(Symbol.iterator)".to_string())` — iterator acquisition |
| 4514 | destructuring rest | `let sym_key = Value::StrHost("Symbol(Symbol.iterator)".to_string())` — iterator acquisition |
| 4600 | array destructuring | `let sym_key = Value::StrHost("Symbol(Symbol.iterator)".to_string())` — iterator acquisition |
| 5891 | String.prototype.split | `m.get("Symbol(Symbol.split)")` — Symbol protocol dispatch |
| 6302 | String.prototype.match | `m.get("Symbol(Symbol.match)")` — Symbol protocol dispatch |
| 6383 | String.prototype.search | `m.get("Symbol(Symbol.search)")` — Symbol protocol dispatch |
| 6419 | String.prototype.replace | `m.get("Symbol(Symbol.replace)")` — Symbol protocol dispatch |
| 6528 | String.prototype.matchAll | `m.get("Symbol(Symbol.matchAll)")` — Symbol protocol dispatch |

## Key Insight

The runtime uses string keys `"Symbol(Symbol.xxx)"` as an emulation of well-known symbols. Objects store properties under these string keys. When `Symbol.iterator` (currently `Value::StrHost("Symbol(Symbol.iterator)")`) is used as a property key, it converts to the string `"Symbol(Symbol.iterator)"` and looks up the string-keyed property.

For Native Symbol, `Symbol.iterator` will be `Value::Symbol(2)`. The property lookup must check symbol-keyed storage first. But well-known symbol properties are currently stored under string keys, not symbol keys.

## Migration Strategy

1. **Phase 1 (RE-10F-4B)**: Implement Symbol key get/set using symbol_fields/symbol_accessors. Keep string-keyed properties working.
2. **Phase 2 (RE-10G)**: Migrate well-known symbol properties from string keys to symbol keys. Update all `m.get("Symbol(Symbol.xxx)")` calls to use `Value::Symbol(id)`.
3. **Phase 3**: Remove string emulation.

## Current State

- Symbol storage (symbol_fields, symbol_accessors) is in place (commit 46956d56).
- Symbol key get/set is NOT yet integrated (causes test regression).
- String-based well-known symbol emulation is still active.

## Next Steps

1. Implement Symbol key get (check symbol_fields, then fall through to string keys for backward compat)
2. Implement Symbol key set (store in symbol_fields)
3. Implement Symbol key delete
4. Add prototype chain Symbol lookup
5. Test with `iter_destructure_no_close_on_complete` and other iterator tests
