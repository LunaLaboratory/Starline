# Coverage wave1 Test262 fail breakdown

- generated: 2026/12/01/(utc+9)
- source: `dev/bang-runtime/reports/reeval-integrated-20261130/coverage-wave1/raw/*.tsv`
- classification reference: `agents/docs/es2022-failure-classification.md`
- total fail rows: 9556

## By reason (status=fail)

| reason | count |
|---|---:|
| exit:1 | 9518 |
| timeout | 32 |
| negative:expected-error | 5 |
| exit:134 | 1 |

## By category

| category | fail count |
|---|---:|
| 01-temporal | 3130 |
| 02-typedarray-constructors | 37 |
| 03-builtins-remaining | 413 |
| 04-language-expressions | 2532 |
| 05-language-statements | 1519 |
| 06-language-other | 185 |
| 07-annexb | 516 |
| 08-intl402 | 588 |
| 09-staging | 593 |
| 10-harness | 43 |

## Top fail details (global)

| count | detail | categories |
|---:|---|---|
| 3096 | bang error: 捕捉されなかった例外: ReferenceError: Temporal is not defined | 01-temporal, 08-intl402, 09-staging |
| 700 | bang error: assert failed: m descriptor should be enumerable=false | 04-language-expressions, 05-language-statements |
| 522 | bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all | 03-builtins-remaining, 04-language-expressions, 05-language-statements, 06-language-other, 07-annexb, 08-intl402, 09-staging |
| 395 | bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all | 03-builtins-remaining, 04-language-expressions, 05-language-statements, 07-annexb |
| 190 | bang error: 捕捉されなかった例外: TypeError: undefined is not a function | 03-builtins-remaining, 04-language-expressions, 05-language-statements, 06-language-other, 07-annexb, 08-intl402, 09-staging |
| 128 | bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all | 04-language-expressions, 05-language-statements, 09-staging |
| 120 | bang error: 捕捉されなかった例外: Test262Error: An initialized binding is not created following evaluation Expected a ReferenceError to be thrown but no exception was thrown at all | 07-annexb |
| 119 | bang error: 捕捉されなかった例外: Test262Error: Calling as constructor Expected a TypeError but got a ReferenceError | 01-temporal |
| 97 | bang error: 捕捉されなかった例外: ReferenceError: f is not defined | 05-language-statements, 07-annexb |
| 87 | bang error: 捕捉されなかった例外: TypeError: iterator next() must return an object | 04-language-expressions, 05-language-statements |
| 79 | bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a  | 03-builtins-remaining, 04-language-expressions, 05-language-statements |
| 77 | bang error: 数値以外の算術演算 | 04-language-expressions, 06-language-other, 09-staging |
| 67 | bang error: assert failed: name descriptor should be writable=false | 03-builtins-remaining, 04-language-expressions, 05-language-statements, 08-intl402 |
| 67 | bang error: assert.sameValue failed: 0 !== 1 () | 04-language-expressions, 05-language-statements, 07-annexb, 09-staging |
| 65 | bang error: プロパティアクセス不可: Null | 04-language-expressions, 05-language-statements, 09-staging |
| 62 | bang error: プロパティアクセス不可: Undefined | 04-language-expressions, 05-language-statements |
| 61 | bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError but got a C | 04-language-expressions, 05-language-statements |
| 59 | bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no exception was thrown at all | 04-language-expressions, 05-language-statements, 06-language-other, 07-annexb, 09-staging |
| 56 | bang error: assert.sameValue failed: function !== 123 (value is not updated following evaluation) | 07-annexb |
| 54 | bang error: 反復子不足 | 04-language-expressions, 05-language-statements |
| 51 | bang error: assert.sameValue failed: undefined !== 23 () | 04-language-expressions, 05-language-statements |
| 51 | bang error: assert.sameValue failed: 3 !== 42 () | 04-language-expressions, 05-language-statements |
| 51 | bang error: assert.sameValue failed: 4 !== undefined () | 04-language-expressions, 05-language-statements |
| 49 | bang error: 捕捉されなかった例外: TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object | 03-builtins-remaining, 07-annexb, 08-intl402 |
| 43 | bang error: assert.sameValue failed: [object Object] !== [object Object] () | 03-builtins-remaining, 04-language-expressions, 06-language-other, 08-intl402, 09-staging, 10-harness |

