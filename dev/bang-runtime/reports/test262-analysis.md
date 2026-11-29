# Starail Test262 analysis

- generated: 2026/11/29/(utc+9)/19/05/30
- source: per-category reports in this directory (see `README.md`).
- runtime semantics were NOT changed; test execution/reporting only.

## Aggregates

| metric | count |
|--------|-------|
| pass | 1432 |
| fail | 3482 |
| skip | 7136 |
| pass rate (pass/(pass+fail)) | 29.1% |

## Observations

- **Symbol**: pass=10 fail=32 skip=56 (pass rate 23.8%). test/built-ins/Symbol
- **Reflect**: pass=9 fail=32 skip=112 (pass rate 22.0%). test/built-ins/Reflect
- **BigInt**: pass=6 fail=24 skip=47 (pass rate 20.0%). test/built-ins/BigInt
- **Proxy**: pass=71 fail=56 skip=184 (pass rate 55.9%). test/built-ins/Proxy
- **Modules**: pass=50 fail=107 skip=598 (pass rate 31.8%). test/language/module-code
- **Iterator**: pass=0 fail=244 skip=440 (pass rate 0.0%). test/built-ins/Iterator
- **Promise**: pass=14 fail=142 skip=576 (pass rate 9.0%). test/built-ins/Promise
- **RegExp**: pass=408 fail=449 skip=1022 (pass rate 47.6%). test/built-ins/RegExp
- **String**: pass=315 fail=568 skip=340 (pass rate 35.7%). test/built-ins/String
- **TypedArray**: pass=102 fail=169 skip=2456 (pass rate 37.6%). TypedArray + ArrayBuffer/DataView/SAB/Atomics
- **Object**: pass=447 fail=1659 skip=1305 (pass rate 21.2%). test/built-ins/Object

## Representative FAIL lines (first 8 per category)

### Symbol

- FAIL `test/built-ins/Symbol/auto-boxing-non-strict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Symbol(100)
- FAIL `test/built-ins/Symbol/for/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/for/description.js`: bang error: assert.sameValue failed: undefined !== test262 ()
- FAIL `test/built-ins/Symbol/species/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/species/subclassing.js`: bang error: assert.sameValue failed: undefined !== function ()
- FAIL `test/built-ins/Symbol/species/builtin-getter-name.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'get')
- FAIL `test/built-ins/Symbol/split/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/toStringTag/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined

### Reflect

- FAIL `test/built-ins/Reflect/defineProperty/define-symbol-properties.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Reflect/defineProperty/return-boolean.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/undefined-own-property.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/getPrototypeOf/skip-own-properties.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/getPrototypeOf/null-prototype.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/construct/return-with-newtarget-argument.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/construct/use-arguments-list.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/construct/return-without-newtarget-argument.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function

### BigInt

- FAIL `test/built-ins/BigInt/proto.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/built-ins/BigInt/asUintN/arithmetic.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/bits-toindex-wrapped-values.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/bits-toindex.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/bigint-tobigint.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/bigint-tobigint-wrapped-values.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/order-of-steps.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/constructor-trailing-leading-spaces.js`: bang error: 捕捉されなかった例外: SyntaxError: Cannot convert string to BigInt

### Proxy

