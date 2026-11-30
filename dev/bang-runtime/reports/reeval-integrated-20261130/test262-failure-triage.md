# Starail fresh Test262 failure triage

- generated: 2026/11/30/(utc+9)/19/04/14
- scope: failure detail intersected with frozen ES2022 manifest entries.
- status: partial until every expected category report exists.
- classification is heuristic; runner artifacts and fixture failures are not silently deducted.

## Category totals

| group | category | raw failures | ES2022 in-scope | out-of-scope | fixture failures | negative failures |
|---|---|---:|---:|---:|---:|---:|
| core11 | Symbol | 38 | 38 | 0 | 0 | 0 |
| core11 | Reflect | 53 | 53 | 0 | 0 | 0 |
| core11 | BigInt | 21 | 21 | 0 | 0 | 0 |
| core11 | Proxy | 78 | 78 | 0 | 0 | 0 |
| core11 | Modules | 205 | 202 | 3 | 55 | 1 |
| core11 | Iterator | 566 | 5 | 561 | 0 | 0 |
| core11 | Promise | 219 | 175 | 44 | 0 | 0 |
| core11 | RegExp | 550 | 518 | 32 | 0 | 0 |
| core11 | String | 348 | 332 | 16 | 0 | 0 |
| core11 | TypedArray | 519 | 321 | 198 | 0 | 0 |
| core11 | Object | 1235 | 1219 | 16 | 0 | 0 |
| extras | Array | 1284 | 1258 | 26 | 0 | 0 |
| extras | Function | 195 | 195 | 0 | 0 | 0 |
| extras | Collection | 365 | 153 | 212 | 0 | 0 |
| extras | Number/Math | 125 | 111 | 14 | 0 | 0 |
| extras | Date | 324 | 324 | 0 | 0 | 0 |
| extras | Atomics | 90 | 64 | 26 | 0 | 0 |
| extras | LanguageStrict | 75 | 75 | 0 | 0 | 2 |
| extras | LanguageEval | 219 | 219 | 0 | 0 | 2 |
| extras | LanguageWith | 52 | 52 | 0 | 0 | 0 |
| extras | LanguageClass | 88 | 87 | 1 | 0 | 0 |
| extras | LanguageGenerator | 181 | 181 | 0 | 0 | 0 |
| extras | LanguageIterationEnv | 65 | 65 | 0 | 0 | 0 |

## Failure signatures by category

### Array

| signature | count |
|---|---:|
| type-error | 444 |
| assert-same-value | 232 |
| other | 229 |
| missing-callable | 175 |
| assert-property-or-descriptor | 96 |
| missing-expected-throw | 30 |
| vm-stack-underflow | 28 |
| object-model | 17 |
| range-error | 5 |
| property-descriptor | 2 |

### Atomics

| signature | count |
|---|---:|
| assert-property-or-descriptor | 25 |
| type-error | 15 |
| other | 13 |
| missing-binding-or-harness | 4 |
| missing-expected-throw | 4 |
| range-error | 2 |
| assert-same-value | 1 |

### BigInt

| signature | count |
|---|---:|
| other | 8 |
| assert-property-or-descriptor | 6 |
| type-error | 5 |
| parse-or-syntax | 2 |

### Collection

| signature | count |
|---|---:|
| other | 71 |
| type-error | 33 |
| assert-same-value | 30 |
| assert-property-or-descriptor | 11 |
| missing-expected-throw | 5 |
| vm-stack-underflow | 2 |
| object-model | 1 |

### Date

| signature | count |
|---|---:|
| assert-property-or-descriptor | 139 |
| assert-same-value | 110 |
| missing-expected-throw | 30 |
| type-error | 27 |
| other | 12 |
| range-error | 4 |
| missing-callable | 1 |
| assert-not-same-value | 1 |

### Function

| signature | count |
|---|---:|
| type-error | 100 |
| other | 23 |
| missing-callable | 21 |
| assert-same-value | 20 |
| assert-property-or-descriptor | 16 |
| parse-or-syntax | 7 |
| missing-binding-or-harness | 5 |
| missing-expected-throw | 3 |

