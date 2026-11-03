# RegExp Object and VM Integration Design (Bang!)

Status: design only. No code changes in this document.

## 1. Goal

Add ECMAScript `RegExp` support to Bang! runtime:

- RegExp literals and `new RegExp(pattern, flags)`.
- `RegExp.prototype.exec`, `test`, `toString`, `source`, `flags`, `lastIndex`.
- Mutable `lastIndex` semantics for `g` / `y` flags.
- Integration with Bang! GC, object model, parser, compiler, and VM.

This document is the interface contract for a later implementation pass.

## 2. JavaScript RegExp Semantics Summary

### 2.1 Construction

- `RegExp(pattern, flags)`:
  - `pattern` may be string or another RegExp.
  - If RegExp, its source/flags are reused unless flags is provided.
  - `flags` is a string of unique characters from `gimsuyd`.
  - Invalid pattern or flags throws `SyntaxError`.
- `/pattern/flags` literal creates a new RegExp each evaluation.
- `new RegExp(...)` and call form are equivalent.

### 2.2 Internal slots

A RegExp object has:

- `[[RegExpMatcher]]` (compiled matcher)
- `[[OriginalSource]]`
- `[[OriginalFlags]]`
- `lastIndex` property (writable, defaults to 0)

Derived boolean flags:

- `global` (`g`)
- `ignoreCase` (`i`)
- `multiline` (`m`)
- `dotAll` (`s`)
- `unicode` (`u`)
- `sticky` (`y`)
- `hasIndices` (`d`)

### 2.3 `exec(string)`

Input is converted to string.

- If no `g` or `y`, matching starts at 0 and `lastIndex` is reset to 0.
- If `g` or `y`, matching starts at `lastIndex`.
- `y` requires a match at the exact start position (sticky).
- On match:
  - create result array `[matchedText, ...captureGroups]`
  - set `index`, `input`, and (with `d`) `indices`
  - if `g` or `y`, set `lastIndex` to end of match
- On no match:
  - if `g` or `y`, set `lastIndex = 0`
  - return `null`

### 2.4 `test(string)`

Equivalent to `exec(...) !== null`, including `lastIndex` updates.

### 2.5 `toString()`

Returns `"/" + source + "/" + flags`, with source escaped if needed.

### 2.6 `Symbol.match`, `Symbol.replace`, `Symbol.search`, `Symbol.split`

Optional phase. Initial implementation can provide `exec` and `test` only, then add match/replace/search/split later.

## 3. Bang! VM Value Representation

### 3.1 Recommended representation: new GC cell variant

Do not model RegExp as a plain `Value::Obj` with hidden fields only, because compiled matcher state and `lastIndex` need atomic, GC-safe storage. Recommended:

```rust
// gc.rs
pub enum Value {
    // existing variants...
    RegExp(u32),
}

enum Cell {
    // existing cells...
    RegExp(RegExpData),
}
```

```rust
pub struct RegExpData {
    pub source: String,
    pub flags: String,
    pub last_index: f64,
    pub fields: BTreeMap<String, Value>,   // own data props, incl. __proto__
    pub accessors: BTreeMap<String, Accessor>,
    pub compiled: Option<regex::Regex>,     // cached matcher
}
```

Rationale:

- `Value::RegExp(u32)` participates in GC like `Obj`/`Arr`.
- `lastIndex` is stored in the cell, not a separate side table.
- Compiled matcher can be cached in the cell.
- Object-like property access can reuse the same `fields`/`accessors` mechanism.

### 3.2 Why not `Value::Obj` only

A plain object would work for `lastIndex`, but compiled matcher state would need a VM side table keyed by heap index and manual cleanup on GC sweep. That duplicates GC responsibilities and risks stale entries. The new cell variant keeps ownership in the heap.

### 3.3 GC integration

`gc.rs` changes required in a later implementation:

- `mark_value`: treat `Value::RegExp(i)` like `Value::Obj(i)`:
  - mark `__proto__` and all `fields`/`accessors`.
- `sweep`: no special handling beyond existing cell removal.
- `RegExpData.compiled` is not a GC reference and needs no marking.
- Add helpers:
  - `alloc_regexp(&mut self, source, flags) -> Value`
  - `get_regexp_fields(&self, v) -> Option<&BTreeMap<String, Value>>`
  - `cell_mut_regexp_fields(&mut self, idx) -> Option<&mut BTreeMap<String, Value>>`
  - `cell_mut_regexp(&mut self, idx) -> Option<&mut RegExpData>`

### 3.4 Display / equality / type checks

- `display`: `/source/flags`
- equality: identity by heap index, same as `Obj`
- `typeof`: `"object"`
- `instanceof RegExp`: prototype-chain check through `__proto__`

## 4. VM Integration

### 4.1 Constructor and prototype installation

During VM initialization, create:

- `RegExp.prototype` object, with `__proto__ = Object.prototype`
- methods:
  - `exec` -> `Builtin::RegExpExec`
  - `test` -> `Builtin::RegExpTest`
  - `toString` -> `Builtin::RegExpToString`
- `RegExp` constructor object:
  - `prototype`
  - `name`
  - `__call` -> `Builtin::RegExpCtor`

Store `builtin_protos.insert("RegExp", regexp_proto.clone())`.

### 4.2 New builtins

Add to `Builtin` enum:

- `RegExpCtor`
- `RegExpExec`
- `RegExpTest`
- `RegExpToString`

Each follows existing receiver rules:

