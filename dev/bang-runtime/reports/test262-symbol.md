# Test262 Report: Symbol

- date: 2026/11/29/19:06
- engine: starail-engine (`/home/nekomakura/starail-t262/bang-runtime/crates/starail-engine/target/debug/examples/run_file`)
- test262: `/home/nekomakura/test262`
- dirs: test/built-ins/Symbol
- timeout per file: 10s
- policy: negative = error expected (phase approx); harness assert.js/sta.js builtin; skip assert.throws / module / async

| result | count |
|--------|-------|
| pass | 10 |
| fail | 32 |
| skip | 56 (throws=15 harness=41 flag=0) |

## failure detail

- FAIL `test/built-ins/Symbol/auto-boxing-non-strict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Symbol(100)
- FAIL `test/built-ins/Symbol/for/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/for/description.js`: bang error: assert.sameValue failed: undefined !== test262 ()
- FAIL `test/built-ins/Symbol/species/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/species/subclassing.js`: bang error: assert.sameValue failed: undefined !== function ()
- FAIL `test/built-ins/Symbol/species/builtin-getter-name.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'get')
- FAIL `test/built-ins/Symbol/split/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/toStringTag/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/dispose/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/constructor.js`: bang error: assert.sameValue failed: undefined !== [object Object] (The value of `Object.getPrototypeOf(Symbol('66')).constructor` is `Symbol`)
- FAIL `test/built-ins/Symbol/hasInstance/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/keyFor/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/iterator/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/prototype/intrinsic.js`: bang error: assert.sameValue failed: [object Object] !== undefined (`Object.getPrototypeOf(Symbol('66'))` returns `Symbol.prototype`)
- FAIL `test/built-ins/Symbol/prototype/description/this-val-symbol.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'get')
- FAIL `test/built-ins/Symbol/prototype/description/wrapper.js`: bang error: assert.sameValue failed: undefined !== test (The value of symbol.description is "test")
- FAIL `test/built-ins/Symbol/prototype/description/is-not-own-property.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/this-val-obj-symbol-wrapper.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Symbol/prototype/Symbol.toPrimitive/this-val-symbol.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Symbol/prototype/valueOf/this-val-symbol.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'valueOf')
- FAIL `test/built-ins/Symbol/prototype/valueOf/this-val-obj-symbol.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'valueOf')
- FAIL `test/built-ins/Symbol/prototype/toString/toString.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/built-ins/Symbol/prototype/toString/toString-default-attributes-non-strict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Symbol(100)
- FAIL `test/built-ins/Symbol/toPrimitive/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/isConcatSpreadable/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/unscopables/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/replace/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/matchAll/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/match/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/asyncDispose/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/asyncIterator/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- FAIL `test/built-ins/Symbol/search/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