### Iterator

| signature | count |
|---|---:|
| type-error | 5 |

### LanguageClass

| signature | count |
|---|---:|
| type-error | 29 |
| assert-same-value | 22 |
| missing-callable | 14 |
| assert-property-or-descriptor | 12 |
| reference-error | 5 |
| other | 2 |
| missing-binding-or-harness | 2 |
| assert-not-same-value | 1 |

### LanguageEval

| signature | count |
|---|---:|
| parse-or-syntax | 140 |
| assert-same-value | 25 |
| assert-property-or-descriptor | 13 |
| other | 13 |
| type-error | 12 |
| missing-binding-or-harness | 8 |
| reference-error | 4 |
| tdz | 2 |
| missing-callable | 1 |
| assert-not-same-value | 1 |

### LanguageGenerator

| signature | count |
|---|---:|
| missing-expected-throw | 58 |
| assert-same-value | 39 |
| type-error | 39 |
| reference-error | 16 |
| missing-callable | 11 |
| assert-property-or-descriptor | 8 |
| parse-or-syntax | 4 |
| other | 3 |
| tdz | 2 |
| missing-binding-or-harness | 1 |

### LanguageIterationEnv

| signature | count |
|---|---:|
| assert-same-value | 23 |
| other | 17 |
| type-error | 10 |
| assert-property-or-descriptor | 6 |
| reference-error | 4 |
| parse-or-syntax | 3 |
| vm-stack-underflow | 2 |

### LanguageStrict

| signature | count |
|---|---:|
| assert-property-or-descriptor | 16 |
| other | 16 |
| assert-same-value | 12 |
| type-error | 11 |
| missing-binding-or-harness | 7 |
| reference-error | 6 |
| parse-or-syntax | 4 |
| object-model | 3 |

### LanguageWith

| signature | count |
|---|---:|
| missing-binding-or-harness | 31 |
| other | 9 |
| assert-same-value | 4 |
| parse-or-syntax | 3 |
| reference-error | 3 |
| missing-expected-throw | 2 |

### Modules

| signature | count |
|---|---:|
| other | 80 |
| tdz | 25 |
| assert-same-value | 22 |
| vm-stack-underflow | 15 |
| missing-callable | 14 |
| reference-error | 12 |
| parse-or-syntax | 12 |
| type-error | 10 |
| module-fixture-resolution | 7 |
| assert-property-or-descriptor | 5 |

### Number/Math

| signature | count |
|---|---:|
| other | 94 |
| assert-property-or-descriptor | 9 |
| range-error | 4 |
| assert-same-value | 3 |
| vm-stack-underflow | 1 |

### Object

| signature | count |
|---|---:|
| type-error | 480 |
| assert-same-value | 314 |
| assert-property-or-descriptor | 295 |
| other | 86 |
| missing-callable | 27 |
| object-model | 7 |
| property-descriptor | 6 |
| missing-expected-throw | 2 |
| range-error | 1 |
| vm-stack-underflow | 1 |

### Promise

| signature | count |
|---|---:|
| other | 51 |
| type-error | 46 |
| assert-property-or-descriptor | 41 |
| assert-same-value | 31 |
| missing-expected-throw | 6 |

### Proxy

| signature | count |
|---|---:|
| type-error | 34 |
| assert-property-or-descriptor | 17 |
| assert-same-value | 10 |
| other | 7 |
| property-descriptor | 3 |
| missing-callable | 2 |
| object-model | 2 |
| missing-expected-throw | 2 |
| missing-binding-or-harness | 1 |

### Reflect

| signature | count |
|---|---:|
| other | 40 |
| type-error | 7 |
| missing-expected-throw | 4 |
| assert-property-or-descriptor | 2 |

### RegExp

| signature | count |
|---|---:|
| assert-same-value | 324 |
| type-error | 55 |
| missing-expected-throw | 53 |
| other | 33 |
| assert-property-or-descriptor | 29 |
| parse-or-syntax | 20 |
| vm-stack-underflow | 2 |
| assert-not-same-value | 1 |
| missing-binding-or-harness | 1 |

### String

