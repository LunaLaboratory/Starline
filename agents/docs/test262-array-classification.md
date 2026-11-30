# Test262 Array (ES2022) failure classification

## Post-fix result (crash31-02)

| run | pass | fail | skip |
|-----|------|------|------|
| baseline (base commit ebbebda0 binary) | 1396 | 1336 | 378 |
| after fixes | 1426 | 1306 | 378 |

- 31 previously failing tests now pass; 1 previously passing test now fails
  (`Array/of/return-abrupt-from-data-property.js`: it previously passed accidentally
  because `Array.of` was missing and the call threw TypeError; implementing `Array.of`
  without receiver-aware construction exposes the real gap). Net **+30 pass**.
- Fixed clusters visible in the delta: array `length` assignment, `Array.of`,
  `find`/`findLast`/`findLastIndex` hole visitation, several callback/iterator cases.

- report: `dev/bang-runtime/reports/test262-array.md`
- total failures parsed: 1336

## By area

| area | failures |
|------|----------|
| prototype/lastIndexOf | 188 |
| prototype/reduceRight | 92 |
| prototype/reduce | 90 |
| prototype/indexOf | 77 |
| prototype/map | 75 |
| prototype/filter | 71 |
| prototype/splice | 69 |
| prototype/every | 66 |
| prototype/forEach | 61 |
| prototype/slice | 61 |
| prototype/some | 58 |
| prototype/concat | 47 |
| prototype/sort | 31 |
| prototype/copyWithin | 22 |
| prototype/push | 22 |
| prototype/pop | 20 |
| prototype/unshift | 17 |
| prototype/includes | 16 |
| prototype/shift | 16 |
| prototype/findIndex | 14 |
| prototype/fill | 13 |
| prototype/flatMap | 13 |
| prototype/find | 11 |
| prototype/findLast | 9 |
| prototype/findLastIndex | 9 |
| prototype/join | 9 |
| prototype/reverse | 8 |
| prototype/flat | 7 |
| prototype/toString | 7 |
| prototype/toLocaleString | 6 |
| prototype/entries | 4 |
| prototype/keys | 4 |
| prototype/values | 4 |
| prototype/at | 3 |
| 15.4.5.1-5-1.js | 1 |
| 15.4.5.1-5-2.js | 1 |
| from/Array.from-descriptor.js | 1 |
| from/Array.from-name.js | 1 |
| from/Array.from_arity.js | 1 |
| from/Array.from_forwards-length-for-array-likes.js | 1 |
| from/calling-from-valid-1-onlyStrict.js | 1 |
| from/elements-deleted-after.js | 1 |
| from/get-iter-method-err.js | 1 |
| from/iter-adv-err.js | 1 |
| from/iter-cstm-ctor-err.js | 1 |
| from/iter-cstm-ctor.js | 1 |
| from/iter-get-iter-err.js | 1 |
| from/iter-get-iter-val-err.js | 1 |
| from/iter-map-fn-err.js | 1 |
| from/iter-map-fn-this-strict.js | 1 |
| from/iter-set-elem-prop-err.js | 1 |
| from/iter-set-elem-prop-non-writable.js | 1 |
| from/iter-set-length-err.js | 1 |
| from/mapfn-is-not-callable-typeerror.js | 1 |
| from/mapfn-throws-exception.js | 1 |
| from/proto-from-ctor-realm.js | 1 |
| from/source-array-boundary.js | 1 |
| from/source-object-constructor.js | 1 |
| from/source-object-iterator-1.js | 1 |
| from/source-object-length-set-elem-prop-err.js | 1 |

## By error message (top 40)