## Root-cause families (inferred)

| family | count | share% |
|---|---:|---:|
| temporal-missing-builtin | 3505 | 36.68 |
| uncategorized | 1716 | 17.96 |
| negative-missing-expected-error | 1615 | 16.9 |
| descriptor-flags | 820 | 8.58 |
| missing-builtin-method | 457 | 4.78 |
| parser-early-errors | 392 | 4.1 |
| iterator-protocol-close | 230 | 2.41 |
| number-coercion | 216 | 2.26 |
| object-prototype-model | 145 | 1.52 |
| abrupt-completion-propagation | 99 | 1.04 |
| regexp-exec-test | 79 | 0.83 |
| module-export-resolution | 59 | 0.62 |
| date-semantics | 45 | 0.47 |
| descriptor-validation | 43 | 0.45 |
| class-construction | 38 | 0.4 |
| function-metadata | 33 | 0.35 |
| coercion-order | 26 | 0.27 |
| vm-stack-imbalance | 19 | 0.2 |
| class-definition | 10 | 0.1 |
| generator-state-machine | 9 | 0.09 |

### Representative paths per family

#### temporal-missing-builtin (3505)
- `test/built-ins/Temporal/Duration/builtin.js`
- `test/built-ins/Temporal/Duration/compare/argument-cast.js`
- `test/built-ins/Temporal/Duration/compare/argument-duration-max.js`
- `test/built-ins/Temporal/Duration/compare/argument-duration-out-of-range.js`
- `test/built-ins/Temporal/Duration/compare/argument-duration-precision-exact-numerical-values.js`

#### uncategorized (1716)
- `test/built-ins/Temporal/prop-desc.js`
- `test/built-ins/TypedArrayConstructors/BigInt64Array/prop-desc.js`
- `test/built-ins/TypedArrayConstructors/BigUint64Array/prop-desc.js`
- `test/built-ins/TypedArrayConstructors/internals/Set/key-is-out-of-bounds-receiver-is-not-object.js`
- `test/built-ins/TypedArrayConstructors/internals/Set/key-is-out-of-bounds-receiver-is-proto.js`

#### negative-missing-expected-error (1615)
- `test/built-ins/AggregateError/message-tostring-abrupt-symbol.js`
- `test/built-ins/AggregateError/message-tostring-abrupt.js`
- `test/built-ins/Boolean/prototype/toString/S15.6.4.2_A2_T2.js`
- `test/built-ins/Boolean/prototype/toString/S15.6.4.2_A2_T3.js`
- `test/built-ins/Boolean/prototype/toString/S15.6.4.2_A2_T4.js`

#### descriptor-flags (820)
- `test/built-ins/TypedArrayConstructors/BigInt64Array/prototype.js`
- `test/built-ins/TypedArrayConstructors/BigUint64Array/prototype.js`
- `test/built-ins/TypedArrayConstructors/Float32Array/prototype.js`
- `test/built-ins/TypedArrayConstructors/Float64Array/prototype.js`
- `test/built-ins/TypedArrayConstructors/Int16Array/prototype.js`

#### missing-builtin-method (457)
- `test/built-ins/AsyncFunction/AsyncFunction-construct.js`
- `test/built-ins/GeneratorFunction/invoked-as-constructor-no-arguments.js`
- `test/built-ins/GeneratorFunction/invoked-as-function-multiple-arguments.js`
- `test/built-ins/GeneratorFunction/invoked-as-function-no-arguments.js`
- `test/built-ins/GeneratorFunction/invoked-as-function-single-argument.js`

#### parser-early-errors (392)
- `test/built-ins/GeneratorPrototype/next/from-state-executing.js`
- `test/built-ins/GeneratorPrototype/return/from-state-executing.js`
- `test/built-ins/GeneratorPrototype/throw/from-state-executing.js`
- `test/built-ins/JSON/parse/text-object.js`
- `test/built-ins/ShadowRealm/prototype/importValue/import-value_syntax_error_FIXTURE.js`