- FAIL `test/built-ins/Proxy/defineProperty/desc-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/resultdesc-return-not-configurable.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/resultdesc-return-configurable.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Proxy/get-fn-realm-recursive.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Proxy/getPrototypeOf/not-extensible-same-proto.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/getPrototypeOf/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/getPrototypeOf/instanceof-custom-return-accepted.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/getPrototypeOf/trap-is-undefined-target-is-proxy.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()

### Modules

- FAIL `test/language/module-code/eval-gtbndng-indirect-update-as_FIXTURE.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/module-code/instn-resolve-err-syntax-1_FIXTURE.js`: 
- FAIL `test/language/module-code/instn-star-props-circular-b_FIXTURE.js`: bang error: Module not found: ./instn-star-props-circular-a_FIXTURE.js
- FAIL `test/language/module-code/instn-named-star-cycle-indirect-x_FIXTURE.js`: bang error: Module not found: ./instn-named-star-cycle-2_FIXTURE.js
- FAIL `test/language/module-code/instn-star-err-not-found-faulty_FIXTURE.js`: bang error: Module not found: ./instn-star-err-not-found-empty_FIXTURE.js
- FAIL `test/language/module-code/instn-star-props-dflt-keep-indirect-reexport_FIXTURE.js`: bang error: Module not found: ./instn-star-props-dflt-keep-indirect-def_FIXTURE.js
- FAIL `test/language/module-code/instn-iee-star-cycle-indirect-x_FIXTURE.js`: bang error: Module not found: ./instn-iee-star-cycle-2_FIXTURE.js
- FAIL `test/language/module-code/instn-star-props-dflt-skip-star-as-named_FIXTURE.js`: bang error: Module not found: ./instn-star-props-dflt-skip-star-as-named-end_FIXTURE.js

### Iterator

- FAIL `test/built-ins/Iterator/proto.js`: bang error: 捕捉されなかった例外: ReferenceError: Iterator is not defined
- FAIL `test/built-ins/Iterator/subclassable.js`: bang error: 捕捉されなかった例外: ReferenceError: Iterator is not defined
- FAIL `test/built-ins/Iterator/zipKeyed/proto.js`: bang error: 捕捉されなかった例外: ReferenceError: Iterator is not defined
- FAIL `test/built-ins/Iterator/zipKeyed/results-object-from-array.js`: bang error: 捕捉されなかった例外: ReferenceError: Iterator is not defined
- FAIL `test/built-ins/Iterator/zipKeyed/suspended-start-iterator-close-calls-next.js`: bang error: 捕捉されなかった例外: ReferenceError: Iterator is not defined
- FAIL `test/built-ins/Iterator/zipKeyed/suspended-start-iterator-close-calls-return.js`: bang error: 捕捉されなかった例外: ReferenceError: Iterator is not defined
- FAIL `test/built-ins/Iterator/zipKeyed/is-function.js`: bang error: 捕捉されなかった例外: ReferenceError: Iterator is not defined
- FAIL `test/built-ins/Iterator/zipKeyed/result-objects-are-fresh.js`: bang error: 捕捉されなかった例外: ReferenceError: Iterator is not defined

### Promise

- FAIL `test/built-ins/Promise/executor-call-context-strict.js`: bang error: assert.sameValue failed: [object Object] !== undefined ()
- FAIL `test/built-ins/Promise/executor-function-extensible.js`: bang error: プロパティアクセス不可: Builtin(PromiseResolve)
- FAIL `test/built-ins/Promise/resolve-function-prototype.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/built-ins/Promise/all/ctx-ctor.js`: bang error: プロパティアクセス不可: Builtin(PromiseAll)
- FAIL `test/built-ins/Promise/all/resolve-before-loop-exit-from-same.js`: bang error: プロパティアクセス不可: Builtin(PromiseAll)
- FAIL `test/built-ins/Promise/all/invoke-resolve-get-once-multiple-calls.js`: bang error: assert.sameValue failed: 0 !== 1 (Got `resolve` only once for each iterated value)
- FAIL `test/built-ins/Promise/all/resolve-before-loop-exit.js`: bang error: プロパティアクセス不可: Builtin(PromiseAll)
- FAIL `test/built-ins/Promise/all/resolve-element-function-extensible.js`: bang error: プロパティアクセス不可: Builtin(PromiseAll)

### RegExp

- FAIL `test/built-ins/RegExp/S15.10.2.8_A2_T2.js`: bang error: assert.sameValue failed: undefined !== 2 (The value of __executed.length is expected to equal the value of __expected.length)
- FAIL `test/built-ins/RegExp/S15.10.2.7_A5_T4.js`: bang error: assert.sameValue failed: undefined !== 1 (The value of __executed.length is expected to equal the value of __expected.length)
- FAIL `test/built-ins/RegExp/S15.10.2.8_A2_T10.js`: bang error: assert.sameValue failed: undefined !== 1 (The value of __executed.length is expected to equal the value of __expected.length)
- FAIL `test/built-ins/RegExp/S15.10.2.6_A6_T3.js`: bang error: assert.sameValue failed: undefined !== 2 (The value of __executed.length is expected to equal the value of __expected.length)
- FAIL `test/built-ins/RegExp/S15.10.2.8_A3_T17.js`: bang error: assert.sameValue failed: undefined !== 3 (The value of __executed.length is expected to equal the value of __expected.length)
- FAIL `test/built-ins/RegExp/S15.10.2.7_A4_T18.js`: bang error: assert.sameValue failed: undefined !== 1 (The value of __executed.length is expected to equal the value of __expected.length)
- FAIL `test/built-ins/RegExp/S15.10.2.8_A3_T26.js`: bang error: assert.sameValue failed: undefined !== 2 (The value of __executed.length is expected to equal the value of __expected.length)
- FAIL `test/built-ins/RegExp/S15.10.2.8_A1_T2.js`: bang error: assert.sameValue failed: undefined !== 2 (The value of __executed.length is expected to equal the value of __expected.length)

### String

- FAIL `test/built-ins/String/fromCodePoint/return-string-value.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/String/fromCodePoint/to-number-conversions.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/String/fromCodePoint/arguments-is-empty.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/String/S15.5.2.1_A1_T17.js`: bang error: 捕捉されなかった例外: Test262Error: #1: __str = new String(1.2345); typeof __str === "object". Actual: typeof __str ===string
- FAIL `test/built-ins/String/S15.5.2.1_A2_T2.js`: bang error: 捕捉されなかった例外: Test262Error: #2: var __str__obj = new String("shocking blue"); String.prototype.__custom__prop = "bor"; __str__obj["__custom__prop"]==="bor". Actual: __str__obj["__custom__prop"]===undefined
- FAIL `test/built-ins/String/S15.5.1.1_A1_T9.js`: bang error: 捕捉されなかった例外: Test262Error: #2: toString=function(){return "__THIS__";}; __str = String(this); __str === "__THIS__". Actual: __str ===[object Object]
- FAIL `test/built-ins/String/S8.12.8_A2.js`: bang error: 捕捉されなかった例外: Test262Error: #1.2: var __obj = {toString: function() {return new Object();}, valueOf: function() {return 1;}}; String(__obj) === "1". Actual: Test262Error: #1.1: var __obj = {toString: function() {return new Object();}, valueOf: function() {return 1;}}; String(__obj) === "1". Actual: [object Object]
- FAIL `test/built-ins/String/S15.5.2.1_A1_T8.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined

