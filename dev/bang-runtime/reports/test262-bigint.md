# Test262 Report: BigInt

- date: 2026/11/30/10:05
- engine: starail-engine (`/mnt/e/starail-target-crash31-11-bigint-t262/debug/examples/run_file`)
- test262: `/mnt/d/test262`
- dirs: test/built-ins/BigInt
- timeout per file: 10s
- policy: negative = error expected (phase approx); generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 46 |
| fail | 8 |
| skip | 23 (throws=0 harness=23 flag=0) |

## failure detail

- FAIL `test/built-ins/BigInt/asIntN/bigint-tobigint-toprimitive.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert object to primitive value
- FAIL `test/built-ins/BigInt/asIntN/bits-toindex-toprimitive.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert object to primitive value
- FAIL `test/built-ins/BigInt/asUintN/bigint-tobigint-toprimitive.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert object to primitive value
- FAIL `test/built-ins/BigInt/asUintN/bits-toindex-toprimitive.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert object to primitive value
- FAIL `test/built-ins/BigInt/prototype/prop-desc.js`: bang error: assert failed: prototype configurability mismatch
- FAIL `test/built-ins/BigInt/tostring-throws.js`: bang error: 捕捉されなかった例外: SyntaxError: Cannot convert string to BigInt
- FAIL `test/built-ins/BigInt/valueof-throws.js`: bang error: 捕捉されなかった例外: SyntaxError: Cannot convert string to BigInt
- FAIL `test/built-ins/BigInt/wrapper-object-ordinary-toprimitive.js`: bang error: assert.sameValue failed: [object Object] !== 1 (hint: default)
