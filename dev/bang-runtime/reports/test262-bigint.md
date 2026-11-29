# Test262 Report: BigInt

- date: 2026/11/29/18:49
- engine: starail-engine (`/home/nekomakura/starail-t262/bang-runtime/crates/starail-engine/target/debug/examples/run_file`)
- test262: `/home/nekomakura/test262`
- dirs: test/built-ins/BigInt
- timeout per file: 10s
- policy: negative = error expected (phase approx); harness assert.js/sta.js builtin; skip assert.throws / module / async

| result | count |
|--------|-------|
| pass | 6 |
| fail | 24 |
| skip | 47 (throws=23 harness=24 flag=0) |

## failure detail

- FAIL `test/built-ins/BigInt/proto.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/built-ins/BigInt/asUintN/arithmetic.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/bits-toindex-wrapped-values.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/bits-toindex.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/bigint-tobigint.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/bigint-tobigint-wrapped-values.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asUintN/order-of-steps.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/constructor-trailing-leading-spaces.js`: bang error: 捕捉されなかった例外: SyntaxError: Cannot convert string to BigInt
- FAIL `test/built-ins/BigInt/call-value-of-when-to-string-present.js`: bang error: 捕捉されなかった例外: TypeError: Cannot convert value to BigInt
- FAIL `test/built-ins/BigInt/parseInt/nonexistent.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/constructor-coercion.js`: bang error: オブジェクトキーが不正: Symbol(10)
- FAIL `test/built-ins/BigInt/prototype/valueOf/return.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- FAIL `test/built-ins/BigInt/prototype/valueOf/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/BigInt/prototype/toString/a-z.js`: bang error: 捕捉されなかった例外: TypeError: Cannot mix BigInt and other types
- FAIL `test/built-ins/BigInt/prototype/toString/string-is-code-units-of-decimal-digits-only.js`: bang error: プロパティアクセス不可: BigInt(0)
- FAIL `test/built-ins/BigInt/prototype/toString/radix-2-to-36.js`: bang error: プロパティアクセス不可: BigInt(0)
- FAIL `test/built-ins/BigInt/prototype/toString/default-radix.js`: bang error: プロパティアクセス不可: BigInt(-100)
- FAIL `test/built-ins/BigInt/asIntN/arithmetic.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asIntN/bits-toindex-wrapped-values.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asIntN/bits-toindex.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asIntN/bigint-tobigint.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asIntN/bigint-tobigint-wrapped-values.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/asIntN/order-of-steps.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/BigInt/constructor-empty-string.js`: bang error: 捕捉されなかった例外: SyntaxError: Cannot convert string to BigInt