### TypedArray

- FAIL `test/built-ins/TypedArray/of/resized-with-out-of-bounds-and-in-bounds-indices.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- FAIL `test/built-ins/TypedArray/from/from-typedarray-into-itself-mapper-makes-result-out-of-bounds.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- FAIL `test/built-ins/TypedArray/from/iterated-array-changed-by-tonumber.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/TypedArray/from/from-typedarray-mapper-makes-result-out-of-bounds.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- FAIL `test/built-ins/TypedArray/from/from-array-mapper-makes-result-out-of-bounds.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- FAIL `test/built-ins/TypedArray/prototype/join/separator-tostring-once-after-resized.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/TypedArray/prototype/values/make-in-bounds-after-exhausted.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/TypedArray/prototype/values/make-out-of-bounds-after-exhausted.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function

### Object

- FAIL `test/built-ins/Object/S9.9_A4.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Object/S15.2.2.1_A4_T1.js`: bang error: assert.sameValue failed: undefined !== [object Object] (The value of n_obj.constructor is expected to equal the value of Boolean)
- FAIL `test/built-ins/Object/defineProperty/15.2.3.6-3-89-1.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Object/defineProperty/15.2.3.6-3-256-1.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Object/defineProperty/15.2.3.6-2-40.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Object/defineProperty/15.2.3.6-3-142.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Bool(true)
- FAIL `test/built-ins/Object/defineProperty/15.2.3.6-3-155.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Object/defineProperty/15.2.3.6-4-392.js`: bang error: 捕捉されなかった例外: ReferenceError: Date is not defined
