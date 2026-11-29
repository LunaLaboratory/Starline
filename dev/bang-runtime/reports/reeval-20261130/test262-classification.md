# Starail Test262 re-evaluation failure classification (2026/11/30)

- Source: `test262-<cat>.md` FAIL lines in this directory (re-eval against `/mnt/d/test262`).
- Classes (priority order): harness ($262/assert.throws/harness/Test262Error) > Modules > Proxy > Atomics > Intl > TypedArray > UTF-16 > other.
- `harness skip` here means a failure attributable to harness gaps; the runner's explicit skip counts are reported separately in `test262-summary.md`/per-category reports.
- Runtime semantics unchanged; classification is keyword-based on test path + first error line.
- Caveat: `_FIXTURE.js` files under `test/language/module-code` are helper fixtures but the runner currently treats them as tests; many `Modules` failures are fixture resolution (`Module not found: ./..._FIXTURE.js`) rather than engine regressions. Runner skip/negative policy is unchanged to keep counts comparable with prior reports.
- U+FFFD emitted by the engine for lone UTF-16 surrogates is rendered as `<U+FFFD>` in reports (runner now sanitises failure details; no runtime change).

| category | harness | UTF-16 | Intl | Atomics | Proxy | Modules | TypedArray | other | total FAIL |
|----------|--------:|-------:|-----:|--------:|------:|--------:|-----------:|------:|-----------:|
| Symbol | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 15 | **32** |
| Reflect | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 25 | **25** |
| BigInt | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 22 | **24** |
| Proxy | 7 | 0 | 0 | 0 | 40 | 0 | 0 | 0 | **47** |
| Modules | 0 | 0 | 0 | 0 | 0 | 107 | 0 | 0 | **107** |
| Iterator | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 243 | **244** |
| Promise | 3 | 0 | 0 | 0 | 1 | 0 | 0 | 138 | **142** |
| RegExp | 3 | 2 | 0 | 0 | 0 | 0 | 0 | 431 | **436** |
| String | 101 | 7 | 46 | 0 | 0 | 0 | 0 | 403 | **557** |
| TypedArray | 4 | 0 | 0 | 62 | 0 | 0 | 100 | 0 | **166** |
| Object | 1 | 0 | 7 | 0 | 9 | 0 | 0 | 1609 | **1626** |
| **total** | **138** | **10** | **53** | **62** | **50** | **107** | **100** | **2886** | **3406** |

## Representative failures by class (first 3 per class, all categories)

- [Symbol / harness] `test/built-ins/Symbol/asyncDispose/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- [Symbol / harness] `test/built-ins/Symbol/asyncIterator/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- [Symbol / harness] `test/built-ins/Symbol/dispose/cross-realm.js`: bang error: 捕捉されなかった例外: ReferenceError: $262 is not defined
- [Symbol / other] `test/built-ins/Symbol/auto-boxing-non-strict.js`: bang error: 捕捉されなかった例外: TypeError: Cannot set property on Symbol(100)
- [Symbol / other] `test/built-ins/Symbol/constructor.js`: bang error: assert.sameValue failed: undefined !== [object Object] (The value of `Object.getPrototypeOf(Symbol('66')).constructor` is `Symbol`)
- [Symbol / other] `test/built-ins/Symbol/for/description.js`: bang error: assert.sameValue failed: [object Object] !== test262 ()
- [BigInt / UTF-16] `test/built-ins/BigInt/prototype/toString/string-is-code-units-of-decimal-digits-only.js`: bang error: プロパティアクセス不可: BigInt(0)
- [Proxy / Proxy] `test/built-ins/Proxy/apply/trap-is-missing-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: Proxy target must be an object
- [Proxy / Proxy] `test/built-ins/Proxy/apply/trap-is-null-target-is-proxy.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- [Proxy / Proxy] `test/built-ins/Proxy/create-target-is-revoked-function-proxy.js`: bang error: assert.sameValue failed: object !== function ()
- [Modules / Modules] `test/language/module-code/ambiguous-export-bindings/error-export-from-named_FIXTURE.js`: bang error: Module not found: ./error-export-from-named-1_FIXTURE.js
- [Modules / Modules] `test/language/module-code/ambiguous-export-bindings/error-import-named_FIXTURE.js`: bang error: Module not found: ./error-import-named-1_FIXTURE.js
- [Modules / Modules] `test/language/module-code/ambiguous-export-bindings/import-and-export-propagates-binding_export-from_FIXTURE.js`: bang error: Module not found: ./import-and-export-propagates-binding_FIXTURE.js
- [RegExp / UTF-16] `test/built-ins/RegExp/escape/escaped-surrogates.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- [RegExp / UTF-16] `test/built-ins/RegExp/escape/escaped-utf16encodecodepoint.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- [String / Intl] `test/built-ins/String/prototype/localeCompare/15.5.4.9_CE.js`: bang error: プロパティアクセス不可: Number(111.0)
- [String / Intl] `test/built-ins/String/prototype/localeCompare/S15.5.4.9_A11.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'hasOwnProperty')
- [String / Intl] `test/built-ins/String/prototype/localeCompare/S15.5.4.9_A6.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'prototype')
- [TypedArray / Atomics] `test/built-ins/DataView/buffer-reference-sab.js`: bang error: 捕捉されなかった例外: TypeError: DataView requires an ArrayBuffer
- [TypedArray / Atomics] `test/built-ins/DataView/custom-proto-if-not-object-fallbacks-to-default-prototype-sab.js`: bang error: 捕捉されなかった例外: TypeError: DataView requires an ArrayBuffer
- [TypedArray / Atomics] `test/built-ins/DataView/custom-proto-if-object-is-used-sab.js`: bang error: 捕捉されなかった例外: TypeError: DataView requires an ArrayBuffer
- [TypedArray / TypedArray] `test/built-ins/TypedArray/from/from-array-mapper-makes-result-out-of-bounds.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- [TypedArray / TypedArray] `test/built-ins/TypedArray/from/from-typedarray-into-itself-mapper-makes-result-out-of-bounds.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- [TypedArray / TypedArray] `test/built-ins/TypedArray/from/from-typedarray-mapper-makes-result-out-of-bounds.js`: bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')

## Top root causes inside `other` (normalised first error line)

| signature | count |
|-----------|------:|
| TypeError: undefined is not a function | 1168 |
| TypeError: Cannot read properties of undefined | 329 |
| assert.sameValue failed: undefined !== # | 215 |
| ReferenceError: Iterator is not defined | 126 |
| assert.sameValue failed: undefined !== [object Object] | 103 |
| プロパティアクセス不可: Builtin | 98 |
| ReferenceError: Date is not defined | 98 |
| TypeError: Object.defineProperty failed | 70 |
| ReferenceError: Function is not defined | 64 |
| assert.sameValue failed: true !== false | 46 |
| assert.sameValue failed: # !== # | 43 |
| assert.sameValue failed: false !== true | 36 |
| TypeError: Cannot set property on Bool | 33 |
| オブジェクトキーが不正: Symbol | 32 |
| assert.sameValue failed: undefined !== function | 28 |

