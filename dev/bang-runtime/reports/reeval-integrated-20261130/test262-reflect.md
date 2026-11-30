# Test262 Report: Reflect

- date: 2026/11/30/13:50
- engine: starail-engine (`/mnt/e/starail-target-integration-round2/debug/examples/run_file`)
- test262: `/mnt/d/test262`
- dirs: test/built-ins/Reflect
- timeout per file: 10s
- policy: negative = error expected (phase approx); T262_STRICT_NEGATIVE=1 validates phase/error-class via --test262-negative; generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 100 |
| fail | 53 |
| skip | 0 (throws=0 harness=0 flag=0 exclude=0) |

## failure detail

- FAIL `test/built-ins/Reflect/apply/arguments-list-is-not-array-like-but-still-valid.js`: bang error: 捕捉されなかった例外: Test262Error: Actual [] and expected [undefined] should have the same contents
- FAIL `test/built-ins/Reflect/apply/arguments-list-is-not-array-like.js`: bang error: 捕捉されなかった例外: Test262Error: `Reflect.apply(fn, null, {get length() {throw new Test262Error();}})` throws a Test262Error exception Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/apply/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/apply/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/construct/arguments-list-is-not-array-like.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/construct/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/construct/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/construct/newtarget-is-not-constructor-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/defineProperty/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/defineProperty/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/defineProperty/return-abrupt-from-attributes.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/defineProperty/return-abrupt-from-property-key.js`: bang error: 捕捉されなかった例外: TypeError: Property description must be an object
- FAIL `test/built-ins/Reflect/defineProperty/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/deleteProperty/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/deleteProperty/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/deleteProperty/return-abrupt-from-property-key.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/deleteProperty/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/get/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/get/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/get/return-abrupt-from-property-key.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a 
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/return-abrupt-from-property-key.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: TypeError: Proxy getOwnPropertyDescriptor trap must return an object or undefined
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/return-from-accessor-descriptor.js`: bang error: 捕捉されなかった例外: Test262Error: Actual ["configurable", "enumerable", "get", "set"] and expected ["get", "set", "enumerable", "configurable"] should have the same contents
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/return-from-data-descriptor.js`: bang error: 捕捉されなかった例外: Test262Error: Actual ["configurable", "enumerable", "value", "writable"] and expected ["value", "writable", "enumerable", "configurable"] should have the same contents
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/symbol-property.js`: bang error: 捕捉されなかった例外: Test262Error: Actual ["configurable", "enumerable", "value", "writable"] and expected ["value", "writable", "enumerable", "configurable"] should have the same contents
- FAIL `test/built-ins/Reflect/getPrototypeOf/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/getPrototypeOf/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/getPrototypeOf/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: TypeError: Proxy getPrototypeOf trap must return an object or null
- FAIL `test/built-ins/Reflect/has/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/has/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/has/return-abrupt-from-property-key.js`: bang error: プロパティアクセス不可: Bool(false)
- FAIL `test/built-ins/Reflect/has/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/isExtensible/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/isExtensible/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/isExtensible/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/ownKeys/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/ownKeys/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/ownKeys/order-after-define-property.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Str(241)
- FAIL `test/built-ins/Reflect/ownKeys/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: TypeError: Proxy ownKeys trap must return an array
- FAIL `test/built-ins/Reflect/preventExtensions/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/preventExtensions/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/preventExtensions/return-abrupt-from-result.js`: bang error: 捕捉されなかった例外: TypeError: Proxy preventExtensions trap violates invariant
- FAIL `test/built-ins/Reflect/prop-desc.js`: bang error: assert failed: Reflect should be an own property
- FAIL `test/built-ins/Reflect/set/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/set/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/set/return-abrupt-from-property-key.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/set/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/setPrototypeOf/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/setPrototypeOf/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Reflect/setPrototypeOf/return-abrupt-from-result.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Reflect/Symbol.toStringTag.js`: bang error: assert failed: Symbol(Symbol.toStringTag) descriptor value mismatch