| signature | count |
|---|---:|
| other | 114 |
| type-error | 74 |
| vm-stack-underflow | 33 |
| assert-same-value | 28 |
| object-model | 24 |
| property-descriptor | 18 |
| missing-expected-throw | 17 |
| assert-property-or-descriptor | 14 |
| missing-callable | 8 |
| range-error | 2 |

### Symbol

| signature | count |
|---|---:|
| type-error | 12 |
| other | 8 |
| assert-same-value | 7 |
| assert-property-or-descriptor | 5 |
| missing-callable | 3 |
| assert-not-same-value | 2 |
| missing-expected-throw | 1 |

### TypedArray

| signature | count |
|---|---:|
| assert-property-or-descriptor | 84 |
| type-error | 77 |
| missing-binding-or-harness | 75 |
| range-error | 29 |
| other | 29 |
| missing-expected-throw | 12 |
| assert-same-value | 10 |
| vm-stack-underflow | 4 |
| parse-or-syntax | 1 |

## Top failing path prefixes

### Array

| path prefix | failures |
|---|---:|
| `test/built-ins/Array/prototype` | 1158 |
| `test/built-ins/Array/from` | 25 |
| `test/built-ins/Array/length` | 15 |
| `test/built-ins/Array/of` | 11 |
| `test/built-ins/ArrayIteratorPrototype/next` | 9 |
| `test/built-ins/Array/isArray` | 6 |
| `test/built-ins/ArrayIteratorPrototype/Symbol.toStringTag` | 3 |
| `test/built-ins/Array/Symbol.species` | 2 |
| `test/built-ins/Array/15.4.5.1-5-1.js` | 1 |
| `test/built-ins/Array/15.4.5.1-5-2.js` | 1 |
| `test/built-ins/Array/length.js` | 1 |
| `test/built-ins/Array/name.js` | 1 |

### Atomics

| path prefix | failures |
|---|---:|
| `test/built-ins/Atomics/notify` | 18 |
| `test/built-ins/Atomics/wait` | 13 |
| `test/built-ins/Atomics/isLockFree` | 4 |
| `test/built-ins/Atomics/add` | 3 |
| `test/built-ins/Atomics/and` | 3 |
| `test/built-ins/Atomics/compareExchange` | 3 |
| `test/built-ins/Atomics/exchange` | 3 |
| `test/built-ins/Atomics/load` | 3 |
| `test/built-ins/Atomics/or` | 3 |
| `test/built-ins/Atomics/store` | 3 |
| `test/built-ins/Atomics/sub` | 3 |
| `test/built-ins/Atomics/xor` | 3 |

### BigInt

| path prefix | failures |
|---|---:|
| `test/built-ins/BigInt/asIntN` | 5 |
| `test/built-ins/BigInt/asUintN` | 5 |
| `test/built-ins/BigInt/prototype` | 5 |
| `test/built-ins/BigInt/length.js` | 1 |
| `test/built-ins/BigInt/name.js` | 1 |
| `test/built-ins/BigInt/prop-desc.js` | 1 |
| `test/built-ins/BigInt/tostring-throws.js` | 1 |
| `test/built-ins/BigInt/valueof-throws.js` | 1 |
| `test/built-ins/BigInt/wrapper-object-ordinary-toprimitive.js` | 1 |

### Collection

| path prefix | failures |
|---|---:|
| `test/built-ins/Map/prototype` | 23 |
| `test/built-ins/Set/prototype` | 21 |
| `test/built-ins/WeakMap/prototype` | 14 |
| `test/built-ins/WeakSet/prototype` | 10 |
| `test/built-ins/FinalizationRegistry/prototype` | 8 |
| `test/built-ins/Map/Symbol.species` | 4 |
| `test/built-ins/Set/Symbol.species` | 4 |
| `test/built-ins/WeakRef/prototype` | 3 |
| `test/built-ins/Map/get-set-method-failure.js` | 1 |
| `test/built-ins/Map/iterable-calls-set.js` | 1 |
| `test/built-ins/Map/iterator-close-after-set-failure.js` | 1 |
| `test/built-ins/Map/iterator-close-failure-after-set-failure.js` | 1 |

