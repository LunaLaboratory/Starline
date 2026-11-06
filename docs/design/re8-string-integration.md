# RE-8: String.prototype Integration Design

## 1. Overview

String.prototype methods that accept RegExp need to invoke the RegExp's Symbol methods. This requires:
- Symbol.match, Symbol.search, Symbol.replace, Symbol.split on RegExp.prototype
- String.prototype.match/search/replace/split dispatching to RegExp's Symbol methods
- Fallback for non-RegExp (string) arguments

## 2. Architecture

### 2.1 RegExp Symbol Methods

RegExp.prototype should have:
- `@@match` (Symbol.match): returns array of matches or null
- `@@search`: returns index of first match or -1
- `@@replace`: returns replaced string
- `@@split`: returns array of substrings

### 2.2 String.prototype Methods

String.prototype.match/replace/search/split:
1. If argument has Symbol.match (etc.), call it with (this, ...args).
2. Otherwise, convert argument to string and do string-based operation.

### 2.3 Implementation Strategy

Phase RE-8A: Design Symbol dispatch (this doc)
Phase RE-8B: Implement RegExp.prototype[@@match] and String.prototype.match
Phase RE-8C: Implement Symbol.search and String.prototype.search
Phase RE-8E: Implement Symbol.replace and String.prototype.replace
Phase RE-8F: Implement Symbol.split and String.prototype.split

## 3. Current State

- String methods: toUpperCase, toLowerCase, indexOf, slice, charAt, includes, trim, split, toLowerCase, etc.
- RegExp: exec, test, toString, flags, lastIndex, capture groups, /d indices
- Symbol: not implemented as a value type
- Symbol.match etc: not implemented

## 4. Implementation Notes

- Symbol can be represented as a special string-like value or a new Value variant.
- For RE-8, we can implement Symbol.match as a well-known symbol string key.
- String.prototype.match checks if the argument has a `Symbol.match` property (a function). If so, call it.
- RegExp.prototype[@@match] implements the actual matching logic.

## 5. Key Behaviors

### String.prototype.match(regexp)
- If regexp has Symbol.match, call regexp[Symbol.match](this).
- Otherwise, convert regexp to string, create new RegExp, call its @@match.

### RegExp.prototype[@@match](str)
- If not global: exec once, return array or null.
- If global: exec repeatedly, collect matches, return array or null.
- Sets lastIndex appropriately.

### String.prototype.search(regexp)
- Similar to match but returns index.

### String.prototype.replace(searchValue, replaceValue)
- If searchValue has Symbol.replace, call it.
- Otherwise string-based replace.

### String.prototype.split(separator, limit)
- If separator has Symbol.split, call it.
- Otherwise string-based split.

## 6. Implementation Order

1. RE-8A: Design (this doc) ✅
2. RE-8B: RegExp.prototype[@@match] + String.prototype.match
3. RE-8C: Symbol.search + String.prototype.search
4. RE-8E: Symbol.replace + String.prototype.replace
5. RE-8F: Symbol.split + String.prototype.split
6. RE-8G: Test262

For Bang!, Symbol can be initially implemented as a string key ("Symbol(Symbol.match)") since the VM already uses StrHost for symbol-like keys. The existing code uses "Symbol(Symbol.iterator)" as a string key. So we can use "Symbol(Symbol.match)" etc.
'''
open(p, "w", encoding="utf-8").write(s)
print("done")