#### iterator-protocol-close (230)
- `test/built-ins/AggregateError/errors-iterabletolist-failures.js`
- `test/built-ins/AsyncIteratorPrototype/Symbol.asyncIterator/length.js`
- `test/built-ins/AsyncIteratorPrototype/Symbol.asyncIterator/name.js`
- `test/built-ins/AsyncIteratorPrototype/Symbol.asyncIterator/prop-desc.js`
- `test/built-ins/AsyncIteratorPrototype/Symbol.asyncIterator/return-val.js`

#### number-coercion (216)
- `test/language/expressions/compound-assignment/11.13.2-45-s.js`
- `test/language/expressions/compound-assignment/11.13.2-46-s.js`
- `test/language/expressions/compound-assignment/11.13.2-47-s.js`
- `test/language/expressions/compound-assignment/11.13.2-48-s.js`
- `test/language/expressions/compound-assignment/11.13.2-49-s.js`

#### object-prototype-model (145)
- `test/built-ins/Boolean/S15.6.2.1_A2.js`
- `test/built-ins/Boolean/S15.6.2.1_A3.js`
- `test/built-ins/Boolean/S15.6.2.1_A4.js`
- `test/built-ins/Boolean/symbol-coercion.js`
- `test/built-ins/isFinite/return-abrupt-from-tonumber-number.js`

#### abrupt-completion-propagation (99)
- `test/built-ins/AsyncFunction/AsyncFunctionPrototype-is-extensible.js`
- `test/built-ins/AsyncFunction/AsyncFunctionPrototype-prototype.js`
- `test/built-ins/AsyncFunction/AsyncFunctionPrototype-to-string.js`
- `test/built-ins/AsyncGeneratorPrototype/next/length.js`
- `test/built-ins/AsyncGeneratorPrototype/next/name.js`

#### regexp-exec-test (79)
- `test/built-ins/RegExpStringIteratorPrototype/next/custom-regexpexec.js`
- `test/built-ins/RegExpStringIteratorPrototype/next/length.js`
- `test/built-ins/RegExpStringIteratorPrototype/next/name.js`
- `test/built-ins/RegExpStringIteratorPrototype/next/prop-desc.js`
- `test/language/expressions/class/subclass-builtins/subclass-RegExp.js`

#### module-export-resolution (59)
- `test/language/expressions/dynamic-import/assignment-expression/module-code-other_FIXTURE.js`
- `test/language/expressions/dynamic-import/assignment-expression/module-code_FIXTURE.js`
- `test/language/expressions/dynamic-import/catch/instn-iee-err-ambiguous-export_FIXTURE.js`
- `test/language/expressions/dynamic-import/catch/instn-iee-err-ambiguous_FIXTURE.js`
- `test/language/expressions/dynamic-import/catch/instn-iee-err-circular-1_FIXTURE.js`

#### date-semantics (45)
- `test/intl402/BigInt/prototype/toLocaleString/returns-same-results-as-NumberFormat.js`
- `test/intl402/BigInt/prototype/toLocaleString/throws-same-exceptions-as-NumberFormat.js`
- `test/intl402/Collator/missing-unicode-ext-value-defaults-to-true.js`
- `test/intl402/Collator/prototype/compare/non-normative-phonebook.js`
- `test/intl402/Collator/prototype/resolvedOptions/resolved-case-first-unicode-extensions-and-options.js`

#### descriptor-validation (43)
- `test/built-ins/AggregateError/message-method-prop-cast.js`
- `test/built-ins/AsyncGeneratorFunction/name.js`
- `test/built-ins/AsyncGeneratorFunction/prototype/Symbol.toStringTag.js`
- `test/built-ins/GeneratorFunction/name.js`
- `test/built-ins/JSON/parse/length.js`

#### class-construction (38)
- `test/language/expressions/class/elements/after-same-line-gen-computed-symbol-names.js`
- `test/language/expressions/class/elements/after-same-line-method-computed-symbol-names.js`
- `test/language/expressions/class/elements/after-same-line-static-gen-computed-symbol-names.js`
- `test/language/expressions/class/elements/after-same-line-static-method-computed-symbol-names.js`
- `test/language/expressions/class/elements/multiple-definitions-computed-symbol-names.js`

#### function-metadata (33)
- `test/built-ins/TypedArrayConstructors/BigInt64Array/length.js`
- `test/built-ins/TypedArrayConstructors/BigInt64Array/name.js`
- `test/built-ins/TypedArrayConstructors/BigUint64Array/length.js`
- `test/built-ins/TypedArrayConstructors/BigUint64Array/name.js`
- `test/built-ins/TypedArrayConstructors/Float32Array/length.js`