### Date

| path prefix | failures |
|---|---:|
| `test/built-ins/Date/prototype` | 267 |
| `test/built-ins/Date/UTC` | 10 |
| `test/built-ins/Date/parse` | 4 |
| `test/built-ins/Date/15.9.1.15-1.js` | 1 |
| `test/built-ins/Date/coercion-errors.js` | 1 |
| `test/built-ins/Date/coercion-order.js` | 1 |
| `test/built-ins/Date/length.js` | 1 |
| `test/built-ins/Date/name.js` | 1 |
| `test/built-ins/Date/now` | 1 |
| `test/built-ins/Date/prop-desc.js` | 1 |
| `test/built-ins/Date/proto-from-ctor-realm-one.js` | 1 |
| `test/built-ins/Date/proto-from-ctor-realm-two.js` | 1 |

### Function

| path prefix | failures |
|---|---:|
| `test/built-ins/Function/prototype` | 111 |
| `test/built-ins/Function/internals` | 6 |
| `test/built-ins/Function/length` | 6 |
| `test/built-ins/Function/15.3.2.1-10-6gs.js` | 1 |
| `test/built-ins/Function/15.3.2.1-11-1-s.js` | 1 |
| `test/built-ins/Function/15.3.2.1-11-3-s.js` | 1 |
| `test/built-ins/Function/15.3.2.1-11-5-s.js` | 1 |
| `test/built-ins/Function/15.3.5-1gs.js` | 1 |
| `test/built-ins/Function/15.3.5-2gs.js` | 1 |
| `test/built-ins/Function/15.3.5.4_2-10gs.js` | 1 |
| `test/built-ins/Function/15.3.5.4_2-11gs.js` | 1 |
| `test/built-ins/Function/15.3.5.4_2-13gs.js` | 1 |

### Iterator

| path prefix | failures |
|---|---:|
| `test/built-ins/Iterator/prototype` | 5 |

### LanguageClass

| path prefix | failures |
|---|---:|
| `test/language/statements/class` | 87 |

### LanguageEval

| path prefix | failures |
|---|---:|
| `test/language/eval-code/direct` | 186 |
| `test/language/eval-code/indirect` | 33 |

### LanguageGenerator

| path prefix | failures |
|---|---:|
| `test/language/expressions/generators` | 95 |
| `test/language/statements/generators` | 86 |

### LanguageIterationEnv

| path prefix | failures |
|---|---:|
| `test/language/statements/let` | 32 |
| `test/language/statements/for-in` | 17 |
| `test/language/block-scope/leave` | 13 |
| `test/language/block-scope/shadowing` | 3 |

### LanguageStrict

| path prefix | failures |
|---|---:|
| `test/language/directive-prologue/10.1.1-31-s.js` | 1 |
| `test/language/directive-prologue/10.1.1-32-s.js` | 1 |
| `test/language/directive-prologue/14.1-14-s.js` | 1 |
| `test/language/directive-prologue/14.1-4-s.js` | 1 |
| `test/language/directive-prologue/14.1-5-s.js` | 1 |
| `test/language/directive-prologue/14.1-8-s.js` | 1 |
| `test/language/directive-prologue/get-accsr-not-first-runtime.js` | 1 |
| `test/language/directive-prologue/set-accsr-inside-func-expr-runtime.js` | 1 |
| `test/language/directive-prologue/set-accsr-not-first-runtime.js` | 1 |
| `test/language/directive-prologue/set-accsr-runtime.js` | 1 |
| `test/language/global-code/block-decl-strict.js` | 1 |
| `test/language/global-code/decl-func.js` | 1 |

### LanguageWith

| path prefix | failures |
|---|---:|
| `test/language/statements/with` | 52 |

### Modules

