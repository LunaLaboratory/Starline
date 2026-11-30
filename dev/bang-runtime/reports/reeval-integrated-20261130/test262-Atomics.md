# Test262 Report: Atomics

- date: 2026/11/30/14:53
- engine: starail-engine (`/mnt/e/starail-target-integration-round2/debug/examples/run_file`)
- test262: `/mnt/d/test262`
- dirs: test/built-ins/Atomics
- timeout per file: 10s
- policy: negative = error expected (phase approx); T262_STRICT_NEGATIVE=1 validates phase/error-class via --test262-negative; generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 60 |
| fail | 90 |
| skip | 239 (throws=0 harness=227 flag=12 exclude=0) |

## failure detail

- FAIL `test/built-ins/Atomics/add/descriptor.js`: bang error: assert failed: add descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/add/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/add/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/and/descriptor.js`: bang error: assert failed: and descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/and/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/and/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/compareExchange/descriptor.js`: bang error: assert failed: compareExchange descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/compareExchange/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/compareExchange/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/exchange/descriptor.js`: bang error: assert failed: exchange descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/exchange/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/exchange/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/isLockFree/corner-cases.js`: bang error: assert.sameValue failed: true !== false (Atomics.isLockFree(1) returns Atomics.isLockFree({valueOf: () => 1}))
- FAIL `test/built-ins/Atomics/isLockFree/descriptor.js`: bang error: assert failed: isLockFree descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/isLockFree/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/isLockFree/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/load/descriptor.js`: bang error: assert failed: load descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/load/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/load/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/notify/bigint/non-bigint64-typedarray-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a RangeError
- FAIL `test/built-ins/Atomics/notify/bigint/non-shared-bufferdata-count-evaluation-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a TypeError
- FAIL `test/built-ins/Atomics/notify/bigint/non-shared-bufferdata-index-evaluation-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a TypeError
- FAIL `test/built-ins/Atomics/notify/bigint/non-shared-bufferdata-returns-0.js`: bang error: 捕捉されなかった例外: TypeError: Atomics target must be a typed array or a SharedArrayBuffer
- FAIL `test/built-ins/Atomics/notify/bigint/null-bufferdata-throws.js`: bang error: 捕捉されなかった例外: Test262Error: An unexpected error occurred when detaching ArrayBuffer: $DETACHBUFFER is not defined
- FAIL `test/built-ins/Atomics/notify/count-symbol-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/notify/count-tointeger-throws-then-wake-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/notify/descriptor.js`: bang error: assert failed: notify descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/notify/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/notify/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/notify/non-int32-typedarray-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a RangeError
- FAIL `test/built-ins/Atomics/notify/non-shared-bufferdata-count-evaluation-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a TypeError
- FAIL `test/built-ins/Atomics/notify/non-shared-bufferdata-index-evaluation-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a TypeError
- FAIL `test/built-ins/Atomics/notify/non-shared-bufferdata-returns-0.js`: bang error: 捕捉されなかった例外: TypeError: Atomics target must be a typed array or a SharedArrayBuffer
- FAIL `test/built-ins/Atomics/notify/non-shared-int-views.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a RangeError
- FAIL `test/built-ins/Atomics/notify/null-bufferdata-throws.js`: bang error: 捕捉されなかった例外: Test262Error: An unexpected error occurred when detaching ArrayBuffer: $DETACHBUFFER is not defined
- FAIL `test/built-ins/Atomics/notify/retrieve-length-before-index-coercion-non-shared-detached.js`: bang error: 捕捉されなかった例外: TypeError: Atomics target must be a typed array or a SharedArrayBuffer
- FAIL `test/built-ins/Atomics/notify/retrieve-length-before-index-coercion-non-shared-resize-to-zero.js`: bang error: 捕捉されなかった例外: TypeError: Atomics target must be a typed array or a SharedArrayBuffer
- FAIL `test/built-ins/Atomics/notify/retrieve-length-before-index-coercion-non-shared.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a RangeError but got a TypeError
- FAIL `test/built-ins/Atomics/notify/retrieve-length-before-index-coercion.js`: bang error: assert.sameValue failed: 0 !== 4 ()
- FAIL `test/built-ins/Atomics/notify/symbol-for-index-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a RangeError
- FAIL `test/built-ins/Atomics/or/descriptor.js`: bang error: assert failed: or descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/or/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/or/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/pause/descriptor.js`: bang error: assert failed: pause should be an own property
- FAIL `test/built-ins/Atomics/pause/length.js`: bang error: 捕捉されなかった例外: TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object
- FAIL `test/built-ins/Atomics/pause/name.js`: bang error: 捕捉されなかった例外: TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object
- FAIL `test/built-ins/Atomics/pause/not-a-constructor.js`: bang error: 捕捉されなかった例外: Test262Error: isConstructor invoked with a non-function value
- FAIL `test/built-ins/Atomics/pause/returns-undefined.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Atomics/prop-desc.js`: bang error: assert failed: Atomics should be an own property
- FAIL `test/built-ins/Atomics/store/descriptor.js`: bang error: assert failed: store descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/store/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/store/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/sub/descriptor.js`: bang error: assert failed: sub descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/sub/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/sub/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/Symbol.toStringTag.js`: bang error: assert failed: Symbol(Symbol.toStringTag) descriptor should be configurable=true
- FAIL `test/built-ins/Atomics/wait/bigint/cannot-suspend-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/wait/bigint/non-bigint64-typedarray-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/wait/bigint/null-bufferdata-throws.js`: bang error: 捕捉されなかった例外: Test262Error: An unexpected error occurred when detaching ArrayBuffer: $DETACHBUFFER is not defined
- FAIL `test/built-ins/Atomics/wait/cannot-suspend-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/wait/descriptor.js`: bang error: assert failed: wait descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/wait/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/wait/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/wait/non-int32-typedarray-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a RangeError
- FAIL `test/built-ins/Atomics/wait/null-bufferdata-throws.js`: bang error: 捕捉されなかった例外: Test262Error: An unexpected error occurred when detaching ArrayBuffer: $DETACHBUFFER is not defined
- FAIL `test/built-ins/Atomics/wait/poisoned-object-for-timeout-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/wait/retrieve-length-before-index-coercion.js`: bang error: assert.sameValue failed: 0 !== 4 ()
- FAIL `test/built-ins/Atomics/wait/symbol-for-index-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a RangeError
- FAIL `test/built-ins/Atomics/wait/symbol-for-timeout-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/wait/symbol-for-value-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/waitAsync/bigint/non-bigint64-typedarray-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `const view = new BigUint64Array(new SharedArrayBuffer(BigUint64Array.BYTES_PER_ELEMENT * 8)); Atomics.waitAsync(view, poisoned, poisoned, poisoned)` throws a TypeError exception Expected a TypeError but got a RangeError
- FAIL `test/built-ins/Atomics/waitAsync/bigint/null-bufferdata-throws.js`: bang error: 捕捉されなかった例外: Test262Error: An unexpected error occurred when detaching ArrayBuffer: $DETACHBUFFER is not defined
- FAIL `test/built-ins/Atomics/waitAsync/bigint/poisoned-object-for-timeout-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(i64a, 0, 0n, poisonedValueOf)` throws a Test262Error exception Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/waitAsync/bigint/symbol-for-index-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(i64a, poisonedValueOf, poisonedValueOf, poisonedValueOf)` throws a Test262Error exception Expected a Test262Error but got a RangeError
- FAIL `test/built-ins/Atomics/waitAsync/bigint/symbol-for-timeout-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(i64a, 0, 0n, poisonedValueOf)` throws a Test262Error exception Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/waitAsync/bigint/symbol-for-value-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(i64a, 0, poisonedValueOf, poisonedValueOf)` throws a Test262Error exception Expected a Test262Error but got a TypeError
- FAIL `test/built-ins/Atomics/waitAsync/descriptor.js`: bang error: assert failed: waitAsync descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/waitAsync/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/waitAsync/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Atomics/waitAsync/non-int32-typedarray-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `const view = new Int16Array( new SharedArrayBuffer(Int16Array.BYTES_PER_ELEMENT * 2) ); Atomics.waitAsync(view, poisoned, poisoned, poisoned)` throws a TypeError exception Expected a TypeError but got a RangeError
- FAIL `test/built-ins/Atomics/waitAsync/null-bufferdata-throws.js`: bang error: 捕捉されなかった例外: Test262Error: An unexpected error occurred when detaching ArrayBuffer: $DETACHBUFFER is not defined
- FAIL `test/built-ins/Atomics/waitAsync/poisoned-object-for-timeout-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(i32a, 0, 0, poisonedValueOf)` throws a Test262Error exception Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/waitAsync/retrieve-length-before-index-coercion.js`: bang error: assert.sameValue failed: 0 !== 4 ()
- FAIL `test/built-ins/Atomics/waitAsync/symbol-for-index-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(i32a, poisonedValueOf, poisonedValueOf, poisonedValueOf)` throws a Test262Error exception Expected a Test262Error but got a RangeError
- FAIL `test/built-ins/Atomics/waitAsync/symbol-for-timeout-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(i32a, 0, 0, poisonedValueOf)` throws a Test262Error exception Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/waitAsync/symbol-for-value-throws.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(i32a, 0, poisonedValueOf, poisonedValueOf)` throws a Test262Error exception Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/waitAsync/validate-arraytype-before-timeout-coercion.js`: bang error: 捕捉されなかった例外: Test262Error: `Atomics.waitAsync(typedArray, 0, 0, timeout)` throws a TypeError exception Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Atomics/xor/descriptor.js`: bang error: assert failed: xor descriptor should be enumerable=false
- FAIL `test/built-ins/Atomics/xor/length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/built-ins/Atomics/xor/name.js`: bang error: 対象がオブジェクトでない
