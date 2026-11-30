# Test262 Report: Symbol

- date: 2026/11/30/13:50
- engine: starail-engine (`/mnt/e/starail-target-integration-round2/debug/examples/run_file`)
- test262: `/mnt/d/test262`
- dirs: test/built-ins/Symbol
- timeout per file: 10s
- policy: negative = error expected (phase approx); T262_STRICT_NEGATIVE=1 validates phase/error-class via --test262-negative; generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 60 |
| fail | 38 |
| skip | 0 (throws=0 harness=0 flag=0 exclude=0) |

## failure detail

- FAIL `test/built-ins/Symbol/auto-boxing-non-strict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Symbol(100)
- FAIL `test/built-ins/Symbol/desc-to-string.js`: bang error: assert.sameValue failed:  !== toStringvalueOf ()
- FAIL `test/built-ins/Symbol/for/cross-realm.js`: bang error: assert.notSameValue failed: both function ()
- FAIL `test/built-ins/Symbol/for/description.js`: bang error: assert.sameValue failed: [object Object] !== test262 ()
- FAIL `test/built-ins/Symbol/for/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Symbol/for/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Symbol/for/to-string-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Symbol/invoked-with-new.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Symbol/is-constructor.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- FAIL `test/built-ins/Symbol/keyFor/arg-non-symbol.js`: bang error: 捕捉されなかった例外: Test262Error: null Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Symbol/keyFor/cross-realm.js`: bang error: assert.notSameValue failed: both function ()
- FAIL `test/built-ins/Symbol/keyFor/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Symbol/keyFor/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Symbol/length.js`: bang error: assert failed: length should be an own property
- FAIL `test/built-ins/Symbol/name.js`: bang error: assert failed: name should be an own property
- FAIL `test/built-ins/Symbol/prototype/description/is-not-own-property.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Symbol/prototype/description/this-val-non-symbol.js`: bang error: TypeError
- FAIL `test/built-ins/Symbol/prototype/description/this-val-symbol.js`: bang error: TypeError
- FAIL `test/built-ins/Symbol/prototype/description/wrapper.js`: bang error: TypeError
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/length.js`: bang error: 捕捉されなかった例外: TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/name.js`: bang error: 捕捉されなかった例外: TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/prop-desc.js`: bang error: assert failed: Symbol(Symbol.toPrimitive) should be an own property
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/redefined-symbol-wrapper-ordinary-toprimitive.js`: bang error: 捕捉されなかった例外: Test262Error: hint: number Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/removed-symbol-wrapper-ordinary-toprimitive.js`: bang error: assert failed: hint: default
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/this-val-non-obj.js`: bang error: assert.sameValue failed: undefined !== function ()
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/this-val-obj-symbol-wrapper.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/this-val-symbol.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Symbol/prototype/toString/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Symbol/prototype/toString/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Symbol/prototype/toString/toString-default-attributes-non-strict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Symbol(100)
- FAIL `test/built-ins/Symbol/prototype/valueOf/length.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Symbol/prototype/valueOf/name.js`: bang error: 対象がオブジェクトでない
- FAIL `test/built-ins/Symbol/prototype/valueOf/this-val-non-obj.js`: bang error: 捕捉されなかった例外: Test262Error: null Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Symbol/prototype/valueOf/this-val-obj-non-symbol.js`: bang error: 捕捉されなかった例外: Test262Error: ordinary object Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/built-ins/Symbol/prototype/valueOf/this-val-obj-symbol.js`: bang error: assert.sameValue failed: Symbol(s) !== Symbol(s) ()
- FAIL `test/built-ins/Symbol/species/builtin-getter-name.js`: bang error: assert.sameValue failed: Symbol.iterator !== get [Symbol.species] ()
- FAIL `test/built-ins/Symbol/species/subclassing.js`: bang error: assert.sameValue failed: undefined !== function ()
- FAIL `test/built-ins/Symbol/symbol.js`: bang error: assert failed: Symbol should be an own property