| path prefix | failures |
|---|---:|
| `test/language/module-code/top-level-await` | 94 |
| `test/language/module-code/namespace` | 23 |
| `test/language/module-code/ambiguous-export-bindings` | 7 |
| `test/language/module-code/source-phase-import` | 5 |
| `test/language/module-code/eval-export-dflt-cls-anon.js` | 1 |
| `test/language/module-code/eval-export-dflt-cls-name-meth.js` | 1 |
| `test/language/module-code/eval-export-dflt-expr-cls-anon.js` | 1 |
| `test/language/module-code/eval-export-dflt-expr-cls-name-meth.js` | 1 |
| `test/language/module-code/eval-export-dflt-expr-fn-anon.js` | 1 |
| `test/language/module-code/eval-export-dflt-expr-gen-anon.js` | 1 |
| `test/language/module-code/eval-gtbndng-local-bndng-cls.js` | 1 |
| `test/language/module-code/eval-rqstd-abrupt-err-type_FIXTURE.js` | 1 |

### Number/Math

| path prefix | failures |
|---|---:|
| `test/built-ins/Number/prototype` | 20 |
| `test/built-ins/Math/hypot` | 3 |
| `test/built-ins/Number/isFinite` | 2 |
| `test/built-ins/Number/isInteger` | 2 |
| `test/built-ins/Number/isNaN` | 2 |
| `test/built-ins/Number/isSafeInteger` | 2 |
| `test/built-ins/Math/abs` | 2 |
| `test/built-ins/Math/acos` | 2 |
| `test/built-ins/Math/acosh` | 2 |
| `test/built-ins/Math/asin` | 2 |
| `test/built-ins/Math/asinh` | 2 |
| `test/built-ins/Math/atan` | 2 |

### Object

| path prefix | failures |
|---|---:|
| `test/built-ins/Object/defineProperty` | 471 |
| `test/built-ins/Object/defineProperties` | 243 |
| `test/built-ins/Object/prototype` | 141 |
| `test/built-ins/Object/create` | 97 |
| `test/built-ins/Object/getOwnPropertyDescriptor` | 86 |
| `test/built-ins/Object/hasOwn` | 20 |
| `test/built-ins/Object/getPrototypeOf` | 19 |
| `test/built-ins/Object/assign` | 14 |
| `test/built-ins/Object/fromEntries` | 13 |
| `test/built-ins/Object/preventExtensions` | 12 |
| `test/built-ins/Object/seal` | 12 |
| `test/built-ins/Object/getOwnPropertyNames` | 11 |

### Promise

| path prefix | failures |
|---|---:|
| `test/built-ins/Promise/prototype` | 37 |
| `test/built-ins/Promise/all` | 30 |
| `test/built-ins/Promise/allSettled` | 29 |
| `test/built-ins/Promise/any` | 20 |
| `test/built-ins/Promise/race` | 20 |
| `test/built-ins/Promise/resolve` | 9 |
| `test/built-ins/Promise/reject` | 8 |
| `test/built-ins/Promise/Symbol.species` | 2 |
| `test/built-ins/Promise/executor-call-context-strict.js` | 1 |
| `test/built-ins/Promise/executor-function-extensible.js` | 1 |
| `test/built-ins/Promise/executor-function-length.js` | 1 |
| `test/built-ins/Promise/executor-function-name.js` | 1 |

### Proxy

| path prefix | failures |
|---|---:|
| `test/built-ins/Proxy/has` | 12 |
| `test/built-ins/Proxy/defineProperty` | 11 |
| `test/built-ins/Proxy/revocable` | 8 |
| `test/built-ins/Proxy/getOwnPropertyDescriptor` | 7 |
| `test/built-ins/Proxy/set` | 7 |
| `test/built-ins/Proxy/setPrototypeOf` | 6 |
| `test/built-ins/Proxy/deleteProperty` | 5 |
| `test/built-ins/Proxy/construct` | 3 |
| `test/built-ins/Proxy/apply` | 2 |
| `test/built-ins/Proxy/get` | 2 |
| `test/built-ins/Proxy/getPrototypeOf` | 2 |
| `test/built-ins/Proxy/ownKeys` | 2 |

### Reflect