#### coercion-order (26)
- `test/language/expressions/addition/bigint-toprimitive.js`
- `test/language/expressions/addition/bigint-wrapped-values.js`
- `test/language/expressions/division/bigint-toprimitive.js`
- `test/language/expressions/division/bigint-wrapped-values.js`
- `test/language/expressions/exponentiation/bigint-toprimitive.js`

#### vm-stack-imbalance (19)
- `test/built-ins/Error/prototype/toString/tostring-get-throws.js`
- `test/language/expressions/array/spread-err-mult-err-expr-throws.js`
- `test/language/expressions/array/spread-err-sngl-err-expr-throws.js`
- `test/language/expressions/call/spread-err-mult-err-expr-throws.js`
- `test/language/expressions/call/spread-err-sngl-err-expr-throws.js`

#### class-definition (10)
- `test/language/statements/class/elements/private-field-visible-to-direct-eval.js`
- `test/language/statements/class/elements/private-getter-visible-to-direct-eval.js`
- `test/language/statements/class/elements/private-method-visible-to-direct-eval.js`
- `test/language/statements/class/elements/private-setter-visible-to-direct-eval.js`
- `test/language/statements/class/elements/private-static-field-visible-to-direct-eval.js`

#### generator-state-machine (9)
- `test/built-ins/AsyncGeneratorFunction/has-instance.js`
- `test/built-ins/GeneratorFunction/has-instance.js`
- `test/built-ins/GeneratorFunction/prototype/Symbol.toStringTag.js`
- `test/language/expressions/yield/star-rhs-iter-thrw-thrw-get-err.js`
- `test/language/statements/for-of/yield-from-catch.js`

## Per-category top details

### 01-temporal (3130)

| count | detail |
|---:|---|
| 2731 | bang error: 捕捉されなかった例外: ReferenceError: Temporal is not defined |
| 119 | bang error: 捕捉されなかった例外: Test262Error: Calling as constructor Expected a TypeError but got a ReferenceError |
| 27 | bang error: 捕捉されなかった例外: Test262Error: Expected a RangeError but got a ReferenceError |
| 18 | bang error: 捕捉されなかった例外: Test262Error: reject minus zero as extended year Expected a RangeError but got a ReferenceError |
| 15 | bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError |
| 15 | bang error: 捕捉されなかった例外: Test262Error: empty string is not a valid calendar ID Expected a RangeError but got a ReferenceError |
| 8 | bang error: 捕捉されなかった例外: Test262Error: no argument Expected a TypeError but got a ReferenceError |
| 8 | bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a ReferenceError |

### 02-typedarray-constructors (37)

| count | detail |
|---:|---|
| 11 | bang error: assert failed: length should be an own property |
| 11 | bang error: assert failed: name should be an own property |
| 11 | bang error: assert failed: prototype descriptor should be enumerable=false |
| 1 | bang error: assert failed: BigInt64Array should be an own property |
| 1 | bang error: assert failed: BigUint64Array should be an own property |
| 1 | bang error: assert failed: [[Set]] succeeeds |
| 1 | bang error: assert.sameValue failed: 0 !== 1 (valueOf is called exactly once) |

### 03-builtins-remaining (413)

| count | detail |
|---:|---|
| 18 | bang error: 捕捉されなかった例外: ReferenceError: decodeURI is not defined |
| 17 | bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all |
| 17 | bang error: 捕捉されなかった例外: ReferenceError: encodeURI is not defined |
| 17 | bang error: 捕捉されなかった例外: ReferenceError: encodeURIComponent is not defined |
| 15 | bang error: 捕捉されなかった例外: ReferenceError: decodeURIComponent is not defined |
| 14 | bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'get') |
| 13 | bang error: 捕捉されなかった例外: TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object |
| 9 | bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all |

### 04-language-expressions (2532)

| count | detail |
|---:|---|
| 350 | bang error: assert failed: m descriptor should be enumerable=false |
| 238 | bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all |
| 236 | bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all |
| 74 | bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all |
| 72 | bang error: 数値以外の算術演算 |
| 67 | bang error: 捕捉されなかった例外: TypeError: undefined is not a function |
| 36 | bang error: assert failed: name descriptor should be writable=false |
| 36 | bang error: この演算子は未対応: BitOr |

