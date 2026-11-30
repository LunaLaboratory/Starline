# ES2022 iterator protocol residuals (crash31-15)

- base: `crash31/15-iterator-protocol` @ `fa1d97c3`
- scope: generic iterator protocol used by `for-of` / `for await...of` / array destructuring (`Destr*` ops) / `yield*`.
- out of scope: ES2025 Iterator helpers (`Iterator.from`, `.map`, `.filter`, `.toArray`, ...). Those algorithms are untouched.

## Fixed residuals

1. **GetMethod** (`crates/starail-engine/src/vm.rs`)
   - `iter_get_method` reads a protocol method via `Get` and requires it to be callable; a non-callable value raises a catchable `TypeError`.
   - `iter_get_iterator` (GetIterator) uses it for `@@iterator`, calls it with the iterable as `this`, and requires an Object result.
   - `iter_next_result` / `iter_close` use GetMethod for `next` / `return` (the latter is optional).
   - Legacy string key `"Symbol(Symbol.iterator)"` is consulted only when no symbol method exists.
2. **IteratorResult validation**
   - `next()` and `return()` results must be Objects (配列・関数・builtin・Proxy を含む). Otherwise a catchable `TypeError` is thrown instead of silently treating the result as `{done:false,value:undefined}`.
   - `done` is interpreted with `ToBoolean` (`self.truthy`), not only `Value::Bool(true)`. Missing / `undefined` / `0` / `''` are incomplete; `1` / `'0'` / `{}` / Symbol are complete.
3. **Close on break / throw / return**
   - `ForOfClose` and `close_destr_iter` now share `iter_close`: `return` is obtained with GetMethod at close time and its result validated. A non-callable or non-object-returning `return()` raises a JS `TypeError` instead of an internal VM error string.
   - An empty array binding pattern (`[] = iterable` / `for ([] of xs)`) now still performs GetIterator + IteratorClose without calling `next()` (ArrayAssignmentPattern `[ ]` semantics).
4. **Custom `Symbol.iterator`**
   - Plain objects with a user-defined `@@iterator`, including one defined on a prototype and returning a separate iterator object whose `next`/`return` use `this`, work in `for-of` and array destructuring; `this` is the iterator for method calls.
   - Applied to `ForOfInit`, `make_destr_iter`, `make_iter_state` (`yield*`), and the async `next` path.

## Regression tests

`crates/starail-engine/tests/iterator_conformance.rs` (new section "Generic ES2022 iterator protocol residuals"):

- `iterator_result_must_be_object`
- `iterator_done_uses_to_boolean`
- `non_callable_iterator_methods_throw`
- `iterator_close_result_must_be_object`
- `empty_array_destructuring_closes_iterator`
- `custom_symbol_iterator_with_prototype_methods`