| path prefix | failures |
|---|---:|
| `test/built-ins/Reflect/getOwnPropertyDescriptor` | 7 |
| `test/built-ins/Reflect/defineProperty` | 5 |
| `test/built-ins/Reflect/apply` | 4 |
| `test/built-ins/Reflect/construct` | 4 |
| `test/built-ins/Reflect/deleteProperty` | 4 |
| `test/built-ins/Reflect/has` | 4 |
| `test/built-ins/Reflect/ownKeys` | 4 |
| `test/built-ins/Reflect/set` | 4 |
| `test/built-ins/Reflect/get` | 3 |
| `test/built-ins/Reflect/getPrototypeOf` | 3 |
| `test/built-ins/Reflect/isExtensible` | 3 |
| `test/built-ins/Reflect/preventExtensions` | 3 |

### RegExp

| path prefix | failures |
|---|---:|
| `test/built-ins/RegExp/prototype` | 265 |
| `test/built-ins/RegExp/named-groups` | 17 |
| `test/built-ins/RegExp/match-indices` | 7 |
| `test/built-ins/RegExp/Symbol.species` | 4 |
| `test/built-ins/RegExp/duplicate-named-capturing-groups-syntax.js` | 1 |
| `test/built-ins/RegExp/from-regexp-like-get-ctor-err.js` | 1 |
| `test/built-ins/RegExp/from-regexp-like-get-flags-err.js` | 1 |
| `test/built-ins/RegExp/from-regexp-like-get-source-err.js` | 1 |
| `test/built-ins/RegExp/prop-desc.js` | 1 |
| `test/built-ins/RegExp/S15.10.2.13_A1_T10.js` | 1 |
| `test/built-ins/RegExp/S15.10.2.13_A1_T11.js` | 1 |
| `test/built-ins/RegExp/S15.10.2.13_A1_T12.js` | 1 |

### String

| path prefix | failures |
|---|---:|
| `test/built-ins/String/prototype` | 270 |
| `test/built-ins/String/raw` | 15 |
| `test/built-ins/String/fromCodePoint` | 5 |
| `test/built-ins/String/fromCharCode` | 4 |
| `test/built-ins/String/15.5.5.5.2-1-1.js` | 1 |
| `test/built-ins/String/length.js` | 1 |
| `test/built-ins/String/numeric-properties.js` | 1 |
| `test/built-ins/String/prop-desc.js` | 1 |
| `test/built-ins/String/S15.5.1.1_A1_T12.js` | 1 |
| `test/built-ins/String/S15.5.1.1_A1_T8.js` | 1 |
| `test/built-ins/String/S15.5.1.1_A1_T9.js` | 1 |
| `test/built-ins/String/S15.5.2.1_A1_T1.js` | 1 |

### Symbol

| path prefix | failures |
|---|---:|
| `test/built-ins/Symbol/prototype` | 20 |
| `test/built-ins/Symbol/for` | 5 |
| `test/built-ins/Symbol/keyFor` | 4 |
| `test/built-ins/Symbol/species` | 2 |
| `test/built-ins/Symbol/auto-boxing-non-strict.js` | 1 |
| `test/built-ins/Symbol/desc-to-string.js` | 1 |
| `test/built-ins/Symbol/invoked-with-new.js` | 1 |
| `test/built-ins/Symbol/is-constructor.js` | 1 |
| `test/built-ins/Symbol/length.js` | 1 |
| `test/built-ins/Symbol/name.js` | 1 |
| `test/built-ins/Symbol/symbol.js` | 1 |

### TypedArray

| path prefix | failures |
|---|---:|
| `test/built-ins/DataView/prototype` | 190 |
| `test/built-ins/Atomics/notify` | 18 |
| `test/built-ins/ArrayBuffer/prototype` | 15 |
| `test/built-ins/SharedArrayBuffer/prototype` | 15 |
| `test/built-ins/Atomics/wait` | 13 |
| `test/built-ins/Atomics/isLockFree` | 4 |
| `test/built-ins/TypedArray/from` | 3 |
| `test/built-ins/ArrayBuffer/isView` | 3 |
| `test/built-ins/Atomics/add` | 3 |
| `test/built-ins/Atomics/and` | 3 |
| `test/built-ins/Atomics/compareExchange` | 3 |
| `test/built-ins/Atomics/exchange` | 3 |