| error | count |
|-------|-------|
| bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed | 203 |
| bang error: 捕捉されなかった例外: TypeError: undefined is not a function | 184 |
| bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call') | 94 |
| bang error: 配列 length への代入は未対応 | 60 |
| bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all | 51 |
| bang error: assert failed: name should be an own property | 27 |
|  | 27 |
| bang error: assert failed: length should be an own property | 25 |
| bang error: stack underflow | 25 |
| bang error: プロパティアクセス不可: Undefined | 20 |
| bang error: assert.sameValue failed: [object Object] !== [object Object] () | 19 |
| bang error: プロパティアクセス不可: Bool(true) | 18 |
| bang error: プロパティアクセス不可: Number(N.N) | 18 |
| bang error: プロパティアクセス不可: Bool(false) | 17 |
| bang error: assert.sameValue failed: N !== N (newArr.length) | 17 |
| bang error: assert failed: testResult !== true | 17 |
| bang error: 捕捉されなかった例外: TestNError: Expected a TestNError to be thrown but no exception was thrown at all | 16 |
| bang error: 添字 N は配列範囲外 | 14 |
| bang error: 捕捉されなかった例外: TestNError: Expected a TestNError but got a TypeError | 14 |
| bang error: assert failed: accessed !== true | 13 |
| bang error: assert failed: N configurability mismatch | 11 |
| bang error: 未対応の二項演算子: Exponential | 11 |
| bang error: push の引数はN個 | 11 |
| bang error: 捕捉されなかった例外: TypeError: getOwnPropertyDescriptor: Cannot convert undefined or null to object | 10 |
| bang error: 捕捉されなかった例外: TypeError: Cannot set property on Number(-N.N) | 9 |
| bang error: assert.sameValue failed: N !== N (callCnt) | 9 |
| bang error: プロパティアクセス不可: Null | 8 |
| bang error: assert.sameValue failed: false !== true (i) | 8 |
| bang error: 捕捉されなかった例外: TypeError: Reduce of empty array with no initial value | 8 |
| bang error: assert.sameValue failed: undefined !== N (f.reduce(cb,N)) | 8 |
| bang error: assert.sameValue failed: undefined !== N (f.reduceRight(cb,N)) | 8 |
| bang error: 捕捉されなかった例外: TypeError: Cannot set property on Bool(true) | 7 |
| bang error: assert.sameValue failed: N !== N () | 7 |
| bang error: assert failed: result !== true | 7 |
| bang error: プロパティアクセス不可: Method(ArrayIncludes, Arr(N)) | 7 |
| bang error: assert.sameValue failed: -N !== N (Array.prototype.indexOf.call(obj, true)) | 6 |
| bang error: 捕捉されなかった例外: TypeError: Undefined is not a constructor | 5 |
| bang error: 捕捉されなかった例外: ReferenceError: Function is not defined | 5 |
| bang error: assert.sameValue failed: true !== false (Array.prototype.every.call(obj, callbackfnN)) | 5 |
| bang error: 捕捉されなかった例外: TypeError: callback is not a function | 5 |

## Top error per area (top 25 areas)

## Root-cause triage (crash31-02)

| cluster | approx failures | cause | scope |
|---------|-----------------|-------|-------|
| `Object.defineProperty failed` | 203 | `Value::Arr` cells only store indexed elements; named/accessor own properties on arrays are rejected by `write_data_prop` / `write_accessor_prop` (e.g. `Object.defineProperty(arr, '0', {get, configurable:true})`, `arr.constructor` getter). | engine-wide representation gap (descriptor/object agents). NOT fixed here. |
| `undefined is not a function` / `reading 'call'` | 184 + 94 | plain objects made by `new Object()` do not inherit `%Object.prototype%` in `get_member` (only `declared_proto` is consulted), so `o.hasOwnProperty` is undefined. `Array.of` was missing entirely. | prototype-fallback agents own the former; `Array.of` added here. |
| `配列 length への代入は未対応` | 60 | `set_member_on_base` explicitly rejected `arr.length = n`. | **fixed here** (ArraySetLength ToUint32/ToLength guard). |
| Expected TypeError but none | ~76 | mixed: non-extensible species results, non-callable mapfn, `Array.isArray(revokedProxy)`, old ES5 descriptor cases. | partial (species error propagation fixed here). |
| holes in `includes` / `find` / `findLast` / `findLastIndex` | ~45 | those methods used `HasProperty`, which skips holes; spec uses `Get` for these four. | **fixed here**. |
| `ArraySpeciesCreate` error swallowing | ~15 | Get(constructor)/Get(@@species) errors were converted to a plain array; non-constructor species used the overwritable global `Array`. | **fixed here**. |

