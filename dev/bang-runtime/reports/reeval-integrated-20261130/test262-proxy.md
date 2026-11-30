# Test262 Report: Proxy

- date: 2026/11/30/13:51
- engine: starail-engine (`/mnt/e/starail-target-integration-round2/debug/examples/run_file`)
- test262: `/mnt/d/test262`
- dirs: test/built-ins/Proxy
- timeout per file: 10s
- policy: negative = error expected (phase approx); T262_STRICT_NEGATIVE=1 validates phase/error-class via --test262-negative; generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 227 |
| fail | 78 |
| skip | 6 (throws=0 harness=5 flag=1 exclude=0) |

## failure detail

- FAIL `test/built-ins/Proxy/apply/trap-is-missing-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/apply/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/construct/return-is-abrupt.js`: bang error: 捕捉されなかった例外: TypeError: Proxy construct trap must return an object
- FAIL `test/built-ins/Proxy/construct/trap-is-missing-target-is-proxy.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/construct/trap-is-undefined-proto-from-newtarget-realm.js`: bang error: assert.sameValue failed: null !== [object Object] ()
- FAIL `test/built-ins/Proxy/create-target-is-not-a-constructor.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/defineProperty/desc-realm.js`: bang error: 捕捉されなかった例外: TypeError: Object.getPrototypeOf: Cannot convert undefined or null to object
- FAIL `test/built-ins/Proxy/defineProperty/return-is-abrupt.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a Object
- FAIL `test/built-ins/Proxy/defineProperty/targetdesc-configurable-desc-not-configurable-realm.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/defineProperty/targetdesc-configurable-desc-not-configurable.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/defineProperty/targetdesc-not-configurable-writable-desc-not-writable.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/defineProperty/targetdesc-undefined-not-configurable-descriptor-realm.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/defineProperty/targetdesc-undefined-not-configurable-descriptor.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/defineProperty/targetdesc-undefined-target-is-not-extensible-realm.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/defineProperty/trap-is-missing-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/defineProperty/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- FAIL `test/built-ins/Proxy/defineProperty/trap-is-undefined-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- FAIL `test/built-ins/Proxy/deleteProperty/return-is-abrupt.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Proxy/deleteProperty/targetdesc-is-configurable-target-is-not-extensible.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/deleteProperty/trap-is-missing-target-is-proxy.js`: bang error: assert failed: 'length' property was deleted from original object
- FAIL `test/built-ins/Proxy/deleteProperty/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/deleteProperty/trap-is-undefined-target-is-proxy.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/enumerate/removed-does-not-trigger.js`: bang error: 反復不可: Proxy(232)
- FAIL `test/built-ins/Proxy/function-prototype.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] (`Object.getPrototypeOf(Proxy)` returns `Function.prototype`)
- FAIL `test/built-ins/Proxy/get/not-same-value-configurable-false-writable-false-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/get/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/get-fn-realm-recursive.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/get-fn-realm.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/null-handler.js`: bang error: getOwnPropertyDescriptor のキー不足
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/result-is-undefined-target-is-not-extensible.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/resultdesc-is-not-configurable-not-writable-targetdesc-is-writable.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/return-is-abrupt.js`: bang error: 捕捉されなかった例外: TypeError: Proxy getOwnPropertyDescriptor trap must return an object or undefined
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/trap-is-missing-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/trap-is-null-target-is-proxy.js`: bang error: assert failed: foo should be an own property
- FAIL `test/built-ins/Proxy/getOwnPropertyDescriptor/trap-is-undefined-target-is-proxy.js`: bang error: assert failed: 0 should be an own property
- FAIL `test/built-ins/Proxy/getPrototypeOf/return-is-abrupt.js`: bang error: 捕捉されなかった例外: TypeError: Proxy getPrototypeOf trap must return an object or null
- FAIL `test/built-ins/Proxy/getPrototypeOf/trap-is-undefined-target-is-proxy.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- FAIL `test/built-ins/Proxy/has/call-object-create.js`: bang error: assert.sameValue failed: undefined !== [object Object] (handler is context)
- FAIL `test/built-ins/Proxy/has/null-handler-using-with.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/built-ins/Proxy/has/return-false-target-not-extensible-using-with.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/built-ins/Proxy/has/return-false-targetdesc-not-configurable-using-with.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/built-ins/Proxy/has/return-is-abrupt-in.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Proxy/has/return-is-abrupt-with.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a 
- FAIL `test/built-ins/Proxy/has/trap-is-missing-target-is-proxy.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/has/trap-is-not-callable-using-with.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/built-ins/Proxy/has/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/has/trap-is-undefined-target-is-proxy.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/has/trap-is-undefined-using-with.js`: bang error: 捕捉されなかった例外: ReferenceError: length is not defined
- FAIL `test/built-ins/Proxy/has/trap-is-undefined.js`: bang error: assert.sameValue failed: false !== true ()
- FAIL `test/built-ins/Proxy/isExtensible/return-is-abrupt.js`: bang error: プロパティアクセス不可: Bool(true)
- FAIL `test/built-ins/Proxy/length.js`: bang error: assert failed: length value mismatch
- FAIL `test/built-ins/Proxy/name.js`: bang error: assert failed: name value mismatch
- FAIL `test/built-ins/Proxy/ownKeys/return-is-abrupt.js`: bang error: 捕捉されなかった例外: TypeError: Proxy ownKeys trap must return an array
- FAIL `test/built-ins/Proxy/ownKeys/trap-is-missing-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- FAIL `test/built-ins/Proxy/preventExtensions/return-is-abrupt.js`: bang error: 捕捉されなかった例外: TypeError: Proxy preventExtensions trap violates invariant
- FAIL `test/built-ins/Proxy/proxy-undefined-newtarget.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/proxy.js`: bang error: assert failed: Proxy should be an own property
- FAIL `test/built-ins/Proxy/revocable/builtin.js`: bang error: assert failed: Object.isExtensible(Proxy.revocable) must return true
- FAIL `test/built-ins/Proxy/revocable/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Proxy/revocable/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Proxy/revocable/revocation-function-extensible.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/revocable/revocation-function-length.js`: bang error: assert failed: length configurability mismatch
- FAIL `test/built-ins/Proxy/revocable/revocation-function-name.js`: bang error: assert failed: name descriptor value mismatch
- FAIL `test/built-ins/Proxy/revocable/revocation-function-prototype.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- FAIL `test/built-ins/Proxy/revocable/tco-fn-realm.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Proxy/set/return-is-abrupt.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a String
- FAIL `test/built-ins/Proxy/set/target-property-is-not-configurable-not-writable-not-equal-to-v.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/set/trap-is-missing-receiver-multiple-calls-index.js`: bang error: 捕捉されなかった例外: Test262Error: getOwnPropertyDescriptor: key present on [[ProxyTarget]] Actual [] and expected ["0", "0", "0"] should have the same contents
- FAIL `test/built-ins/Proxy/set/trap-is-missing-receiver-multiple-calls.js`: bang error: 捕捉されなかった例外: Test262Error: getOwnPropertyDescriptor: key present on [[ProxyTarget]] Actual [] and expected ["foo", "foo", "foo"] should have the same contents
- FAIL `test/built-ins/Proxy/set/trap-is-null-receiver.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- FAIL `test/built-ins/Proxy/set/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/set/trap-is-undefined-target-is-proxy.js`: bang error: assert failed: 
- FAIL `test/built-ins/Proxy/setPrototypeOf/internals-call-order.js`: bang error: assert.sameValue failed: 1 !== 3 ()
- FAIL `test/built-ins/Proxy/setPrototypeOf/return-abrupt-from-get-trap.js`: bang error: 捕捉されなかった例外: TypeError: Proxy setPrototypeOf trap is not callable
- FAIL `test/built-ins/Proxy/setPrototypeOf/return-abrupt-from-isextensible-target.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/setPrototypeOf/return-abrupt-from-target-getprototypeof.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Proxy/setPrototypeOf/return-abrupt-from-trap.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a Object
- FAIL `test/built-ins/Proxy/setPrototypeOf/toboolean-trap-result-true-target-is-extensible.js`: bang error: assert.sameValue failed: 0 !== 1 (true - isExtensible is called)