### 05-language-statements (1519)

| count | detail |
|---:|---|
| 350 | bang error: assert failed: m descriptor should be enumerable=false |
| 197 | bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all |
| 147 | bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error to be thrown but no exception was thrown at all |
| 52 | bang error: 捕捉されなかった例外: TypeError: iterator next() must return an object |
| 50 | bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all |
| 46 | bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a  |
| 41 | bang error: 捕捉されなかった例外: TypeError: undefined is not a function |
| 34 | bang error: プロパティアクセス不可: Undefined |

### 06-language-other (185)

| count | detail |
|---:|---|
| 16 |  |
| 13 | bang error: assert failed: 0 descriptor value mismatch |
| 11 | bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all |
| 11 | bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'push') |
| 6 | bang error: 数値変換できません: Undefined |
| 6 | bang error: assert.sameValue failed: [object Object] !== [object Object] () |
| 5 | bang error: assert.sameValue failed: 2 !== 1 () |
| 4 | bang error: assert.sameValue failed: 1 !== 2 () |

### 07-annexb (516)

| count | detail |
|---:|---|
| 120 | bang error: 捕捉されなかった例外: Test262Error: An initialized binding is not created following evaluation Expected a ReferenceError to be thrown but no exception was thrown at all |
| 96 | bang error: 捕捉されなかった例外: ReferenceError: f is not defined |
| 56 | bang error: assert.sameValue failed: function !== 123 (value is not updated following evaluation) |
| 31 | bang error: 捕捉されなかった例外: TypeError: undefined is not a function |
| 30 | bang error: 捕捉されなかった例外: TypeError: Object.getOwnPropertyDescriptor: Cannot convert undefined or null to object |
| 18 | bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a TypeError |
| 15 | bang error: 捕捉されなかった例外: Test262Error: isConstructor invoked with a non-function value |
| 15 | bang error: 捕捉されなかった例外: ReferenceError: unescape is not defined |

### 08-intl402 (588)

| count | detail |
|---:|---|
| 363 | bang error: 捕捉されなかった例外: ReferenceError: Temporal is not defined |
| 18 | bang error: assert.sameValue failed: [object Object] !== [object Object] () |
| 15 | bang error: 捕捉されなかった例外: RangeError: Incorrect locale information provided |
| 15 | bang error: 捕捉されなかった例外: TypeError: Cannot read properties of undefined (reading 'prototype') |
| 13 | bang error: 捕捉されなかった例外: TypeError: Undefined is not a constructor |
| 12 | bang error: 捕捉されなかった例外: TypeError: undefined is not a function |
| 8 | bang error: assert failed: length descriptor value mismatch |
| 6 | bang error: 捕捉されなかった例外: Test262Error: Expected a RangeError to be thrown but no exception was thrown at all |

### 09-staging (593)

| count | detail |
|---:|---|
| 55 | bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all |
| 33 | bang error: assert.sameValue failed: false !== true () |
| 29 | bang error: 捕捉されなかった例外: TypeError: undefined is not a function |
| 14 | bang error: assert.sameValue failed: true !== false () |
| 14 | bang error: 捕捉されなかった例外: Test262Error: Expected a SyntaxError to be thrown but no exception was thrown at all |
| 13 | bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed |
| 8 |  |
| 8 | bang error: assert.sameValue failed: [object Object] !== [object Object] () |

### 10-harness (43)

| count | detail |
|---:|---|
| 8 | bang error: 捕捉されなかった例外: Error: Expected a Test262Error, but a "String" was thrown. |
| 4 | bang error: 捕捉されなかった例外: Error: Expected a Test262Error, but no error was thrown. |
| 4 | bang error: assert.sameValue failed: [object Object] !== function () |
| 3 | bang error: assert.sameValue failed: true !== false () |
| 2 | bang error: 捕捉されなかった例外: ReferenceError: Object is not defined |
| 2 | bang error: assert failed: expected enumerable:true |
| 2 | bang error: assert failed: expected enumerable:false |
| 1 | bang error: assert failed:  |