### prototype/lastIndexOf

- 87x bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- 70x bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- 17x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 3x bang error: 添字 N は配列範囲外
- 2x bang error: assert failed: toStringAccessed

### prototype/reduceRight

- 33x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 8x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 8x bang error: assert.sameValue failed: undefined !== N (f.reduceRight(cb,N))
- 5x bang error: assert failed: accessed !== true
- 5x bang error: assert failed: testResultN !== true

### prototype/reduce

- 32x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 8x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 8x bang error: assert.sameValue failed: undefined !== N (f.reduce(cb,N))
- 5x bang error: assert.sameValue failed: N !== true (Array.prototype.reduce.call(obj, callbackfn, N))
- 5x bang error: assert failed: testResult !== true

### prototype/indexOf

- 17x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 6x bang error: assert.sameValue failed: -N !== N (Array.prototype.indexOf.call(obj, true))
- 3x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 3x bang error: 添字 N は配列範囲外
- 2x bang error: プロパティアクセス不可: Undefined

### prototype/map

- 18x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 7x 
- 5x bang error: assert.sameValue failed: false !== true (testResult[N])
- 5x bang error: assert.sameValue failed: N !== N (newArr.length)
- 5x bang error: assert.sameValue failed: [object Object] !== [object Object] ()

### prototype/filter

- 17x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 12x bang error: assert.sameValue failed: N !== N (newArr.length)
- 5x bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- 3x bang error: assert.sameValue failed: undefined !== N (newArr[N])
- 3x bang error: assert.sameValue failed: undefined !== a (newArr[N])

### prototype/splice

- 39x bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- 4x 
- 4x bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- 3x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 2x bang error: 未対応の二項演算子: Exponential

### prototype/every

- 15x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 8x bang error: assert.sameValue failed: false !== true (i)
- 5x bang error: assert.sameValue failed: true !== false (Array.prototype.every.call(obj, callbackfnN))
- 4x bang error: assert failed: [N].every(callbackfn) !== true
- 3x bang error: assert.sameValue failed: true !== false (Array.prototype.every.call(obj, callbackfn))

### prototype/forEach

- 15x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 9x bang error: assert.sameValue failed: N !== N (callCnt)
- 7x bang error: assert failed: result !== true
- 7x bang error: assert failed: testResult !== true
- 3x bang error: プロパティアクセス不可: Bool(false)

### prototype/slice

- 37x bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- 5x bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- 4x 
- 2x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 2x bang error: 捕捉されなかった例外: TestNError: Expected a TestNError to be thrown but no exception was thrown at all

### prototype/some

- 15x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 5x bang error: assert failed: Array.prototype.some.call(obj, callbackfnN) !== true
- 4x bang error: assert failed: [N].some(callbackfn) !== true
- 3x bang error: assert failed: Array.prototype.some.call(obj, callbackfn) !== true
- 3x bang error: プロパティアクセス不可: Bool(false)

### prototype/concat

