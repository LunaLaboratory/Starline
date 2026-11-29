# Test262 Report: Reflect

- date: 2026/11/30/07:20
- engine: starail-engine (`/mnt/e/starail-target-crash31-10-proxy-reflect-t262/debug/examples/run_file`)
- test262: `/mnt/d/test262`
- dirs: test/built-ins/Reflect
- timeout per file: 10s
- policy: negative = error expected (phase approx); generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 36 |
| fail | 54 |
| skip | 63 (throws=0 harness=63 flag=0) |

## failure detail

- FAIL `test/built-ins/Reflect/apply/arguments-list-is-not-array-like.js`: bang error: 捕捉されなかった例外: Test262Error: `Reflect.apply(fn, null, {get length() {throw new Test262Error();}})` throws a Test262Error exception Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/construct/arguments-list-is-not-array-like.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/construct/newtarget-is-not-constructor-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/defineProperty/return-abrupt-from-attributes.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/defineProperty/return-abrupt-from-property-key.js`: bang error: Reflect.defineProperty のディスクリプタ不足
- FAIL `test/built-ins/Reflect/defineProperty/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/defineProperty/return-boolean.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/defineProperty/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/defineProperty/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/deleteProperty/delete-properties.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/deleteProperty/delete-symbol-properties.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/deleteProperty/return-abrupt-from-property-key.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/deleteProperty/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/deleteProperty/return-boolean.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/deleteProperty/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/deleteProperty/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/enumerate/undefined.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/get/return-abrupt-from-property-key.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/get/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a String
- FAIL `test/built-ins/Reflect/get/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/get/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/return-abrupt-from-property-key.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: TypeError: Proxy getOwnPropertyDescriptor trap must return an object or undefined
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/getPrototypeOf/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: TypeError: Proxy getPrototypeOf trap must return an object or null
- FAIL `test/built-ins/Reflect/getPrototypeOf/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/getPrototypeOf/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/has/return-abrupt-from-property-key.js`: bang error: プロパティキーが不正: Obj(224)
- FAIL `test/built-ins/Reflect/has/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/has/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/has/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/isExtensible/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/isExtensible/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/isExtensible/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/ownKeys/order-after-define-property.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Str(235)
- FAIL `test/built-ins/Reflect/ownKeys/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: TypeError: Proxy ownKeys trap must return an array
- FAIL `test/built-ins/Reflect/ownKeys/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/ownKeys/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/preventExtensions/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: TypeError: Proxy preventExtensions trap violates invariant
- FAIL `test/built-ins/Reflect/preventExtensions/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/preventExtensions/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/set/different-property-descriptors.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/set/return-abrupt-from-property-key.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/set/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/set/return-false-if-target-is-not-writable.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/set/symbol-property.js`: bang error: assert.sameValue failed: false !== true (returns true on a successful setting)
- FAIL `test/built-ins/Reflect/set/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/set/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/setPrototypeOf/proto-is-not-object-and-not-null-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/setPrototypeOf/proto-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/setPrototypeOf/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/setPrototypeOf/target-is-not-object-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/setPrototypeOf/target-is-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
