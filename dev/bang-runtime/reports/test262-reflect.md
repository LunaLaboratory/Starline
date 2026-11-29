# Test262 Report: Reflect

- date: 2026/11/29/18:49
- engine: starail-engine (`/home/nekomakura/starail-t262/bang-runtime/crates/starail-engine/target/debug/examples/run_file`)
- test262: `/home/nekomakura/test262`
- dirs: test/built-ins/Reflect
- timeout per file: 10s
- policy: negative = error expected (phase approx); harness assert.js/sta.js builtin; skip assert.throws / module / async

| result | count |
|--------|-------|
| pass | 9 |
| fail | 32 |
| skip | 112 (throws=48 harness=64 flag=0) |

## failure detail

- FAIL `test/built-ins/Reflect/defineProperty/define-symbol-properties.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Reflect/defineProperty/return-boolean.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/getOwnPropertyDescriptor/undefined-own-property.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/getPrototypeOf/skip-own-properties.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/getPrototypeOf/null-prototype.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/construct/return-with-newtarget-argument.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/construct/use-arguments-list.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/construct/return-without-newtarget-argument.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/has/return-boolean.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/set/set-value-on-accessor-descriptor-with-receiver.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] (target.p set is called with receiver as `this`)
- FAIL `test/built-ins/Reflect/set/different-property-descriptors.js`: bang error: assert.sameValue failed: true !== false (target has no own `p` and receiver.p has an accessor descriptor)
- FAIL `test/built-ins/Reflect/set/set-value-on-data-descriptor.js`: bang error: assert.sameValue failed: 42 !== 43 (with a receiver, does not set a value on target)
- FAIL `test/built-ins/Reflect/set/return-false-if-receiver-is-not-writable.js`: bang error: assert.sameValue failed: true !== false (returns false)
- FAIL `test/built-ins/Reflect/set/call-prototype-property-set.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/set/return-false-if-target-is-not-writable.js`: bang error: assert.sameValue failed: true !== false (returns false)
- FAIL `test/built-ins/Reflect/set/receiver-is-not-object.js`: bang error: assert.sameValue failed: true !== false (returns false)
- FAIL `test/built-ins/Reflect/set/symbol-property.js`: bang error: assert.sameValue failed: 42 !== 43 (with a receiver, does not set a value on target)
- FAIL `test/built-ins/Reflect/setPrototypeOf/return-true-if-proto-is-current.js`: bang error: assert.sameValue failed: false !== true ()
- FAIL `test/built-ins/Reflect/setPrototypeOf/return-true-if-new-prototype-is-set.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/setPrototypeOf/return-false-if-target-is-not-extensible.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/setPrototypeOf/return-false-if-target-and-proto-are-the-same.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/built-ins/Reflect/setPrototypeOf/return-false-if-target-is-prototype-of-proto.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/deleteProperty/delete-symbol-properties.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/deleteProperty/return-boolean.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/deleteProperty/delete-properties.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/enumerate/undefined.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/get/return-value.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/get/return-value-from-receiver.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/apply/call-target.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/apply/return-target-call-result.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Reflect/ownKeys/return-on-corresponding-order.js`: bang error: assert.sameValue failed: 9 !== 7 ()
- FAIL `test/built-ins/Reflect/ownKeys/return-on-corresponding-order-large-index.js`: bang error: オブジェクトキーが不正: Symbol(100)