- 7x bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- 3x bang error: assert failed: N configurability mismatch
- 3x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 3x bang error: 配列 length への代入は未対応
- 2x bang error: assert.sameValue failed: [object Object] !== [object Object] (Object.getPrototypeOf(Array.prototype.concat.c

### prototype/sort

- 16x bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- 4x bang error: 捕捉されなかった例外: ReferenceError: isNaN is not defined
- 2x bang error: プロパティアクセス不可: Method(ArrSort, Arr(N))
- 1x bang error: 捕捉されなかった例外: TestNError: #N: [object, object].sort(); counter < N. Actual: N
- 1x bang error: 捕捉されなかった例外: TestNError: #N: array.hasOwnProperty('N'). Actual: true

### prototype/copyWithin

- 4x bang error: 捕捉されなかった例外: TestNError: Expected a TestNError to be thrown but no exception was thrown at all
- 4x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 3x bang error: stack underflow
- 2x bang error: 配列 length への代入は未対応
- 2x bang error: プロパティアクセス不可: Method(ArrCopyWithin, Arr(N))

### prototype/push

- 11x bang error: push の引数はN個
- 3x bang error: 未対応の二項演算子: Exponential
- 2x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 1x bang error: assert failed: length should be an own property
- 1x bang error: assert failed: name should be an own property

### prototype/pop

- 4x bang error: 配列 length への代入は未対応
- 4x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 2x bang error: 未対応の二項演算子: Exponential
- 2x bang error: 捕捉されなかった例外: TestNError: #N: var obj = {}; obj.pop = Array.prototype.pop; obj[N] = "x"; obj[N] = "y"; obj.len
- 1x bang error: assert failed: length should be an own property

### prototype/unshift

- 6x bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- 3x bang error: 未対応の二項演算子: Exponential
- 2x bang error: 捕捉されなかった例外: TypeError: getOwnPropertyDescriptor: Cannot convert undefined or null to object
- 2x bang error: 配列 length への代入は未対応
- 2x bang error: assert.sameValue failed: N !== N ()

### prototype/includes

- 7x bang error: プロパティアクセス不可: Method(ArrayIncludes, Arr(N))
- 1x bang error: プロパティアクセス不可: Bool(true)
- 1x bang error: assert.sameValue failed: true !== false (length)
- 1x bang error: assert.sameValue failed: true !== false (includes(N, Infinity))
- 1x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all

### prototype/shift

- 8x bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- 2x bang error: 捕捉されなかった例外: TypeError: getOwnPropertyDescriptor: Cannot convert undefined or null to object
- 2x bang error: 配列 length への代入は未対応
- 2x bang error: assert.sameValue failed: N !== N ()
- 1x bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')

### prototype/findIndex

- 6x bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- 3x bang error: 捕捉されなかった例外: TestNError: Expected a TestNError but got a TypeError
- 2x bang error: 捕捉されなかった例外: TypeError: getOwnPropertyDescriptor: Cannot convert undefined or null to object
- 1x bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'call')
- 1x bang error: assert.sameValue failed: [object Object] !== undefined ()

### prototype/fill

- 2x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 2x bang error: 捕捉されなかった例外: TestNError: Expected a TestNError to be thrown but no exception was thrown at all
- 2x bang error: プロパティアクセス不可: Method(ArrFill, Arr(N))
- 1x bang error: プロパティアクセス不可: Bool(true)
- 1x bang error: 捕捉されなかった例外: TestNError: [N, N].fill(N, N, undefined) must return [N, N] Actual [N, N] and expected [N, N] sh

### prototype/flatMap

- 2x bang error: プロパティアクセス不可: Method(ArrFlatMap, Arr(N))
- 2x bang error: 捕捉されなかった例外: TestNError: Expected a TypeError to be thrown but no exception was thrown at all
- 2x bang error: assert.sameValue failed: [object Object] !== [object Object] (Object.getPrototypeOf(arr.flatMap(mapperFn)) r
- 1x bang error: stack underflow
- 1x bang error: 捕捉されなかった例外: TestNError: non callable argument, object Expected a TypeError to be thrown but no exception was

### prototype/find

- 3x bang error: プロパティアクセス不可: Method(ArrFind, Arr(N))
- 1x bang error: assert.sameValue failed: N !== N (predicate called three times)
- 1x bang error: プロパティアクセス不可: Bool(true)
- 1x bang error: assert failed: length should be an own property
- 1x bang error: assert failed: name should be an own property

### prototype/findLast

- 3x bang error: プロパティアクセス不可: Method(ArrFindLast, Arr(N))
- 1x bang error: プロパティアクセス不可: Bool(true)
- 1x 
- 1x bang error: assert.sameValue failed: [object Object] !== undefined ()
- 1x bang error: assert.sameValue failed: N !== N ()

### prototype/findLastIndex

- 3x bang error: プロパティアクセス不可: Method(ArrFindLastIndex, Arr(N))
- 1x bang error: プロパティアクセス不可: Bool(true)
- 1x 
- 1x bang error: assert.sameValue failed: [object Object] !== undefined ()
- 1x bang error: assert.sameValue failed: N !== N ()
