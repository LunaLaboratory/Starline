# Test262 Report: BigInt

- date: 2026/11/30/13:50
- engine: starail-engine (`/mnt/e/starail-target-integration-round2/debug/examples/run_file`)
- test262: `/mnt/d/test262`
- dirs: test/built-ins/BigInt
- timeout per file: 10s
- policy: negative = error expected (phase approx); T262_STRICT_NEGATIVE=1 validates phase/error-class via --test262-negative; generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 56 |
| fail | 21 |
| skip | 0 (throws=0 harness=0 flag=0 exclude=0) |

## failure detail

- FAIL `test/built-ins/BigInt/asIntN/asIntN.js`: bang error: assert failed: asIntN descriptor should be enumerable=false
- FAIL `test/built-ins/BigInt/asIntN/bigint-tobigint-toprimitive.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert object to primitive value
- FAIL `test/built-ins/BigInt/asIntN/bits-toindex-toprimitive.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert object to primitive value
- FAIL `test/built-ins/BigInt/asIntN/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/BigInt/asIntN/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/BigInt/asUintN/asUintN.js`: bang error: assert failed: asUintN descriptor should be enumerable=false
- FAIL `test/built-ins/BigInt/asUintN/bigint-tobigint-toprimitive.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert object to primitive value
- FAIL `test/built-ins/BigInt/asUintN/bits-toindex-toprimitive.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert object to primitive value
- FAIL `test/built-ins/BigInt/asUintN/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/BigInt/asUintN/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/BigInt/length.js`: bang error: assert failed: length descriptor should be writable=false
- FAIL `test/built-ins/BigInt/name.js`: bang error: assert failed: name descriptor should be writable=false
- FAIL `test/built-ins/BigInt/prop-desc.js`: bang error: assert failed: BigInt should be an own property
- FAIL `test/built-ins/BigInt/prototype/Symbol.toStringTag.js`: bang error: assert failed: Symbol(Symbol.toStringTag) descriptor should be enumerable=false
- FAIL `test/built-ins/BigInt/prototype/toString/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/BigInt/prototype/toString/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/BigInt/prototype/valueOf/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/BigInt/prototype/valueOf/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/BigInt/tostring-throws.js`: bang error: 捕捉されなかった例外: SyntaxError: Cannot convert string to BigInt
- FAIL `test/built-ins/BigInt/valueof-throws.js`: bang error: 捕捉されなかった例外: SyntaxError: Cannot convert string to BigInt
- FAIL `test/built-ins/BigInt/wrapper-object-ordinary-toprimitive.js`: bang error: 捕捉されなかった例外: Test262Error: hint: number Expected a TypeError to be thrown but no exception was thrown at all
