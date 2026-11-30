# Test262 Report: LanguageWith

- date: 2026/11/30/06:45
- engine: starail-engine (`/mnt/e/starail-target-crash30-10-strict-eval/debug/examples/run_file`)
- test262: `/home/nekomakura/test262`
- dirs: test/language/statements/with
- timeout per file: 5s
- policy: negative = error expected (phase approx); generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 120 |
| fail | 55 |
| skip | 6 (throws=0 harness=6 flag=0) |

## failure detail

- FAIL `test/language/statements/with/set-mutable-binding-binding-deleted-with-typed-array-in-proto-chain-strict-mode.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/with/S12.10_A1.6_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.10_T4.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.8_T4.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.3_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.5_T5.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===a
- FAIL `test/language/statements/with/S12.10_A1.10_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.7_T4.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.4_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A3.4_T4.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===x1
- FAIL `test/language/statements/with/S12.10_A1.1_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/unscopables-prop-get-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/language/statements/with/S12.10_A3.4_T5.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===a
- FAIL `test/language/statements/with/S12.10_A1.12_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.4_T4.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===x1
- FAIL `test/language/statements/with/S12.10_A1.7_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.10_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/get-mutable-binding-binding-deleted-in-get-unscopables-strict-mode.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/with/S12.10_A1.2_T4.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.3_T4.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.2_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/12.10.1-8-s.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError but got a ReferenceError
- FAIL `test/language/statements/with/S12.10_A1.3_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/unscopables-get-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/language/statements/with/cptn-nrml.js`: bang error: assert.sameValue failed: 1 !== undefined ()
- FAIL `test/language/statements/with/S12.10_A1.1_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.12_T4.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.12_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/12.10.1-5-s.js`: bang error: 捕捉されなかった例外: ReferenceError: Function is not defined
- FAIL `test/language/statements/with/unscopables-inc-dec.js`: bang error: assert.sameValue failed: 0 !== 1 ()
- FAIL `test/language/statements/with/S12.10_A1.8_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.11_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: parseInt is not defined
- FAIL `test/language/statements/with/S12.10_A1.9_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.5_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/12.10.1-10-s.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/with/cptn-abrupt-empty.js`: bang error: assert.sameValue failed: 6 !== undefined ()
- FAIL `test/language/statements/with/S12.10_A3.5_T4.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===x1
- FAIL `test/language/statements/with/S12.10_A1.4_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.11_T4.js`: bang error: 捕捉されなかった例外: Test262Error: #0: result === "value". Actual:  result ===ReferenceError: parseInt is not defined
- FAIL `test/language/statements/with/S12.10_A1.7_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/set-mutable-binding-binding-deleted-in-get-unscopables.js`: bang error: assert.sameValue failed: 0 !== 1 (get [Symbol.unscopables] called once)
- FAIL `test/language/statements/with/binding-blocked-by-unscopables.js`: bang error: assert.sameValue failed: 1 !== 0 (literal `true` value)
- FAIL `test/language/statements/with/S12.10_A1.2_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.6_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/has-property-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a
- FAIL `test/language/statements/with/set-mutable-binding-binding-deleted-in-get-unscopables-strict-mode.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/with/S12.10_A1.11_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: parseInt is not defined
- FAIL `test/language/statements/with/get-mutable-binding-binding-deleted-in-get-unscopables.js`: bang error: assert.sameValue failed: 0 !== 1 (get [Symbol.unscopables] called once)
- FAIL `test/language/statements/with/S12.10_A1.5_T4.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===x1
- FAIL `test/language/statements/with/S12.10_A1.9_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.8_T1.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.5_T2.js`: bang error: 捕捉されなかった例外: ReferenceError: p5 is not defined
- FAIL `test/language/statements/with/S12.10_A1.4_T5.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===a
- FAIL `test/language/statements/with/S12.10_A3.5_T5.js`: bang error: 捕捉されなかった例外: Test262Error: #1: p1 === 1. Actual:  p1 ===a
- FAIL `test/language/statements/with/12.10.1-4-s.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError but got a ReferenceError
