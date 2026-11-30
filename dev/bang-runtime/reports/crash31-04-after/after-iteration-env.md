# Test262 Report: LanguageIterationEnv

- date: 2026/11/30/08:04
- engine: starail-engine (`/mnt/e/starail-target-crash31-04-strict-language-t262/debug/examples/run_file`)
- test262: `/home/nekomakura/test262`
- dirs: test/language/statements/for-in test/language/statements/let test/language/block-scope
- timeout per file: 5s
- policy: negative = error expected (phase approx); generated harness prelude (assert/sta/compareArray/propertyHelper/detachArrayBuffer + $262 + assert.throws); skip unsupported includes / module / async

| result | count |
|--------|-------|
| pass | 335 |
| fail | 70 |
| skip | 4 (throws=0 harness=4 flag=0) |

## failure detail

- FAIL `test/language/statements/for-in/S12.6.4_A7_T2.js`: bang error: assert failed: Unexpected value: 'aa1baundefinedca3'
- FAIL `test/language/statements/for-in/S12.6.4_A3.js`: bang error: 数値変換できません: Str(222)
- FAIL `test/language/statements/for-in/head-let-destructuring.js`: bang error: assert.sameValue failed: string !== undefined (binding is block-scoped)
- FAIL `test/language/statements/for-in/cptn-expr-abrupt-empty.js`: bang error: スタック不足
- FAIL `test/language/statements/for-in/scope-head-lex-close.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/for-in/scope-body-lex-open.js`: bang error: assert.sameValue failed: i !== outside ()
- FAIL `test/language/statements/for-in/cptn-decl-abrupt-empty.js`: bang error: スタック不足
- FAIL `test/language/statements/for-in/head-var-bound-names-in-stmt.js`: bang error: assert.sameValue failed: undefined !== attr ()
- FAIL `test/language/statements/for-in/head-const-bound-names-fordecl-tdz.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/for-in/12.6.4-2.js`: bang error: assert.sameValue failed: true !== false (accessedProp)
- FAIL `test/language/statements/for-in/head-const-fresh-binding-per-iteration.js`: bang error: 数値変換できません: Str(222)
- FAIL `test/language/statements/for-in/order-after-define-property.js`: bang error: 捕捉されなかった例外: TypeError: Object.defineProperty failed
- FAIL `test/language/statements/for-in/S12.6.4_A3.1.js`: bang error: 数値変換できません: Str(222)
- FAIL `test/language/statements/for-in/head-let-bound-names-fordecl-tdz.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/for-in/scope-head-lex-open.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a ReferenceError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/for-in/12.6.4-1.js`: bang error: 捕捉されなかった例外: TypeError: undefined is not a function
- FAIL `test/language/statements/for-in/scope-body-lex-close.js`: bang error: assert.sameValue failed: i !== outside ()
- FAIL `test/language/statements/for-in/order-enumerable-shadowed.js`: bang error: 捕捉されなかった例外: Test262Error: Actual ["p1", "p2"] and expected ["p1"] should have the same contents
- FAIL `test/language/statements/let/fn-name-fn.js`: bang error: assert failed: name descriptor should be writable=false
- FAIL `test/language/statements/let/fn-name-cover.js`: bang error: assert failed: name descriptor should be writable=false
- FAIL `test/language/statements/let/fn-name-arrow.js`: bang error: assert failed: name descriptor should be writable=false
- FAIL `test/language/statements/let/syntax/let-outer-inner-let-bindings.js`: bang error: assert.sameValue failed: inner_x !== outer_x ()
- FAIL `test/language/statements/let/syntax/let-closure-inside-next-expression.js`: bang error: assert.sameValue failed: 1 !== 5 ()
- FAIL `test/language/statements/let/syntax/let-closure-inside-condition.js`: bang error: assert.sameValue failed: 0 !== 5 ()
- FAIL `test/language/statements/let/syntax/let-closure-inside-initialization.js`: bang error: assert.sameValue failed: 0 !== 5 ()
- FAIL `test/language/statements/let/syntax/let-iteration-variable-is-freshly-allocated-for-each-iteration-multi-let-binding.js`: bang error: assert.sameValue failed: 0 !== 5 ()
- FAIL `test/language/statements/let/dstr/ary-ptrn-elem-obj-val-undef.js`: bang error: プロパティアクセス不可: Undefined
- FAIL `test/language/statements/let/dstr/ary-ptrn-elem-ary-val-null.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/let/dstr/ary-ptrn-elem-id-iter-val-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a
- FAIL `test/language/statements/let/dstr/obj-ptrn-list-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a String
- FAIL `test/language/statements/let/dstr/ary-ptrn-elem-id-init-hole.js`: bang error: assert.sameValue failed: undefined !== 23 ()
- FAIL `test/language/statements/let/dstr/obj-ptrn-rest-skip-non-enumerable.js`: bang error: assert.sameValue failed: 4 !== undefined ()
- FAIL `test/language/statements/let/dstr/obj-ptrn-rest-getter.js`: bang error: assert.sameValue failed: 0 !== 1 ()
- FAIL `test/language/statements/let/dstr/ary-ptrn-elem-obj-val-null.js`: bang error: プロパティアクセス不可: Null
- FAIL `test/language/statements/let/dstr/ary-ptrn-rest-id-iter-step-err.js`: bang error: 反復子不足
- FAIL `test/language/statements/let/dstr/obj-init-undefined.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/let/dstr/obj-ptrn-prop-id-get-value-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a
- FAIL `test/language/statements/let/dstr/ary-ptrn-rest-id-elision-next-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a
- FAIL `test/language/statements/let/dstr/obj-ptrn-prop-eval-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a String
- FAIL `test/language/statements/let/dstr/obj-ptrn-prop-id-init-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a String
- FAIL `test/language/statements/let/dstr/ary-ptrn-rest-id-iter-val-err.js`: bang error: 反復子不足
- FAIL `test/language/statements/let/dstr/ary-init-iter-get-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a String
- FAIL `test/language/statements/let/dstr/ary-ptrn-elem-id-iter-val-array-prototype.js`: bang error: assert.sameValue failed: 3 !== 42 ()
- FAIL `test/language/statements/let/dstr/ary-ptrn-elision-step-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a
- FAIL `test/language/statements/let/dstr/obj-ptrn-prop-id-trailing-comma.js`:
- FAIL `test/language/statements/let/dstr/obj-ptrn-prop-obj-value-null.js`: bang error: プロパティアクセス不可: Null
- FAIL `test/language/statements/let/dstr/ary-ptrn-elem-id-init-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a String
- FAIL `test/language/statements/let/dstr/obj-init-null.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/let/dstr/obj-ptrn-prop-obj-value-undef.js`: bang error: プロパティアクセス不可: Undefined
- FAIL `test/language/statements/let/dstr/obj-ptrn-id-init-throws.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a String
- FAIL `test/language/statements/let/dstr/obj-ptrn-prop-ary-value-null.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/let/dstr/obj-ptrn-id-get-value-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a
- FAIL `test/language/statements/let/dstr/ary-init-iter-get-err-array-prototype.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a TypeError to be thrown but no exception was thrown at all
- FAIL `test/language/statements/let/dstr/ary-ptrn-elem-id-iter-step-err.js`: bang error: 捕捉されなかった例外: Test262Error: Expected a Test262Error but got a
- FAIL `test/language/block-scope/leave/for-loop-block-let-declaration-only-shadows-outer-parameter-value-2.js`: bang error: assert.sameValue failed: inner0 !== outer ()
- FAIL `test/language/block-scope/leave/try-block-let-declaration-only-shadows-outer-parameter-value-1.js`: bang error: assert.sameValue failed: inner !== outer ()
- FAIL `test/language/block-scope/leave/x-after-break-to-label.js`: bang error: 未定義のラベル: L
- FAIL `test/language/block-scope/leave/for-loop-block-let-declaration-only-shadows-outer-parameter-value-1.js`: bang error: assert.sameValue failed: inner9 !== outer ()
- FAIL `test/language/block-scope/leave/nested-block-let-declaration-only-shadows-outer-parameter-value-1.js`: bang error: 未定義のラベル: label
- FAIL `test/language/block-scope/leave/finally-block-let-declaration-only-shadows-outer-parameter-value-1.js`: bang error: assert.sameValue failed: inner !== outer ()
- FAIL `test/language/block-scope/leave/verify-context-in-labelled-block.js`: bang error: 未定義のラベル: label
- FAIL `test/language/block-scope/leave/verify-context-in-try-block.js`: bang error: assert.sameValue failed: inner !== outer ()
- FAIL `test/language/block-scope/leave/nested-block-let-declaration-only-shadows-outer-parameter-value-2.js`: bang error: 未定義のラベル: label
- FAIL `test/language/block-scope/leave/try-block-let-declaration-only-shadows-outer-parameter-value-2.js`: bang error: assert.sameValue failed: middle !== outer ()
- FAIL `test/language/block-scope/leave/verify-context-in-for-loop-block.js`: bang error: assert.sameValue failed: inner !== outer ()
- FAIL `test/language/block-scope/leave/finally-block-let-declaration-only-shadows-outer-parameter-value-2.js`: bang error: assert.sameValue failed: middle !== outer ()
- FAIL `test/language/block-scope/leave/verify-context-in-finally-block.js`: bang error: assert.sameValue failed: inner !== outer ()
- FAIL `test/language/block-scope/shadowing/let-declarations-shadowing-parameter-name-let-const-and-var.js`: bang error: SyntaxError: Identifier 'c' has already been declared
- FAIL `test/language/block-scope/shadowing/const-declaration-shadowing-catch-parameter.js`: bang error: SyntaxError: Identifier 'a' has already been declared
- FAIL `test/language/block-scope/shadowing/const-declarations-shadowing-parameter-name-let-const-and-var-variables.js`: bang error: SyntaxError: Identifier 'c' has already been declared
