# Test262 Report: LanguageClass

- date: 2026/11/30/14:50
- engine: starail-engine (`/mnt/e/starail-target-integration-round2/debug/examples/run_file`)
- test262: `/mnt/d/test262`
- dirs: test/language/statements/class/strict-mode test/language/statements/class/syntax/early-errors test/language/statements/class/definition test/language/statements/class/subclass test/language/statements/class/elements/syntax test/language/expressions/class/definition
- timeout per file: 10s
- policy: negative = error expected (phase approx); T262_STRICT_NEGATIVE=1 validates phase/error-class via --test262-negative; generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 338 |
| fail | 88 |
| skip | 4 (throws=0 harness=2 flag=2 exclude=0) |

## failure detail

- FAIL `test/language/statements/class/strict-mode/arguments-callee.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/definition/accessors.js`: bang error: assert.sameValue failed: true !== false (The value of `desc.enumerable` is `false`)
- FAIL `test/language/statements/class/definition/basics.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] (`Object.getPrototypeOf(C)` returns `Function.prototype`)
- FAIL `test/language/statements/class/definition/constructable-but-no-prototype.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/definition/constructor-property.js`: bang error: assert.sameValue failed: true !== false (The value of `desc.enumerable` is `false`, after executing `var desc = Object.getOwnPropertyDescriptor(C.prototype, 'constructor');`)
- FAIL `test/language/statements/class/definition/constructor.js`: bang error: assert.sameValue failed: true !== false (The value of `desc.enumerable` is `false`, after executing `var desc = Object.getOwnPropertyDescriptor(C.prototype, 'constructor');`)
- FAIL `test/language/statements/class/definition/fn-length-static-precedence-order.js`: bang error: 捕捉されなかった例外: Test262Error: Actual ["length", "name", "prototype", "method", "arguments", "caller"] and expected ["length", "name", "prototype", "method"] should have the same contents
- FAIL `test/language/statements/class/definition/fn-length-static-precedence.js`: bang error: assert.sameValue failed: number !== function ()
- FAIL `test/language/statements/class/definition/fn-name-accessor-get.js`: bang error: assert failed: name descriptor value mismatch
- FAIL `test/language/statements/class/definition/fn-name-accessor-set.js`: bang error: assert failed: name descriptor value mismatch
- FAIL `test/language/statements/class/definition/fn-name-gen-method.js`: bang error: assert failed: name descriptor value mismatch
- FAIL `test/language/statements/class/definition/fn-name-method.js`: bang error: assert failed: name descriptor value mismatch
- FAIL `test/language/statements/class/definition/fn-name-static-precedence-order.js`: bang error: 捕捉されなかった例外: Test262Error: Actual ["length", "name", "prototype", "method", "arguments", "caller"] and expected ["length", "name", "prototype", "method"] should have the same contents
- FAIL `test/language/statements/class/definition/fn-name-static-precedence.js`: bang error: assert.sameValue failed: string !== function ()
- FAIL `test/language/statements/class/definition/getters-non-configurable-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/definition/getters-prop-desc.js`: bang error: assert failed: x descriptor should be enumerable=false
- FAIL `test/language/statements/class/definition/invalid-extends.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/definition/methods-gen-yield-star-before-newline.js`: bang error: 捕捉されなかった例外: ReferenceError: '%yd0$it' is not defined
- FAIL `test/language/statements/class/definition/methods-named-eval-arguments.js`: bang error: 捕捉されなかった例外: TypeError: ThrowTypeError
- FAIL `test/language/statements/class/definition/methods-restricted-properties.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/definition/methods.js`: bang error: assert.sameValue failed: true !== false (The value of `desc.enumerable` is `false`)
- FAIL `test/language/statements/class/definition/numeric-property-names.js`: bang error: assert.sameValue failed: true !== false (The value of `desc.enumerable` is `false`)
- FAIL `test/language/statements/class/definition/prototype-getter.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/definition/prototype-property.js`: bang error: assert.sameValue failed: true !== false (The value of `descr.writable` is `false`)
- FAIL `test/language/statements/class/definition/prototype-setter.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/definition/prototype-wiring.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/language/statements/class/definition/setters-non-configurable-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/definition/setters-prop-desc.js`: bang error: assert failed: x descriptor should be enumerable=false
- FAIL `test/language/statements/class/definition/side-effects-in-extends.js`: bang error: assert.sameValue failed: [object Object] !== function (`Object.getPrototypeOf(D)` returns `C`)
- FAIL `test/language/statements/class/definition/this-access-restriction-2.js`: bang error: assert.sameValue failed: false !== true (The result of `exn instanceof ReferenceError` is `true`)
- FAIL `test/language/statements/class/definition/this-check-ordering.js`: bang error: assert.sameValue failed: 0 !== 1 (The value of `baseCalled` is `1`)
- FAIL `test/language/statements/class/subclass/binding.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/language/statements/class/subclass/builtin-objects/Boolean/regular-subclassing.js`: bang error: assert.notSameValue failed: both true (b1 is an Boolean object)
- FAIL `test/language/statements/class/subclass/builtin-objects/Boolean/super-must-be-called.js`: bang error: assert failed: 
- FAIL `test/language/statements/class/subclass/builtin-objects/Error/message-property-assignment.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/language/statements/class/subclass/builtin-objects/Function/instance-length.js`: bang error: assert failed: length descriptor should be writable=false
- FAIL `test/language/statements/class/subclass/builtin-objects/Function/instance-name.js`: bang error: assert failed: name descriptor should be writable=false
- FAIL `test/language/statements/class/subclass/builtin-objects/GeneratorFunction/instance-length.js`: bang error: assert failed: length descriptor value mismatch
- FAIL `test/language/statements/class/subclass/builtin-objects/GeneratorFunction/instance-name.js`: bang error: assert failed: name should be an own property
- FAIL `test/language/statements/class/subclass/builtin-objects/GeneratorFunction/instance-prototype.js`: bang error: 捕捉されなかった例外: TypeError: Object.keys: Cannot convert undefined or null to object
- FAIL `test/language/statements/class/subclass/builtin-objects/GeneratorFunction/regular-subclassing.js`: bang error: 捕捉されなかった例外: TypeError: [object] is not a function
- FAIL `test/language/statements/class/subclass/builtin-objects/Map/regular-subclassing.js`: bang error: assert.sameValue failed: 0 !== 1 ()
- FAIL `test/language/statements/class/subclass/builtin-objects/NativeError/EvalError-message.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/language/statements/class/subclass/builtin-objects/NativeError/RangeError-message.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/language/statements/class/subclass/builtin-objects/NativeError/ReferenceError-message.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/language/statements/class/subclass/builtin-objects/NativeError/SyntaxError-message.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/language/statements/class/subclass/builtin-objects/NativeError/TypeError-message.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/language/statements/class/subclass/builtin-objects/NativeError/URIError-message.js`: bang error: assert.sameValue failed: true !== false ()
- FAIL `test/language/statements/class/subclass/builtin-objects/Object/constructor-returns-non-object.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/language/statements/class/subclass/builtin-objects/Promise/regular-subclassing.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/builtin-objects/Proxy/no-prototype-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/builtin-objects/String/length.js`: bang error: assert failed: length descriptor should be enumerable=false
- FAIL `test/language/statements/class/subclass/builtin-objects/Symbol/new-symbol-with-super-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/builtins.js`: bang error: assert.sameValue failed: [object Object] !== [object Uint8Array] (`Object.prototype.toString.call(eua)` returns `"[object Uint8Array]"`)
- FAIL `test/language/statements/class/subclass/class-definition-null-proto.js`: bang error: assert.sameValue failed: [object Object] !== [object Object] ()
- FAIL `test/language/statements/class/subclass/default-constructor-2.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/default-constructor.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/derived-class-return-override-catch-finally-arrow.js`: bang error: 捕捉されなかった例外: ReferenceError: Must call super constructor before returning from derived constructor
- FAIL `test/language/statements/class/subclass/derived-class-return-override-catch-finally.js`: bang error: 捕捉されなかった例外: ReferenceError: Must call super constructor before returning from derived constructor
- FAIL `test/language/statements/class/subclass/derived-class-return-override-catch-super-arrow.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/language/statements/class/subclass/derived-class-return-override-catch-super.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError but got a ReferenceError
- FAIL `test/language/statements/class/subclass/derived-class-return-override-catch.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/derived-class-return-override-finally-super-arrow.js`: bang error: 捕捉されなかった例外: ReferenceError: Must call super constructor before returning from derived constructor
- FAIL `test/language/statements/class/subclass/derived-class-return-override-finally-super.js`: bang error: 捕捉されなかった例外: ReferenceError: Must call super constructor before returning from derived constructor
- FAIL `test/language/statements/class/subclass/derived-class-return-override-for-of-arrow.js`: bang error: 捕捉されなかった例外: ReferenceError: 'k' is not defined
- FAIL `test/language/statements/class/subclass/derived-class-return-override-for-of.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a ReferenceError
- FAIL `test/language/statements/class/subclass/derived-class-return-override-with-boolean.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/derived-class-return-override-with-null.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/derived-class-return-override-with-number.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/derived-class-return-override-with-string.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/derived-class-return-override-with-symbol.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/private-class-field-on-nonextensible-return-override.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/superclass-arrow-function.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/superclass-async-function.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/superclass-async-generator-function.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/subclass/superclass-generator-function.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-field-named-get-followed-by-generator-asi.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-field-named-set-followed-by-generator-asi.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-special-prototype-accessor-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-special-prototype-async-gen-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-special-prototype-async-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-special-prototype-gen-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-special-prototype-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-static-ctor-accessor-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-static-ctor-async-gen-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-static-ctor-async-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-static-ctor-gen-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/class/elements/syntax/valid/grammar-static-ctor-meth-valid.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