- `RegExpCtor`: creates a new `Value::RegExp` from args.
- `RegExpExec`, `RegExpTest`, `RegExpToString`: operate on `this` RegExp object.

### 4.3 Constructor behavior

`RegExpCtor(args)`:

1. Parse pattern:
   - if no args or undefined: pattern = ""
   - if first arg is RegExp and flags omitted: copy source/flags
   - else coerce to string
2. Parse flags:
   - validate unique chars in `gimsuyd`
   - invalid -> throw `SyntaxError`
3. Validate pattern:
   - compile with selected flags
   - invalid -> throw `SyntaxError`
4. Allocate `Value::RegExp` with:
   - `source`
   - `flags`
   - `last_index = 0`
   - `__proto__ = RegExp.prototype`
   - `compiled = Some(regex)`
5. Return the new RegExp.

### 4.4 Method behavior

`RegExpExec(this, input)`:

1. Require `this` is RegExp; otherwise throw TypeError.
2. Coerce input to string.
3. Read `global`, `sticky`, `lastIndex`.
4. Determine start:
   - global/sticky: `lastIndex`
   - else: 0
5. Run compiled matcher at start, respecting sticky.
6. On no match:
   - if global/sticky: set `lastIndex = 0`
   - return `null`
7. On match:
   - build result array
   - if global/sticky: set `lastIndex = match_end`
   - else: `lastIndex = 0`
   - set `index`, `input` (and `indices` if `d`)
   - return result array

`RegExpTest(this, input)`:

- return `RegExpExec(...) !== null`

`RegExpToString(this)`:

- return `"/" + source + "/" + flags`

### 4.5 Property access

VM get/set property paths must handle `Value::RegExp` exactly like `Value::Obj`:

- read own `fields`
- fall back to `__proto__` chain
- allow `lastIndex`, `source`, `flags`, `global`, etc.
- `global` etc. may be computed from `flags` or stored as accessor on prototype.

Recommended: store only `source`, `flags`, `lastIndex` in the cell; expose derived booleans via prototype accessors or compute in property lookup. Initial implementation may store derived booleans as own data fields for simplicity.

## 5. Compiler / Parser Integration

### 5.1 AST

Add to `Expr`:

```rust
RegExp {
    pattern: String,
    flags: String,
}
```

### 5.2 Parser

Map oxc `RegExpLiteral`:

```rust
Expression::RegExpLiteral(r) => Ok(Expr::RegExp {
    pattern: r.regex.pattern.to_string(),
    flags: r.regex.flags.to_string(),
})
```

### 5.3 Compiler

Add opcode:

```rust
Op::ConstRegExp {
    pattern: String,
    flags: String,
}
```

Execution:

```rust
Op::ConstRegExp { pattern, flags } => {
    let v = self.heap.alloc_regexp(pattern, flags)?;
    self.stack.push(v);
}
```

Literal evaluation should validate at runtime (or compile time) and throw SyntaxError on invalid pattern/flags.

### 5.4 Alternative opcode

If minimizing opcode count is preferred, compiler can emit:

```
ConstString(pattern)
ConstString(flags)
NewRegExp
```

with `Op::NewRegExp` popping two strings. `ConstRegExp` is simpler and matches `ConstString`.

## 6. Flag and Matching Engine

### 6.1 Dependency

Add to `bang-engine/Cargo.toml`:

```toml
regex = "1"
```

Notes:

- Rust `regex` does not support all JS RegExp features (lookahead/lookbehind depending version, backreferences).
- For Test262-level correctness, a JS-compatible engine may be needed later.
- Initial scope: support common patterns and flags `gimsuy`.

### 6.2 Flag mapping

| JS flag | regex crate option |
|---|---|
| `i` | case_insensitive |
| `m` | multi_line |
| `s` | dot_matches_new_line |
| `u` | unicode / bytes handling |
| `g` | VM lastIndex handling |
| `y` | sticky handling in VM |
| `d` | capture index tracking |

### 6.3 Compilation cache

Compiled regex should be cached in `RegExpData.compiled`. Recompile only when source or flags change (they are immutable after construction, so compile once).

## 7. Test Plan

- Literal creation: `/abc/.source === "abc"`, flags.
- Constructor: `new RegExp("a", "g")`.
- `exec`: capture groups, index, input.
- `test`: boolean and lastIndex updates.
- `g` flag: repeated exec returns successive matches then null and resets lastIndex.
- `y` flag: sticky matching.
- Invalid pattern throws SyntaxError.
- GC: RegExp objects collected when unreachable; no stale matcher.

## 8. Implementation Order

1. Add `Value::RegExp` and `Cell::RegExp` to `gc.rs`.
2. Add heap helpers and GC marking.
3. Add `Builtin` variants and constructor/method implementations in `vm.rs`.
4. Install `RegExp` prototype/global in VM init.
5. Add `Expr::RegExp` to `ast.rs`.
6. Add parser mapping.
7. Add `Op::ConstRegExp` and compiler emission.
8. Add tests.

## 9. Open Questions

- Whether to support `d` (match indices) in first pass.
- Whether to use Rust `regex` or a JS-specific engine for full Test262.
- How to expose derived flag booleans: computed accessors vs stored fields.
- `RegExp` subclassing and `new.target` handling can be deferred.

## 10. Non-Goals for First Pass

- `Symbol.match/replace/search/split`
- Full Unicode property escapes
- Lookahead/lookbehind if unsupported by engine
- RegExp subclass construction protocol beyond basic `new RegExp`